//! Pemantauan Superadmin: ringkasan, perangkat terikat, dan riwayat sinkron. Kontrak: docs/api/admin.md.
use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    admin::Superadmin,
    api::{ok, ApiError},
    AppState,
};

async fn ringkasan(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let data: Value = sqlx::query_scalar(
        r#"SELECT json_build_object(
             'tenant_aktif', (SELECT count(*) FROM tenants WHERE aktif),
             'tenant_nonaktif', (SELECT count(*) FROM tenants WHERE NOT aktif),
             'serial_aktif', (SELECT count(*) FROM serial_terdaftar WHERE status = 'aktif' AND (berakhir IS NULL OR berakhir >= now())),
             'serial_hampir_habis', (SELECT count(*) FROM serial_terdaftar WHERE status = 'aktif' AND berakhir >= now() AND berakhir < now() + interval '30 days'),
             'serial_kedaluwarsa', (SELECT count(*) FROM serial_terdaftar WHERE status = 'aktif' AND berakhir < now()),
             'serial_dicabut', (SELECT count(*) FROM serial_terdaftar WHERE status = 'dicabut'),
             'kantor', (SELECT count(*) FROM kantor k JOIN tenants t ON t.id = k.tenant_id WHERE t.aktif),
             'kantor_terikat', (SELECT count(*) FROM ikatan_sinkron),
             'sinkron_terlambat', (SELECT count(*) FROM status_sinkron x JOIN kantor k ON k.id = x.kantor_id
                                   WHERE k.aktif AND x.terakhir_sinkron < now() - interval '24 hours'),
             'belum_sinkron', (SELECT count(*) FROM kantor k JOIN tenants t ON t.id = k.tenant_id
                               WHERE t.aktif AND k.aktif AND NOT EXISTS (SELECT 1 FROM status_sinkron x WHERE x.kantor_id = k.id)),
             'serial_segera', (SELECT COALESCE(json_agg(q), '[]'::json) FROM (
                 SELECT l.id, t.nama AS tenant, l.nama_di_serial AS nama, l.berakhir::date::text AS berakhir
                 FROM serial_terdaftar l JOIN tenants t ON t.id = l.tenant_id
                 WHERE l.status = 'aktif' AND l.berakhir < now() + interval '30 days'
                 ORDER BY l.berakhir LIMIT 10) q))"#,
    )
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

/// Hal yang perlu ditindak Superadmin, dihitung saat diminta (tanpa tabel notifikasi).
/// jenis: serial_kedaluwarsa | serial_segera | sinkron_terlambat | token_segera | paket_berakhir | paket_segera.
const SQL_NOTIFIKASI: &str = r#"SELECT COALESCE(json_agg(q ORDER BY q.urut, q.tenant, q.pesan), '[]'::json) FROM (
             SELECT 1 AS urut, 'serial_kedaluwarsa' AS jenis, t.nama AS tenant, t.id AS tenant_id,
                    'Serial ' || l.nama_di_serial || ' sudah kedaluwarsa (' || l.berakhir::date || ').' AS pesan
             FROM serial_terdaftar l JOIN tenants t ON t.id = l.tenant_id
             WHERE t.aktif AND l.status = 'aktif' AND l.berakhir < now()
           UNION ALL
             SELECT 2, 'serial_segera', t.nama, t.id, 'Serial ' || l.nama_di_serial || ' berakhir ' || l.berakhir::date || '.'
             FROM serial_terdaftar l JOIN tenants t ON t.id = l.tenant_id
             WHERE t.aktif AND l.status = 'aktif' AND l.berakhir >= now() AND l.berakhir < now() + interval '30 days'
           UNION ALL
             SELECT 3, 'sinkron_terlambat', t.nama, t.id, 'Kantor ' || k.nama || ' belum mengirim data lebih dari 24 jam.'
             FROM status_sinkron x JOIN kantor k ON k.id = x.kantor_id JOIN tenants t ON t.id = k.tenant_id
             WHERE t.aktif AND k.aktif AND x.terakhir_sinkron < now() - interval '24 hours'
           UNION ALL
             SELECT 4, 'token_segera', t.nama, t.id, 'Token ' || p.nama || ' (' || k.nama || ') berakhir ' || p.berakhir::date || '.'
             FROM token_sinkron p JOIN kantor k ON k.id = p.kantor_id JOIN tenants t ON t.id = k.tenant_id
             WHERE t.aktif AND k.aktif AND p.dicabut_pada IS NULL AND p.berakhir >= now() AND p.berakhir < now() + interval '14 days'
           UNION ALL
             SELECT 5, CASE WHEN t.aktif_sampai < current_date THEN 'paket_berakhir' ELSE 'paket_segera' END, t.nama, t.id,
                    'Paket ' || t.paket || CASE WHEN t.aktif_sampai < current_date THEN ' sudah berakhir (' ELSE ' berakhir ' END
                      || to_char(t.aktif_sampai, 'YYYY-MM-DD') || CASE WHEN t.aktif_sampai < current_date THEN ').' ELSE '.' END
             FROM tenants t WHERE t.aktif AND t.aktif_sampai < current_date + 14
           ) q"#;

/// Hal yang perlu ditindak superadmin (dipakai halaman Dasbor dan email ringkasan harian).
pub async fn daftar_notifikasi(db: &sqlx::PgPool) -> Result<Value, ApiError> {
    Ok(sqlx::query_scalar(SQL_NOTIFIKASI).fetch_one(db).await?)
}

async fn notifikasi(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    Ok(ok(daftar_notifikasi(&s.db).await?))
}

async fn perangkat(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let data: Value = sqlx::query_scalar(
        r#"SELECT COALESCE(json_agg(q ORDER BY q.tenant, q.kantor), '[]'::json) FROM (
             SELECT t.id AS tenant_id, t.nama AS tenant, k.id AS kantor_id, k.nama AS kantor, i.mesin,
                    to_char(i.terhubung_pada AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS terhubung_pada,
                    to_char(i.terakhir_pada AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS terakhir_pada
             FROM ikatan_sinkron i JOIN kantor k ON k.id = i.kantor_id JOIN tenants t ON t.id = k.tenant_id) q"#,
    )
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

#[derive(Deserialize)]
struct FilterRiwayat {
    kantor_id: Option<Uuid>,
}

async fn riwayat(
    State(s): State<AppState>,
    _: Superadmin,
    Query(f): Query<FilterRiwayat>,
) -> Result<Json<Value>, ApiError> {
    let data: Value = sqlx::query_scalar(
        r#"SELECT COALESCE(json_agg(q ORDER BY q.id DESC), '[]'::json) FROM (
             SELECT r.id, t.nama AS tenant, k.nama AS kantor, r.tabel, r.diterima, r.dilewati, r.ditolak, r.skema_versi,
                    to_char(r.waktu AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS waktu
             FROM riwayat_sinkron r JOIN kantor k ON k.id = r.kantor_id JOIN tenants t ON t.id = k.tenant_id
             WHERE $1::uuid IS NULL OR r.kantor_id = $1
             ORDER BY r.id DESC LIMIT 200) q"#,
    )
    .bind(f.kantor_id)
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/ringkasan", get(ringkasan))
        .route("/admin/notifikasi", get(notifikasi))
        .route("/admin/perangkat", get(perangkat))
        .route("/admin/riwayat-sinkron", get(riwayat))
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sqlx::PgPool;

    use crate::tes_util::*;

    #[sqlx::test(migrations = "../migrations")]
    async fn pantau_hanya_superadmin_dan_menghitung_riwayat(db: PgPool) {
        let pemilik = buat_user(&db, "p@x.id", "owner").await;
        let tenant = buat_tenant(&db, "Warung", pemilik).await;
        buat_user(&db, "a@x.id", "superadmin").await;
        let admin = masuk(&db, "a@x.id").await;
        let owner = masuk(&db, "p@x.id").await;
        let kantor: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'Pusat') RETURNING id",
        )
        .bind(tenant)
        .fetch_one(&db)
        .await
        .unwrap();
        sqlx::query("INSERT INTO riwayat_sinkron (kantor_id, tabel, diterima, dilewati, ditolak) VALUES ($1, 'products', 3, 1, 0)")
            .bind(kantor)
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO ikatan_sinkron (kantor_id, sumber_hash, mesin) VALUES ($1, 'h', 'Kasir 1')")
            .bind(kantor)
            .execute(&db)
            .await
            .unwrap();
        for path in ["ringkasan", "perangkat", "riwayat-sinkron", "notifikasi"] {
            let url = format!("/api/v1/admin/{path}");
            for (cookie, diharapkan) in [
                (None, axum::http::StatusCode::UNAUTHORIZED),
                (Some(owner.as_str()), axum::http::StatusCode::FORBIDDEN),
                (Some(admin.as_str()), axum::http::StatusCode::OK),
            ] {
                assert_eq!(
                    kirim_ke(app_tes(&db), "GET", &url, json!({}), cookie)
                        .await
                        .0,
                    diharapkan,
                    "{path}"
                );
            }
        }
        let (_, _, r) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/admin/ringkasan",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(
            (
                r["data"]["tenant_aktif"].as_i64(),
                r["data"]["kantor_terikat"].as_i64()
            ),
            (Some(1), Some(1))
        );
        let (_, _, r) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/admin/riwayat-sinkron",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(r["data"][0]["diterima"], 3);
        sqlx::query("INSERT INTO serial_terdaftar (tenant_id, hash_serial, nama_di_serial, berakhir) VALUES ($1, 'h1', 'Lama', now() - interval '1 day'), ($1, 'h2', 'Segera', now() + interval '5 days'), ($1, 'h3', 'Aman', now() + interval '90 days')")
            .bind(tenant)
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO status_sinkron (kantor_id, terakhir_sinkron, skema_versi) VALUES ($1, now() - interval '2 days', 1)")
            .bind(kantor)
            .execute(&db)
            .await
            .unwrap();
        let (_, _, r) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/admin/notifikasi",
            json!({}),
            Some(&admin),
        )
        .await;
        let jenis: Vec<&str> = r["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["jenis"].as_str().unwrap())
            .collect();
        assert_eq!(
            jenis,
            ["serial_kedaluwarsa", "serial_segera", "sinkron_terlambat"]
        );
        // Tiap catatan memuat id tenant supaya Dasbor bisa langsung membuka tenant yang bermasalah.
        assert!(r["data"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| x["tenant_id"] == json!(tenant)));
        let (_, _, r) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/admin/perangkat",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(r["data"][0]["mesin"], "Kasir 1");
        // Kantor nonaktif memang tidak lagi mengirim data: tidak dianggap terlambat, Monitor menandainya nonaktif.
        sqlx::query("UPDATE kantor SET aktif = false")
            .execute(&db)
            .await
            .unwrap();
        let (_, _, r) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/admin/notifikasi",
            json!({}),
            Some(&admin),
        )
        .await;
        assert!(
            r["data"]
                .as_array()
                .unwrap()
                .iter()
                .all(|x| x["jenis"] != "sinkron_terlambat"),
            "{r}"
        );
        let (_, _, r) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/admin/ringkasan",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(r["data"]["sinkron_terlambat"], 0);
        let (_, _, r) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/admin/monitor-sinkron",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(r["data"][0]["status"], "nonaktif");
    }
}
