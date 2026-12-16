//! Dasbor pemilik yang angkanya sama dengan ringkasan di aplikasi desktop UsahaKu (`Db::summary`, crates/core/src/lib.rs).
//! Beda dengan `/laporan/ringkasan` (omzet usaha per hari): di sini pemasukan = semua pembayaran masuk pada rentang,
//! persis seperti kartu Dasbor di aplikasi, termasuk semua modul.
use axum::{
    extract::{rejection::QueryRejection, Query, State},
    routing::get,
    Json, Router,
};
use serde_json::Value;

use super::{daftar_tanggal, Param, TenantSesi};
use crate::{api::ApiError, AppState};

const SQL_DASBOR: &str = concat!(
    "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('transactions', 'payments', 'sale_items', 'return_items', 'products', 'laundry_orders', 'bookings', 'rent_bills')),
     tx AS (SELECT kantor_id, row_id, data->>'kind' AS jenis, COALESCE(data->>'module', '') AS modul,
                   COALESCE(angka(data->>'amount'), 0) AS jumlah, COALESCE(angka(data->>'discount'), 0) AS diskon,
                   COALESCE(data->>'paid', '1') NOT IN ('0', 'false') AS lunas, tanggal(left(data->>'created_at', 10)) AS tgl
            FROM d WHERE tabel = 'transactions' AND COALESCE(data->>'voided_at', '') = ''),
     bayar AS (SELECT p.kantor_id, p.data->>'transaction_id' AS trx, COALESCE(angka(p.data->>'amount'), 0) AS jumlah,
                      tanggal(left(p.data->>'created_at', 10)) AS tgl FROM d p WHERE p.tabel = 'payments'),
     masuk AS (SELECT t.modul, b.jumlah, t.jenis FROM bayar b JOIN tx t ON t.kantor_id = b.kantor_id AND t.row_id = b.trx WHERE b.tgl ", rentang!(), "),
     nota AS (SELECT * FROM tx WHERE tgl ", rentang!(), "),
     brs AS (SELECT i.data->>'product_id' AS pid, COALESCE(i.data->>'name', '') AS nama, COALESCE(angka(i.data->>'qty'), 0) AS qty,
                    COALESCE(angka(i.data->>'price'), 0) AS harga, COALESCE(angka(i.data->>'discount'), 0) AS diskon,
                    COALESCE(angka(i.data->>'cost'), 0) AS modal, i.row_id AS id, i.kantor_id
             FROM d i JOIN nota n ON n.kantor_id = i.kantor_id AND n.row_id = i.data->>'transaction_id' WHERE i.tabel = 'sale_items'),
     retur AS (SELECT COALESCE(angka(r.data->>'amount'), 0) - COALESCE(angka(r.data->>'qty'), 0) * COALESCE(angka(si.data->>'cost'), 0) AS laba
               FROM d r JOIN nota n ON n.kantor_id = r.kantor_id AND n.row_id = r.data->>'transaction_id'
               JOIN d si ON si.kantor_id = r.kantor_id AND si.tabel = 'sale_items' AND si.row_id = r.data->>'sale_item_id'
               WHERE r.tabel = 'return_items'),
     produk AS (SELECT row_id AS id, COALESCE(data->>'name', '') AS nama, COALESCE(angka(data->>'stock'), 0) AS stok, COALESCE(angka(data->>'min_stock'), 0) AS min_stok
                FROM d WHERE tabel = 'products' AND COALESCE(data->>'deleted', '0') NOT IN ('1', 'true') AND COALESCE(data->>'track_stock', '1') NOT IN ('0', 'false')),
     pemasukan AS (SELECT COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0) AS m, COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0) AS k FROM masuk)
     SELECT json_build_object(
       'pemasukan', (SELECT m FROM pemasukan), 'pengeluaran', (SELECT k FROM pemasukan), 'bersih', (SELECT m - k FROM pemasukan),
       'transaksi', (SELECT count(*) FROM nota),
       'piutang', (SELECT COALESCE(sum(t.jumlah - COALESCE((SELECT sum(b.jumlah) FROM bayar b WHERE b.kantor_id = t.kantor_id AND b.trx = t.row_id), 0)), 0)
                   FROM tx t WHERE NOT t.lunas AND t.jenis = 'masuk'),
       'laba_kotor', (SELECT COALESCE(sum(qty * harga - diskon - qty * modal), 0) FROM brs)
                     - (SELECT COALESCE(sum(diskon), 0) FROM nota WHERE modul = 'kasir' AND jenis = 'masuk')
                     - (SELECT COALESCE(sum(laba), 0) FROM retur),
       'per_modul', COALESCE((SELECT json_agg(json_build_object('modul', modul, 'total', total) ORDER BY total DESC, modul COLLATE \"C\")
                              FROM (SELECT modul, sum(jumlah) AS total FROM masuk WHERE jenis = 'masuk' GROUP BY modul) x), '[]'::json),
       'terlaris', COALESCE((SELECT json_agg(json_build_object('nama', nama, 'qty', qty, 'total', total) ORDER BY qty DESC, nama COLLATE \"C\")
                             FROM (SELECT min(nama) AS nama, sum(qty) AS qty, sum(qty * harga - diskon)::bigint AS total FROM brs GROUP BY pid
                                   ORDER BY sum(qty) DESC, min(nama) COLLATE \"C\" LIMIT 5) x), '[]'::json),
       'stok_menipis', COALESCE((SELECT json_agg(json_build_object('produk_id', id, 'nama', nama, 'stok', stok, 'min_stok', min_stok) ORDER BY stok, nama COLLATE \"C\")
                                 FROM (SELECT * FROM produk WHERE stok <= min_stok ORDER BY stok, nama COLLATE \"C\" LIMIT 10) x), '[]'::json),
       'laundry_berjalan', (SELECT count(*) FROM d WHERE tabel = 'laundry_orders' AND COALESCE(data->>'status', '') <> 'diambil'),
       'jadwal_hari_ini', (SELECT count(*) FROM d WHERE tabel = 'bookings' AND data->>'status' = 'dijadwalkan'
                                AND tanggal(left(data->>'start_at', 10)) = (now() AT TIME ZONE 'Asia/Jakarta')::date),
       'tagihan_sewa_belum', (SELECT count(*) FROM d b LEFT JOIN tx t ON t.kantor_id = b.kantor_id AND t.row_id = b.data->>'transaction_id'
                                WHERE b.tabel = 'rent_bills' AND NOT COALESCE(t.lunas, false)))"
);

async fn dasbor(
    State(s): State<AppState>,
    TenantSesi(t): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    daftar_tanggal(s, t, q, SQL_DASBOR, "dasbor").await
}

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/laporan/dasbor", get(dasbor))
}
