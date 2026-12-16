//! Paket langganan tenant: nama paket, batas jumlah kantor, dan masa aktif. Kontrak: docs/api/admin.md.
use axum::{
    extract::{
        rejection::{JsonRejection, PathRejection},
        Path, State,
    },
    http::StatusCode,
    routing::put,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{Postgres, Transaction};
use time::{format_description::well_known::Iso8601, Date};
use uuid::Uuid;

use crate::{
    admin::Superadmin,
    api::{ok, ApiError, PERMINTAAN_SALAH, TIDAK_DITEMUKAN},
    audit::catat,
    batas::KlienIp,
    AppState,
};

const PAKET_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "PAKET_TIDAK_VALID",
    "Nama paket wajib (maks. 60 karakter), batas kantor minimal 1, dan tanggal berakhir berformat YYYY-MM-DD.",
);

const BATAS_KANTOR: ApiError = ApiError::new(
    StatusCode::FORBIDDEN,
    "BATAS_KANTOR",
    "Semua kantor pada paket usaha ini sudah terpakai. Hubungi admin UsahaKu untuk menambah batas kantor.",
);

const PAKET_BERAKHIR: ApiError = ApiError::new(
    StatusCode::FORBIDDEN,
    "PAKET_BERAKHIR",
    "Paket langganan usaha ini sudah berakhir, jadi kantor baru tidak bisa ditambahkan. Hubungi admin UsahaKu untuk memperpanjang.",
);

/// Dipanggil sebelum membuat kantor baru (aktivasi perangkat atau superadmin). Baris tenant dikunci supaya dua
/// aktivasi bersamaan tidak melewati batas. Kantor yang sudah ada tetap bisa sinkron walau paket berakhir.
pub(crate) async fn pastikan_slot_kantor(
    tx: &mut Transaction<'_, Postgres>,
    tenant: Uuid,
) -> Result<(), ApiError> {
    let status: Option<(bool, bool)> = sqlx::query_as(
        "SELECT COALESCE(t.aktif_sampai < current_date, false),
                t.maks_kantor IS NOT NULL AND (SELECT count(*) FROM kantor k WHERE k.tenant_id = t.id) >= t.maks_kantor
         FROM tenants t WHERE t.id = $1 FOR UPDATE",
    )
    .bind(tenant)
    .fetch_optional(&mut **tx)
    .await?;
    match status {
        Some((true, _)) => Err(PAKET_BERAKHIR),
        Some((_, true)) => Err(BATAS_KANTOR),
        _ => Ok(()),
    }
}

#[derive(Deserialize)]
struct Paket {
    paket: String,
    maks_kantor: Option<i32>,
    aktif_sampai: Option<String>,
}

async fn atur_paket(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<Paket>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(tenant) = id.map_err(|_| TIDAK_DITEMUKAN)?;
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let nama = b.paket.trim();
    let sampai = match b
        .aktif_sampai
        .as_deref()
        .map(str::trim)
        .filter(|x| !x.is_empty())
    {
        Some(x) => Some(
            Date::parse(x, &Iso8601::DATE)
                .map_err(|_| PAKET_TIDAK_VALID)?
                .to_string(),
        ),
        None => None,
    };
    if nama.is_empty() || nama.chars().count() > 60 || b.maks_kantor.is_some_and(|m| m < 1) {
        return Err(PAKET_TIDAK_VALID);
    }
    let mut tx = s.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE tenants SET paket = $2, maks_kantor = $3, aktif_sampai = $4::text::date WHERE id = $1 RETURNING id",
    )
    .bind(tenant)
    .bind(nama)
    .bind(b.maks_kantor)
    .bind(&sampai)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TIDAK_DITEMUKAN)?;
    let isi = json!({ "paket": nama, "maks_kantor": b.maks_kantor, "aktif_sampai": sampai });
    catat(
        &mut *tx,
        Some(admin.user_id),
        "tenant.paket",
        Some(tenant.to_string()),
        isi.clone(),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(isi))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/admin/tenant/{id}/paket", put(atur_paket))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use sqlx::PgPool;

    use super::*;
    use crate::{kredensial::SinkronKey, tes_util::*};

    #[sqlx::test(migrations = "../migrations")]
    async fn paket_membatasi_kantor_baru_dan_memberi_tahu_saat_berakhir(db: PgPool) {
        let p = buat_user(&db, "p@x.id", "owner").await;
        let t = buat_tenant(&db, "Warung", p).await;
        buat_user(&db, "a@x.id", "superadmin").await;
        let (admin, pemilik) = (masuk(&db, "a@x.id").await, masuk(&db, "p@x.id").await);
        let mut s = AppState::baru(db.clone(), false);
        s.sinkron_key = Some(Arc::new(SinkronKey::parse(&"ab".repeat(32)).unwrap()));
        let app = crate::app(s, "/tidak-ada");
        let atur = |isi: Value, c: &str| {
            let (app, c, url) = (
                app.clone(),
                c.to_string(),
                format!("/api/v1/admin/tenant/{t}/paket"),
            );
            async move { kirim_ke(app, "PUT", &url, isi, Some(&c)).await }
        };
        let kantor = |nama: &str| {
            let (app, admin, url) = (
                app.clone(),
                admin.clone(),
                format!("/api/v1/admin/tenant/{t}/sinkron/kantor"),
            );
            let isi = json!({ "nama": nama });
            async move { kirim_ke(app, "POST", &url, isi, Some(&admin)).await }
        };

        assert_eq!(
            atur(json!({ "paket": "Pro", "maks_kantor": 1 }), &pemilik)
                .await
                .0,
            StatusCode::FORBIDDEN
        );
        for salah in [
            json!({ "paket": " " }),
            json!({ "paket": "Pro", "maks_kantor": 0 }),
            json!({ "paket": "Pro", "aktif_sampai": "31-12-2026" }),
        ] {
            assert_eq!(
                atur(salah.clone(), &admin).await.0,
                StatusCode::UNPROCESSABLE_ENTITY,
                "{salah}"
            );
        }
        let (st, _, b) = atur(
            json!({ "paket": "Pro", "maks_kantor": 1, "aktif_sampai": "2999-01-01" }),
            &admin,
        )
        .await;
        assert_eq!(
            (st, &b["data"]["aktif_sampai"]),
            (StatusCode::OK, &json!("2999-01-01"))
        );
        assert_eq!(kantor("Pusat").await.0, StatusCode::CREATED);
        let (st, _, b) = kantor("Cabang").await;
        assert_eq!(
            (st, b["error"]["kode"].as_str()),
            (StatusCode::FORBIDDEN, Some("BATAS_KANTOR"))
        );

        // Batas dinaikkan → bisa; paket berakhir → kantor baru ditolak, pemilik dan superadmin diberi tahu.
        atur(
            json!({ "paket": "Pro", "maks_kantor": 2, "aktif_sampai": "2000-01-01" }),
            &admin,
        )
        .await;
        let (st, _, b) = kantor("Cabang").await;
        assert_eq!(
            (st, b["error"]["kode"].as_str()),
            (StatusCode::FORBIDDEN, Some("PAKET_BERAKHIR"))
        );
        atur(
            json!({ "paket": "Pro", "maks_kantor": null, "aktif_sampai": null }),
            &admin,
        )
        .await;
        assert_eq!(kantor("Cabang").await.0, StatusCode::CREATED, "tanpa batas");
        atur(
            json!({ "paket": "Pro", "aktif_sampai": "2000-01-01" }),
            &admin,
        )
        .await;
        let (_, _, b) = kirim_ke(
            app.clone(),
            "GET",
            "/api/v1/laporan/perhatian",
            json!(null),
            Some(&pemilik),
        )
        .await;
        let paket: Vec<&Value> = b["data"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["jenis"] == "paket")
            .collect();
        assert!(
            paket.len() == 1
                && paket[0]["pesan"]
                    .as_str()
                    .unwrap()
                    .contains("sudah berakhir 01/01/2000"),
            "{b}"
        );
        let (_, _, b) = kirim_ke(
            app.clone(),
            "GET",
            "/api/v1/admin/notifikasi",
            json!(null),
            Some(&admin),
        )
        .await;
        assert!(
            b["data"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["jenis"] == "paket_berakhir"),
            "{b}"
        );
        let (_, _, b) = kirim_ke(
            app,
            "GET",
            &format!("/api/v1/admin/tenant/{t}"),
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(
            (&b["data"]["paket"], &b["data"]["aktif_sampai"]),
            (&json!("Pro"), &json!("2000-01-01"))
        );
    }
}
