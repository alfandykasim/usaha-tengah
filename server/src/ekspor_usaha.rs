//! Ekspor seluruh data satu usaha (JSON) untuk dibawa pindah: pemilik lewat `GET /usaha/ekspor`,
//! superadmin lewat `GET /admin/tenant/{id}/ekspor`. Kontrak: docs/api/pengaturan.md.
use axum::{
    extract::{rejection::PathRejection, Path, State},
    http::header,
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use serde_json::json;
use uuid::Uuid;

use crate::{
    admin::Superadmin,
    api::{ApiError, TIDAK_DITEMUKAN},
    audit::catat,
    batas::KlienIp,
    pengguna::Pengelola,
    AppState,
};

/// Semua kantor dan baris data sinkron (yang tidak dihapus) per tabel, apa adanya seperti dikirim aplikasi.
const SQL_EKSPOR: &str = "SELECT json_build_object(
       'format', 'usahaku-ekspor-v1',
       'dibuat', to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
       'usaha', json_build_object('id', t.id, 'nama', t.nama),
       'kantor', COALESCE((SELECT json_agg(json_build_object('id', k.id, 'nama', k.nama, 'aktif', k.aktif) ORDER BY k.nama, k.id)
                           FROM kantor k WHERE k.tenant_id = t.id), '[]'::json),
       'data', COALESCE((SELECT json_object_agg(tabel, baris ORDER BY tabel) FROM (
                  SELECT d.tabel, json_agg(json_build_object('kantor_id', d.kantor_id, 'id', d.row_id, 'data', d.data)
                                           ORDER BY d.kantor_id, d.row_id) AS baris
                  FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                  WHERE k.tenant_id = t.id AND NOT d.dihapus GROUP BY d.tabel) x), '{}'::json))::text, t.nama
     FROM tenants t WHERE t.id = $1";

/// shortcut: berkas dirakit utuh di memori; ganti ke streaming per tabel bila satu usaha sudah ratusan MB.
async fn ekspor(s: &AppState, tenant: Uuid, aktor: Uuid, ip: &str) -> Result<Response, ApiError> {
    let (isi, nama): (String, String) = sqlx::query_as(SQL_EKSPOR)
        .bind(tenant)
        .fetch_optional(&s.db)
        .await?
        .ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &s.db,
        Some(aktor),
        "usaha.ekspor",
        Some(tenant.to_string()),
        json!({ "byte": isi.len() }),
        ip,
    )
    .await?;
    let slug: String = nama
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let slug = slug
        .split('-')
        .filter(|b| !b.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    Ok((
        [
            (
                header::CONTENT_TYPE,
                "application/json; charset=utf-8".to_string(),
            ),
            (
                header::CONTENT_DISPOSITION,
                format!(
                    "attachment; filename=\"data-{}.json\"",
                    if slug.is_empty() { "usaha" } else { &slug }
                ),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        isi,
    )
        .into_response())
}

async fn milik_sendiri(
    State(s): State<AppState>,
    p: Pengelola,
    KlienIp(ip): KlienIp,
) -> Result<Response, ApiError> {
    ekspor(&s, p.tenant_id, p.user_id, &ip).await
}

async fn oleh_admin(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Response, ApiError> {
    let Path(id) = id.map_err(|_| TIDAK_DITEMUKAN)?;
    ekspor(&s, id, admin.user_id, &ip).await
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/usaha/ekspor", get(milik_sendiri))
        .route("/admin/tenant/{id}/ekspor", get(oleh_admin))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::Value;
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

    #[sqlx::test(migrations = "../migrations")]
    async fn pemilik_dan_superadmin_mengunduh_data_satu_usaha_saja(db: PgPool) {
        let p = buat_user(&db, "p@x.id", "owner").await;
        let t = buat_tenant(&db, "Warung Ani", p).await;
        let lain = buat_user(&db, "l@x.id", "owner").await;
        let tl = buat_tenant(&db, "Lain", lain).await;
        for (tenant, id) in [(t, "a"), (tl, "b")] {
            let k: Uuid = sqlx::query_scalar(
                "INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'Pusat') RETURNING id",
            )
            .bind(tenant)
            .fetch_one(&db)
            .await
            .unwrap();
            sqlx::query("INSERT INTO data_sinkron (kantor_id, tabel, row_id, updated_at, data) VALUES ($1, 'products', $2, now(), $3)")
                .bind(k)
                .bind(id)
                .bind(json!({ "name": id }))
                .execute(&db)
                .await
                .unwrap();
        }
        let manajer = buat_user(&db, "m@x.id", "manajer").await;
        sqlx::query("INSERT INTO tenant_anggota (tenant_id, user_id) VALUES ($1, $2)")
            .bind(t)
            .bind(manajer)
            .execute(&db)
            .await
            .unwrap();
        buat_user(&db, "a@x.id", "superadmin").await;

        let (st, h, b) = kirim(
            &db,
            "GET",
            "/api/v1/usaha/ekspor",
            json!(null),
            Some(&masuk(&db, "p@x.id").await),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{b}");
        assert!(h[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .contains("data-warung-ani.json"));
        assert_eq!(b["format"], "usahaku-ekspor-v1");
        assert_eq!(b["data"]["products"].as_array().map(Vec::len), Some(1));
        assert_eq!(
            b["data"]["products"][0]["data"]["name"], "a",
            "hanya data usaha sendiri"
        );

        let (st, _, _) = kirim(
            &db,
            "GET",
            "/api/v1/usaha/ekspor",
            json!(null),
            Some(&masuk(&db, "m@x.id").await),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN, "manajer tidak boleh");

        let admin = masuk(&db, "a@x.id").await;
        let (st, _, b) = kirim(
            &db,
            "GET",
            &format!("/api/v1/admin/tenant/{tl}/ekspor"),
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(
            (st, &b["data"]["products"][0]["data"]["name"]),
            (StatusCode::OK, &Value::from("b"))
        );
        let (st, _, _) = kirim(
            &db,
            "GET",
            &format!("/api/v1/admin/tenant/{}/ekspor", Uuid::nil()),
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let n: i64 =
            sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE aksi = 'usaha.ekspor'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(n, 2);
    }
}
