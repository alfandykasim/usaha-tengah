//! "Perlu perhatian" untuk pemilik/manajer: barang menipis per kantor, kantor yang lebih dari 24 jam tidak mengirim
//! data, dan selisih uang laci shift kasir 7 hari terakhir. Hanya kantor aktif. Dipakai web (lonceng dan menu
//! Perlu perhatian) dan email ringkasan harian. Kontrak: docs/api/laporan.md.
use std::collections::BTreeMap;

use axum::{extract::State, routing::get, Json, Router};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use super::{paritas::SQL_KASIR, TenantSesi, SQL_STOK};
use crate::{
    api::{ok, ApiError},
    AppState,
};

/// Nama barang yang disebut per kantor; sisanya cukup dihitung.
const CONTOH: usize = 3;

/// Rupiah tanpa desimal dengan pemisah ribuan titik (mis. `Rp 20.000`).
fn rupiah(n: f64) -> String {
    let angka = format!("{:.0}", n.abs());
    let mut hasil = String::new();
    for (i, c) in angka.chars().enumerate() {
        if i > 0 && (angka.len() - i) % 3 == 0 {
            hasil.push('.');
        }
        hasil.push(c);
    }
    format!("Rp {hasil}")
}

/// `YYYY-MM-DD…` → `DD/MM/YYYY`; teks lain dikembalikan apa adanya.
fn tanggal(iso: &str) -> String {
    match (iso.get(0..4), iso.get(5..7), iso.get(8..10)) {
        (Some(t), Some(b), Some(h)) => format!("{h}/{b}/{t}"),
        _ => iso.to_string(),
    }
}

pub(crate) async fn daftar_perhatian(db: &PgPool, tenant: &[Uuid]) -> Result<Vec<Value>, ApiError> {
    // Kantor aktif beserta usahanya; kantor nonaktif tidak ikut diperiksa.
    let kantor: Vec<(Uuid, String, Uuid, String)> = sqlx::query_as(
        "SELECT k.id, k.nama, t.id, t.nama FROM kantor k JOIN tenants t ON t.id = k.tenant_id
         WHERE k.tenant_id = ANY($1) AND k.aktif ORDER BY t.nama, k.nama, k.id",
    )
    .bind(tenant)
    .fetch_all(db)
    .await?;
    let catatan = |k: &(Uuid, String, Uuid, String), jenis: &str, pesan: String| json!({ "jenis": jenis, "kantor_id": k.0, "kantor": k.1, "tenant_id": k.2, "tenant": k.3, "pesan": pesan });
    let mut hasil = Vec::new();

    let lambat: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT x.kantor_id, to_char(x.terakhir_sinkron AT TIME ZONE 'Asia/Jakarta', 'DD/MM/YYYY HH24.MI')
         FROM status_sinkron x JOIN kantor k ON k.id = x.kantor_id
         WHERE k.tenant_id = ANY($1) AND k.aktif AND x.terakhir_sinkron < now() - interval '24 hours'",
    )
    .bind(tenant)
    .fetch_all(db)
    .await?;
    for k in &kantor {
        if let Some((_, kapan)) = lambat.iter().find(|(id, _)| *id == k.0) {
            hasil.push(catatan(
                k,
                "sinkron_terlambat",
                format!("Belum mengirim data lebih dari 24 jam (terakhir {kapan} WIB)."),
            ));
        }
    }

    let stok: Value = sqlx::query_scalar(SQL_STOK)
        .bind(tenant)
        .bind(None::<Uuid>)
        .fetch_one(db)
        .await?;
    let mut menipis: BTreeMap<Uuid, Vec<&str>> = BTreeMap::new();
    for p in stok
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["menipis"] == true)
    {
        if let Some(id) = p["kantor_id"]
            .as_str()
            .and_then(|s| Uuid::parse_str(s).ok())
        {
            menipis
                .entry(id)
                .or_default()
                .push(p["nama"].as_str().unwrap_or("?"));
        }
    }
    for k in &kantor {
        let Some(nama) = menipis.get(&k.0) else {
            continue;
        };
        let contoh = nama
            .iter()
            .take(CONTOH)
            .copied()
            .collect::<Vec<_>>()
            .join(", ");
        let lagi = match nama.len().saturating_sub(CONTOH) {
            0 => String::new(),
            n => format!(", dan {n} lainnya"),
        };
        let mut c = catatan(
            k,
            "stok_menipis",
            format!("{} barang stoknya menipis: {contoh}{lagi}.", nama.len()),
        );
        c["jumlah"] = json!(nama.len());
        hasil.push(c);
    }

    // Shift yang sudah ditutup dengan uang laci tidak cocok; per usaha supaya nama kantor tidak tertukar.
    let (dari, sampai): (String, String) = sqlx::query_as(
        "SELECT to_char(h - 6, 'YYYY-MM-DD'), to_char(h, 'YYYY-MM-DD') FROM (SELECT (now() AT TIME ZONE 'Asia/Jakarta')::date AS h) x",
    )
    .fetch_one(db)
    .await?;
    for t in tenant {
        let kasir: Value = sqlx::query_scalar(SQL_KASIR)
            .bind(vec![*t])
            .bind(None::<Uuid>)
            .bind(&dari)
            .bind(&sampai)
            .fetch_one(db)
            .await?;
        for s in kasir["shift"].as_array().into_iter().flatten() {
            let selisih = s["selisih"].as_f64().unwrap_or(0.0);
            let ditutup = s["ditutup"].as_str().unwrap_or("");
            let k = kantor
                .iter()
                .find(|k| k.2 == *t && s["kantor"].as_str() == Some(k.1.as_str()));
            let (Some(k), false, true) = (k, ditutup.is_empty(), selisih.abs() >= 1.0) else {
                continue;
            };
            let arah = if selisih < 0.0 { "kurang" } else { "lebih" };
            let mut c = catatan(
                k,
                "selisih_kas",
                format!(
                    "Shift {} ditutup {}: uang laci {arah} {}.",
                    s["kasir"].as_str().unwrap_or("tanpa nama"),
                    tanggal(ditutup),
                    rupiah(selisih)
                ),
            );
            c["selisih"] = json!(selisih);
            c["dari"] = json!(dari);
            c["sampai"] = json!(sampai);
            hasil.push(c);
        }
    }
    // Masa aktif paket langganan: 14 hari sebelum berakhir, dan setelahnya. Catatan tingkat usaha (tanpa kantor).
    let paket: Vec<(Uuid, String, String, String, bool)> = sqlx::query_as(
        "SELECT id, nama, paket, to_char(aktif_sampai, 'DD/MM/YYYY'), aktif_sampai < current_date FROM tenants
         WHERE id = ANY($1) AND aktif_sampai < current_date + 14 ORDER BY nama, id",
    )
    .bind(tenant)
    .fetch_all(db)
    .await?;
    for (id, nama, p, tgl, lewat) in paket {
        let pesan = if lewat {
            format!("Paket {p} sudah berakhir {tgl}. Data tetap tersinkron, tetapi kantor baru tidak bisa ditambahkan sampai paket diperpanjang. Hubungi admin UsahaKu.")
        } else {
            format!("Paket {p} berakhir {tgl}. Hubungi admin UsahaKu untuk memperpanjang.")
        };
        hasil.push(json!({ "jenis": "paket", "kantor_id": null, "kantor": null, "tenant_id": id, "tenant": nama, "pesan": pesan }));
    }
    Ok(hasil)
}

async fn perhatian(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
) -> Result<Json<Value>, ApiError> {
    Ok(ok(daftar_perhatian(&s.db, &tenant).await?))
}

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/laporan/perhatian", get(perhatian))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;
    use crate::tes_util::*;

    #[test]
    fn format_rupiah_dan_tanggal() {
        assert_eq!(rupiah(20_000.0), "Rp 20.000");
        assert_eq!(rupiah(-1_234_567.4), "Rp 1.234.567");
        assert_eq!(rupiah(999.0), "Rp 999");
        assert_eq!(tanggal("2026-12-15T17:00:00"), "15/12/2026");
        assert_eq!(tanggal("?"), "?");
    }

    async fn kantor(db: &PgPool, tenant: Uuid, nama: &str) -> Uuid {
        sqlx::query_scalar("INSERT INTO kantor (tenant_id, nama) VALUES ($1, $2) RETURNING id")
            .bind(tenant)
            .bind(nama)
            .fetch_one(db)
            .await
            .unwrap()
    }

    async fn baris(db: &PgPool, kantor: Uuid, tabel: &str, id: &str, data: Value) {
        sqlx::query("INSERT INTO data_sinkron (kantor_id, tabel, row_id, updated_at, data) VALUES ($1, $2, $3, now(), $4)")
            .bind(kantor)
            .bind(tabel)
            .bind(id)
            .bind(data)
            .execute(db)
            .await
            .unwrap();
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn pemilik_melihat_stok_menipis_sinkron_terlambat_dan_selisih_kas(db: PgPool) {
        let pemilik = buat_user(&db, "a@x.id", "owner").await;
        let tenant = buat_tenant(&db, "Warung", pemilik).await;
        let pusat = kantor(&db, tenant, "Pusat").await;
        let tutup = kantor(&db, tenant, "Cabang lama").await;
        sqlx::query("UPDATE kantor SET aktif = false WHERE id = $1")
            .bind(tutup)
            .execute(&db)
            .await
            .unwrap();
        for (i, nama) in ["Gula", "Kopi", "Teh", "Susu"].iter().enumerate() {
            baris(
                &db,
                pusat,
                "products",
                &format!("p{i}"),
                json!({ "name": nama, "min_stock": 5, "stock": 2 }),
            )
            .await;
        }
        baris(
            &db,
            pusat,
            "products",
            "aman",
            json!({ "name": "Beras", "min_stock": 5, "stock": 50 }),
        )
        .await;
        baris(
            &db,
            tutup,
            "products",
            "x",
            json!({ "name": "Kantor nonaktif", "min_stock": 5, "stock": 0 }),
        )
        .await;
        sqlx::query("INSERT INTO status_sinkron (kantor_id, terakhir_sinkron) VALUES ($1, now() - interval '3 days'), ($2, now() - interval '3 days')")
            .bind(pusat)
            .bind(tutup)
            .execute(&db)
            .await
            .unwrap();
        let hari: String = sqlx::query_scalar(
            "SELECT to_char((now() AT TIME ZONE 'Asia/Jakarta')::date, 'YYYY-MM-DD')",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        baris(&db, pusat, "users", "u1", json!({ "name": "Budi" })).await;
        let shift = |id: &str, dihitung: i64, ditutup: Option<&str>| {
            json!({ "device_code": "K1", "user_id": "u1", "opened_at": format!("{hari}T08:00:00"),
                    "closed_at": ditutup.map(|j| format!("{hari}T{j}")), "opening_cash": 100000,
                    "expected_cash": 150000, "counted_cash": dihitung, "id": id })
        };
        baris(
            &db,
            pusat,
            "shifts",
            "s1",
            shift("s1", 130_000, Some("17:00:00")),
        )
        .await;
        baris(
            &db,
            pusat,
            "shifts",
            "s2",
            shift("s2", 150_000, Some("18:00:00")),
        )
        .await;
        baris(&db, pusat, "shifts", "s3", shift("s3", 90_000, None)).await;
        // Usaha lain tidak terlihat.
        let lain = buat_user(&db, "b@x.id", "owner").await;
        let t_lain = buat_tenant(&db, "Toko B", lain).await;
        let k_lain = kantor(&db, t_lain, "Pusat").await;
        baris(
            &db,
            k_lain,
            "products",
            "p",
            json!({ "name": "Rahasia B", "min_stock": 5, "stock": 0 }),
        )
        .await;

        let (status, _, body) = kirim(
            &db,
            "GET",
            "/api/v1/laporan/perhatian",
            json!(null),
            Some(&masuk(&db, "a@x.id").await),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let data = body["data"].as_array().unwrap();
        let jenis: Vec<&str> = data.iter().map(|n| n["jenis"].as_str().unwrap()).collect();
        assert_eq!(
            jenis,
            ["sinkron_terlambat", "stok_menipis", "selisih_kas"],
            "{body}"
        );
        assert!(
            data.iter()
                .all(|n| n["kantor"] == "Pusat" && n["tenant"] == "Warung"),
            "kantor nonaktif dan usaha lain tidak ikut: {body}"
        );
        assert_eq!(data[1]["jumlah"], 4);
        assert_eq!(
            data[1]["pesan"],
            "4 barang stoknya menipis: Gula, Kopi, Susu, dan 1 lainnya."
        );
        assert_eq!(
            data[2]["pesan"],
            format!(
                "Shift Budi ditutup {}: uang laci kurang Rp 20.000.",
                tanggal(&hari)
            )
        );
        assert_eq!(data[2]["selisih"], -20000.0);
        assert!(data[0]["pesan"]
            .as_str()
            .unwrap()
            .starts_with("Belum mengirim data lebih dari 24 jam"));
        // Tanpa sesi ditolak.
        assert_eq!(
            kirim(&db, "GET", "/api/v1/laporan/perhatian", json!(null), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
    }
}
