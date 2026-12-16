//! Analisis untuk pemilik: perbandingan antar kantor, pelanggan, dan prediksi stok habis.
//! Kontrak: docs/api/laporan.md bagian "Analisis".
use axum::{
    extract::{rejection::QueryRejection, Query, State},
    routing::get,
    Json, Router,
};
use serde_json::{json, Value};

use super::{
    daftar_tanggal, data_per, jalankan4, konteks, paritas::SQL_KASIR, Param, TenantSesi,
    SQL_PENJUALAN_KANTOR,
};
use crate::{
    api::{ok, ApiError},
    AppState,
};

/// $1 tenant, $2 kantor, $3/$4 rentang. Pelanggan dengan belanja terbanyak pada rentang, dan pelanggan yang
/// pernah belanja tetapi tidak kembali lebih dari 30 hari sebelum `sampai`.
const SQL_PELANGGAN: &str = "WITH c AS (
       SELECT d.kantor_id, d.row_id, d.data->>'name' AS nama, COALESCE(d.data->>'phone', '') AS telepon
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'customers' AND NOT d.dihapus
         AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true')),
     t AS (
       SELECT d.kantor_id, d.data->>'customer_id' AS cid, tanggal(left(d.data->>'created_at', 10)) AS tgl, angka(d.data->>'amount') AS jumlah
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
         AND COALESCE(d.data->>'voided_at', '') = '' AND d.data->>'kind' = 'masuk' AND COALESCE(d.data->>'customer_id', '') <> ''
         AND angka(d.data->>'amount') IS NOT NULL),
     a AS (
       SELECT c.kantor_id, c.row_id, c.nama, c.telepon,
              count(t.tgl) FILTER (WHERE t.tgl BETWEEN $3::text::date AND $4::text::date) AS kunjungan,
              COALESCE(sum(t.jumlah) FILTER (WHERE t.tgl BETWEEN $3::text::date AND $4::text::date), 0) AS belanja,
              count(t.tgl) FILTER (WHERE t.tgl <= $4::text::date) AS semua_kunjungan,
              max(t.tgl) FILTER (WHERE t.tgl <= $4::text::date) AS terakhir
       FROM c LEFT JOIN t ON t.kantor_id = c.kantor_id AND t.cid = c.row_id
       GROUP BY 1, 2, 3, 4)
     SELECT json_build_object(
       'jumlah', (SELECT count(*) FROM a),
       'aktif', (SELECT count(*) FROM a WHERE kunjungan > 0),
       'belanja', (SELECT COALESCE(sum(belanja), 0) FROM a),
       'teratas', COALESCE((SELECT json_agg(json_build_object('kantor_id', kantor_id, 'pelanggan_id', row_id, 'nama', nama,
                    'telepon', telepon, 'kunjungan', kunjungan, 'belanja', belanja, 'terakhir', terakhir::text))
                  FROM (SELECT * FROM a WHERE kunjungan > 0 ORDER BY belanja DESC, nama, row_id LIMIT 20) x), '[]'::json),
       'tidak_kembali', COALESCE((SELECT json_agg(json_build_object('kantor_id', kantor_id, 'pelanggan_id', row_id, 'nama', nama,
                    'telepon', telepon, 'kunjungan', semua_kunjungan, 'terakhir', terakhir::text, 'hari', $4::text::date - terakhir))
                  FROM (SELECT * FROM a WHERE $4::text::date - terakhir > 30 ORDER BY terakhir, nama, row_id LIMIT 50) x), '[]'::json))";

/// $1 tenant, $2 kantor, $3/$4 rentang penjualan yang dipakai menghitung rata-rata per hari. Barang berstok yang
/// terjual pada rentang, diurutkan dari yang paling cepat habis.
const SQL_PREDIKSI_STOK: &str = "WITH gerak AS (
       SELECT m.kantor_id, m.data->>'product_id' AS pid, COALESCE(sum(angka(m.data->>'qty')), 0) AS stok
       FROM data_sinkron m JOIN kantor k ON k.id = m.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR m.kantor_id = $2) AND m.tabel = 'stock_moves' AND NOT m.dihapus
       GROUP BY 1, 2),
     p AS (
       SELECT d.kantor_id, d.row_id AS pid, d.data->>'name' AS nama, COALESCE(d.data->>'unit', 'pcs') AS satuan,
              COALESCE(angka(d.data->>'stock'), g.stok, 0) AS stok, COALESCE(angka(d.data->>'min_stock'), 0) AS min_stok
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       LEFT JOIN gerak g ON g.kantor_id = d.kantor_id AND g.pid = d.row_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'products' AND NOT d.dihapus
         AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true') AND COALESCE(d.data->>'track_stock', '1') NOT IN ('0', 'false')),
     nota AS (
       SELECT d.kantor_id, d.row_id
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
         AND COALESCE(d.data->>'voided_at', '') = '' AND d.data->>'kind' = 'masuk' AND d.data->>'module' = 'kasir'
         AND tanggal(left(d.data->>'created_at', 10)) BETWEEN $3::text::date AND $4::text::date),
     laku AS (
       SELECT i.kantor_id, i.data->>'product_id' AS pid, sum(COALESCE(angka(i.data->>'qty'), 0)) AS qty
       FROM data_sinkron i JOIN nota n ON n.kantor_id = i.kantor_id AND n.row_id = i.data->>'transaction_id'
       WHERE i.tabel = 'sale_items' AND NOT i.dihapus GROUP BY 1, 2),
     x AS (
       SELECT p.*, kn.nama AS kantor, l.qty,
              l.qty::numeric / ($4::text::date - $3::text::date + 1) AS per_hari
       FROM p JOIN laku l ON l.kantor_id = p.kantor_id AND l.pid = p.pid JOIN kantor kn ON kn.id = p.kantor_id
       WHERE l.qty > 0)
     SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'kantor', kantor, 'produk_id', pid, 'nama', nama,
              'satuan', satuan, 'stok', stok, 'min_stok', min_stok, 'terjual', qty, 'per_hari', round(per_hari, 2),
              'sisa_hari', GREATEST(floor(stok / per_hari), 0)::int)
              ORDER BY GREATEST(floor(stok / per_hari), 0), nama, pid), '[]'::json)
     FROM (SELECT * FROM x ORDER BY GREATEST(floor(stok / per_hari), 0), nama, pid LIMIT 100) x";

async fn pelanggan(
    State(s): State<AppState>,
    TenantSesi(t): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    daftar_tanggal(s, t, q, SQL_PELANGGAN, "pelanggan").await
}

async fn prediksi_stok(
    State(s): State<AppState>,
    TenantSesi(t): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    daftar_tanggal(s, t, q, SQL_PREDIKSI_STOK, "barang").await
}

/// Penjualan kasir per kantor (SQL_PENJUALAN_KANTOR) digabung dengan ringkasan shift (SQL_KASIR) per kantor.
async fn banding_kantor(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, &tenant, q).await?;
    let jual = jalankan4(&s.db, SQL_PENJUALAN_KANTOR, &k).await?;
    let kasir = jalankan4(&s.db, SQL_KASIR, &k).await?;
    let shift = kasir["shift"].as_array().cloned().unwrap_or_default();
    let baris: Vec<Value> = jual
        .as_array()
        .into_iter()
        .flatten()
        .map(|b| {
            let milik: Vec<&Value> = shift
                .iter()
                .filter(|x| x["kantor_id"] == b["kantor_id"])
                .collect();
            let selisih: Vec<f64> = milik
                .iter()
                .filter_map(|x| x["selisih"].as_f64())
                .collect();
            let penjualan = b["penjualan"].as_f64().unwrap_or(0.0);
            let n = b["jumlah_transaksi"].as_f64().unwrap_or(0.0);
            let retur = b["retur"].as_f64().unwrap_or(0.0);
            json!({
                "kantor_id": b["kantor_id"], "nama": b["nama"],
                "penjualan": penjualan, "transaksi": n, "retur": retur,
                "rata_nota": if n > 0.0 { (penjualan / n).round() } else { 0.0 },
                "persen_retur": if penjualan > 0.0 { (retur / penjualan * 1000.0).round() / 10.0 } else { 0.0 },
                "shift": milik.len(),
                "shift_selisih": selisih.iter().filter(|v| v.abs() >= 1.0).count(),
                "kurang_kas": selisih.iter().filter(|v| **v < 0.0).map(|v| -v).sum::<f64>(),
            })
        })
        .collect();
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai,
        "data_per": data_per(&s.db, &tenant, k.kantor).await?, "kantor": baris,
    })))
}

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/laporan/analisis/kantor", get(banding_kantor))
        .route("/laporan/analisis/pelanggan", get(pelanggan))
        .route("/laporan/analisis/stok", get(prediksi_stok))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::tes_util::*;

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

    async fn nota(db: &PgPool, k: Uuid, id: &str, tgl: &str, jumlah: i64, pelanggan: &str) {
        baris(
            db,
            k,
            "transactions",
            id,
            json!({ "kind": "masuk", "module": "kasir", "amount": jumlah,
            "created_at": format!("{tgl} 10:00:00"), "customer_id": pelanggan, "paid": 1 }),
        )
        .await;
    }

    async fn ambil(db: &PgPool, cookie: &str, path: &str) -> Value {
        let (st, _, b) = kirim(db, "GET", path, json!(null), Some(cookie)).await;
        assert_eq!(st, StatusCode::OK, "{path}: {b}");
        b["data"].clone()
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn analisis_kantor_pelanggan_dan_prediksi_stok(db: PgPool) {
        let pemilik = buat_user(&db, "p@x.id", "owner").await;
        let t = buat_tenant(&db, "Warung", pemilik).await;
        let (pusat, cabang) = (
            kantor(&db, t, "Pusat").await,
            kantor(&db, t, "Cabang").await,
        );
        for (id, nama) in [("c1", "Ani"), ("c2", "Budi"), ("c3", "Cici")] {
            baris(&db, pusat, "customers", id, json!({ "name": nama })).await;
        }
        nota(&db, pusat, "t1", "2026-12-10", 50_000, "c1").await;
        nota(&db, pusat, "t2", "2026-12-12", 30_000, "c2").await;
        nota(&db, pusat, "t3", "2026-10-01", 10_000, "c3").await;
        nota(&db, cabang, "t4", "2026-12-11", 20_000, "").await;
        baris(
            &db,
            pusat,
            "products",
            "p1",
            json!({ "name": "Gula", "stock": 10 }),
        )
        .await;
        baris(
            &db,
            pusat,
            "products",
            "p2",
            json!({ "name": "Kopi", "stock": 100 }),
        )
        .await;
        baris(
            &db,
            pusat,
            "products",
            "p3",
            json!({ "name": "Garam", "stock": 5 }),
        )
        .await;
        baris(
            &db,
            pusat,
            "sale_items",
            "i1",
            json!({ "transaction_id": "t1", "product_id": "p1", "qty": 10 }),
        )
        .await;
        baris(
            &db,
            pusat,
            "sale_items",
            "i2",
            json!({ "transaction_id": "t2", "product_id": "p2", "qty": 10 }),
        )
        .await;
        baris(&db, pusat, "shifts", "s1", json!({ "device_code": "A", "opened_at": "2026-12-10 08:00:00",
            "closed_at": "2026-12-10 20:00:00", "opening_cash": 0, "expected_cash": 100_000, "counted_cash": 90_000 }))
        .await;
        let c = masuk(&db, "p@x.id").await;
        let q = "dari=2026-12-01&sampai=2026-12-20";

        let k = ambil(&db, &c, &format!("/api/v1/laporan/analisis/kantor?{q}")).await;
        let k = k["kantor"].as_array().unwrap();
        let pusat_b = k.iter().find(|b| b["nama"] == "Pusat").unwrap();
        assert_eq!(
            (
                &pusat_b["penjualan"],
                &pusat_b["transaksi"],
                &pusat_b["rata_nota"]
            ),
            (&json!(80_000.0), &json!(2.0), &json!(40_000.0))
        );
        assert_eq!(
            (&pusat_b["shift_selisih"], &pusat_b["kurang_kas"]),
            (&json!(1), &json!(10_000.0))
        );
        assert_eq!(
            k.iter().find(|b| b["nama"] == "Cabang").unwrap()["shift"],
            0
        );

        let p = ambil(&db, &c, &format!("/api/v1/laporan/analisis/pelanggan?{q}")).await
            ["pelanggan"]
            .clone();
        assert_eq!((&p["jumlah"], &p["aktif"]), (&json!(3), &json!(2)));
        assert_eq!(p["teratas"][0]["nama"], "Ani");
        assert_eq!(p["tidak_kembali"].as_array().unwrap().len(), 1);
        assert_eq!(
            (
                &p["tidak_kembali"][0]["nama"],
                &p["tidak_kembali"][0]["hari"]
            ),
            (&json!("Cici"), &json!(80))
        );

        // 20 hari: Gula 10 terjual (0,5/hari) stok 10 → 20 hari; Kopi 0,5/hari stok 100 → 200 hari; Garam tidak laku.
        let s =
            ambil(&db, &c, &format!("/api/v1/laporan/analisis/stok?{q}")).await["barang"].clone();
        let s = s.as_array().unwrap();
        assert_eq!(s.len(), 2);
        assert_eq!(
            (&s[0]["nama"], &s[0]["sisa_hari"]),
            (&json!("Gula"), &json!(20))
        );
        assert_eq!(s[1]["sisa_hari"], 200);

        // Tenant lain tidak bisa membaca.
        let lain = buat_user(&db, "l@x.id", "owner").await;
        buat_tenant(&db, "Lain", lain).await;
        let cl = masuk(&db, "l@x.id").await;
        let k = ambil(&db, &cl, &format!("/api/v1/laporan/analisis/kantor?{q}")).await;
        assert_eq!(k["kantor"], json!([]));
    }
}
