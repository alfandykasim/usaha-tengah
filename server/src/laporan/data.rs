//! Penjelajah data hanya-baca: semua tabel yang disinkron dari aplikasi desktop, tanpa batas jumlah baris
//! (dibaca per halaman). Web tidak pernah mengubah data; hanya aplikasi UsahaKu yang menulis.
use axum::{
    extract::{rejection::QueryRejection, Path, Query, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use usahaku_protocol::SYNC_TABLES;
use uuid::Uuid;

use super::{data_per, pastikan_kantor, TenantSesi};
use crate::{
    api::{ok, ApiError, PERMINTAAN_SALAH},
    AppState,
};

#[derive(Deserialize)]
struct Param {
    kantor_id: Option<Uuid>,
    cari: Option<String>,
    halaman: Option<i64>,
    per: Option<i64>,
}

/// Kolom rahasia perangkat (kata sandi, PIN, token) tidak ikut dikirim ke web.
fn rahasia(kunci: &str) -> bool {
    let k = kunci.to_lowercase();
    ["pass", "hash", "secret", "token", "salt"]
        .iter()
        .any(|s| k.contains(s))
        || k == "pin"
        || k.starts_with("pin_")
        || k.ends_with("_pin")
}

fn bersihkan(tabel: &str, row_id: &str, data: &mut Value) {
    if tabel == "shared_settings" && rahasia(row_id) {
        *data = json!({ "key": row_id, "value": "(disembunyikan)" });
        return;
    }
    if let Some(o) = data.as_object_mut() {
        o.retain(|k, _| !rahasia(k) && k != "synced");
    }
}

async fn daftar_tabel(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, &tenant, p.kantor_id).await?;
    let hitung: Vec<(String, i64)> = sqlx::query_as(
        "SELECT d.tabel, count(*) FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
         WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
           AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true') GROUP BY 1",
    )
    .bind(&tenant)
    .bind(p.kantor_id)
    .fetch_all(&s.db)
    .await?;
    let tabel: Vec<Value> = SYNC_TABLES
        .iter()
        .map(|t| json!({ "nama": t, "jumlah": hitung.iter().find(|(n, _)| n == t).map_or(0, |(_, c)| *c) }))
        .collect();
    Ok(ok(
        json!({ "data_per": data_per(&s.db, &tenant, p.kantor_id).await?, "tabel": tabel }),
    ))
}

async fn isi_tabel(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    Path(tabel): Path<String>,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    if !SYNC_TABLES.contains(&tabel.as_str()) {
        return Err(PERMINTAAN_SALAH);
    }
    pastikan_kantor(&s.db, &tenant, p.kantor_id).await?;
    // Sampai 1.000 per halaman supaya unduhan CSV seluruh tabel tidak butuh ratusan permintaan.
    let per = p.per.unwrap_or(10).clamp(1, 1000);
    let halaman = p.halaman.unwrap_or(1).max(1);
    let cari = p
        .cari
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .map(|c| {
            format!(
                "%{}%",
                c.replace('\\', "\\\\")
                    .replace('%', "\\%")
                    .replace('_', "\\_")
            )
        });
    macro_rules! dari {
        () => {
            "FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
        WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = $3 AND NOT d.dihapus
          AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true') AND ($4::text IS NULL OR d.data::text ILIKE $4)"
        };
    }
    let total: i64 = sqlx::query_scalar(concat!("SELECT count(*) ", dari!()))
        .bind(&tenant)
        .bind(p.kantor_id)
        .bind(&tabel)
        .bind(&cari)
        .fetch_one(&s.db)
        .await?;
    let baris: Vec<(Uuid, String, Value)> = sqlx::query_as(concat!(
        "SELECT d.kantor_id, d.row_id, d.data ",
        dari!(),
        " ORDER BY COALESCE(d.data->>'created_at', d.data->>'updated_at', '') DESC, d.row_id LIMIT $5 OFFSET $6"
    ))
    .bind(&tenant)
    .bind(p.kantor_id)
    .bind(&tabel)
    .bind(&cari)
    .bind(per)
    .bind((halaman - 1) * per)
    .fetch_all(&s.db)
    .await?;
    let baris: Vec<Value> = baris
        .into_iter()
        .map(|(kantor_id, row_id, mut data)| {
            bersihkan(&tabel, &row_id, &mut data);
            json!({ "kantor_id": kantor_id, "row_id": row_id, "data": data })
        })
        .collect();
    Ok(ok(
        json!({ "tabel": tabel, "total": total, "halaman": halaman, "per": per, "baris": baris }),
    ))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/data", get(daftar_tabel))
        .route("/data/{tabel}", get(isi_tabel))
}
