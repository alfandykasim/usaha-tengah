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
             'sinkron_terlambat', (SELECT count(*) FROM status_sinkron WHERE terakhir_sinkron < now() - interval '24 hours'),
             'belum_sinkron', (SELECT count(*) FROM kantor k JOIN tenants t ON t.id = k.tenant_id
                               WHERE t.aktif AND NOT EXISTS (SELECT 1 FROM status_sinkron x WHERE x.kantor_id = k.id)),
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
        let kantor: uuid::Uuid = sqlx::query_scalar("INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'Pusat') RETURNING id")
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
        for path in ["ringkasan", "perangkat", "riwayat-sinkron"] {
            let url = format!("/api/v1/admin/{path}");
            for (cookie, diharapkan) in [
                (None, axum::http::StatusCode::UNAUTHORIZED),
                (Some(owner.as_str()), axum::http::StatusCode::FORBIDDEN),
                (Some(admin.as_str()), axum::http::StatusCode::OK),
            ] {
                assert_eq!(kirim_ke(app_tes(&db), "GET", &url, json!({}), cookie).await.0, diharapkan, "{path}");
            }
        }
        let (_, _, r) = kirim_ke(app_tes(&db), "GET", "/api/v1/admin/ringkasan", json!({}), Some(&admin)).await;
        assert_eq!((r["data"]["tenant_aktif"].as_i64(), r["data"]["kantor_terikat"].as_i64()), (Some(1), Some(1)));
        let (_, _, r) = kirim_ke(app_tes(&db), "GET", "/api/v1/admin/riwayat-sinkron", json!({}), Some(&admin)).await;
        assert_eq!(r["data"][0]["diterima"], 3);
        let (_, _, r) = kirim_ke(app_tes(&db), "GET", "/api/v1/admin/perangkat", json!({}), Some(&admin)).await;
        assert_eq!(r["data"][0]["mesin"], "Kasir 1");
    }
}
