//! Laporan hanya-baca untuk tabel sinkron yang belum punya laporan: pesanan pembelian, promo, member (saldo dan poin),
//! serta pinjaman, aset, dan biaya berulang. Semuanya per kantor atau gabungan ($1 tenant, $2 kantor). Kontrak: docs/api/laporan.md.
use axum::{
    extract::{rejection::QueryRejection, Query, State},
    routing::get,
    Json, Router,
};
use serde_json::Value;

use super::{master, ParamKantor, TenantSesi};
use crate::{api::ApiError, AppState};

/// Pesanan pembelian beserta total item. Nilai = jumlah pesan × harga beli; sisa = pesan − diterima.
const SQL_PESANAN: &str = "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
         AND d.tabel IN ('purchase_orders', 'purchase_order_items', 'suppliers') AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true')),
     item AS (SELECT kantor_id, data->>'order_id' AS oid, count(*) AS baris, sum(COALESCE(angka(data->>'qty'), 0)) AS qty,
                     sum(COALESCE(angka(data->>'received'), 0)) AS diterima,
                     sum(COALESCE(angka(data->>'qty'), 0) * COALESCE(angka(data->>'cost'), 0)) AS nilai
              FROM d WHERE tabel = 'purchase_order_items' GROUP BY 1, 2),
     hasil AS (SELECT o.kantor_id, o.row_id AS pesanan_id, COALESCE(o.data->>'number', '') AS nomor, COALESCE(s.data->>'name', '') AS pemasok,
                      COALESCE(o.data->>'status', '') AS status, COALESCE(o.data->>'expected_date', '') AS perkiraan_tiba,
                      left(COALESCE(o.data->>'created_at', ''), 10) AS dibuat, COALESCE(i.baris, 0) AS item, COALESCE(i.qty, 0) AS qty,
                      COALESCE(i.diterima, 0) AS diterima, GREATEST(COALESCE(i.qty, 0) - COALESCE(i.diterima, 0), 0) AS sisa,
                      COALESCE(i.nilai, 0) AS nilai
               FROM d o LEFT JOIN item i ON i.kantor_id = o.kantor_id AND i.oid = o.row_id
               LEFT JOIN d s ON s.tabel = 'suppliers' AND s.kantor_id = o.kantor_id AND s.row_id = o.data->>'supplier_id'
               WHERE o.tabel = 'purchase_orders' ORDER BY dibuat DESC, nomor, o.row_id)
     SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'pesanan_id', pesanan_id, 'nomor', nomor, 'pemasok', pemasok,
              'status', status, 'perkiraan_tiba', perkiraan_tiba, 'dibuat', dibuat, 'item', item, 'qty', qty, 'diterima', diterima,
              'sisa', sisa, 'nilai', nilai)), '[]'::json) FROM hasil";

/// Aturan promo (percent = persen, amount = rupiah, bxgy = beli X gratis Y). Pemakaian tidak dihitung: desktop tidak menyimpan hitungannya.
const SQL_PROMO: &str = "WITH hasil AS (
       SELECT d.kantor_id, d.row_id AS promo_id, COALESCE(d.data->>'name', '') AS nama, COALESCE(d.data->>'code', '') AS kode,
              COALESCE(d.data->>'kind', '') AS jenis, COALESCE(angka(d.data->>'value'), 0) AS nilai,
              COALESCE(angka(d.data->>'buy_qty'), 0) AS beli, COALESCE(angka(d.data->>'free_qty'), 0) AS gratis,
              COALESCE(angka(d.data->>'min_total'), 0) AS belanja_min, COALESCE(d.data->>'start_date', '') AS mulai,
              COALESCE(d.data->>'end_date', '') AS selesai, COALESCE(d.data->>'days', '') AS hari,
              COALESCE(d.data->>'start_time', '') AS jam_mulai, COALESCE(d.data->>'end_time', '') AS jam_selesai,
              COALESCE(angka(d.data->>'max_uses'), 0) AS maks_pakai, COALESCE(d.data->>'active', '1') IN ('1', 'true') AS aktif
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'promos' AND NOT d.dihapus
         AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true')
       ORDER BY aktif DESC, 3, 2)
     SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'promo_id', promo_id, 'nama', nama, 'kode', kode, 'jenis', jenis,
              'nilai', nilai, 'beli', beli, 'gratis', gratis, 'belanja_min', belanja_min, 'mulai', mulai, 'selesai', selesai, 'hari', hari,
              'jam_mulai', jam_mulai, 'jam_selesai', jam_selesai, 'maks_pakai', maks_pakai, 'aktif', aktif)), '[]'::json) FROM hasil";

/// Member: pelanggan bernomor member atau yang punya saldo/poin. Saldo dan poin = jumlah mutasinya; paket = paket yang belum kedaluwarsa (WIB).
const SQL_MEMBER: &str = "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
         AND d.tabel IN ('customers', 'balance_moves', 'point_moves', 'member_packages') AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true')),
     saldo AS (SELECT kantor_id, data->>'customer_id' AS cid, sum(COALESCE(angka(data->>'amount'), 0)) AS n FROM d WHERE tabel = 'balance_moves' GROUP BY 1, 2),
     poin AS (SELECT kantor_id, data->>'customer_id' AS cid, sum(COALESCE(angka(data->>'amount'), 0)) AS n FROM d WHERE tabel = 'point_moves' GROUP BY 1, 2),
     paket AS (SELECT kantor_id, data->>'customer_id' AS cid, count(*) AS n FROM d
               WHERE tabel = 'member_packages' AND (COALESCE(data->>'expires', '') = '' OR data->>'expires' >= to_char(now() AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD'))
               GROUP BY 1, 2),
     hasil AS (SELECT c.kantor_id, c.row_id AS pelanggan_id, COALESCE(c.data->>'name', '') AS nama, COALESCE(c.data->>'phone', '') AS telepon,
                      COALESCE(c.data->>'member_no', '') AS no_member, COALESCE(s.n, 0) AS saldo, COALESCE(p.n, 0) AS poin, COALESCE(k.n, 0) AS paket
               FROM d c LEFT JOIN saldo s ON s.kantor_id = c.kantor_id AND s.cid = c.row_id
               LEFT JOIN poin p ON p.kantor_id = c.kantor_id AND p.cid = c.row_id
               LEFT JOIN paket k ON k.kantor_id = c.kantor_id AND k.cid = c.row_id
               WHERE c.tabel = 'customers' AND (COALESCE(c.data->>'member_no', '') <> '' OR COALESCE(s.n, 0) <> 0 OR COALESCE(p.n, 0) <> 0 OR COALESCE(k.n, 0) > 0)
               ORDER BY 3, 2)
     SELECT json_build_object('member', COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'pelanggan_id', pelanggan_id, 'nama', nama,
              'telepon', telepon, 'no_member', no_member, 'saldo', saldo, 'poin', poin, 'paket_aktif', paket)), '[]'::json),
            'total_saldo', COALESCE(sum(saldo), 0), 'total_poin', COALESCE(sum(poin), 0)) FROM hasil";

/// Pinjaman (cicilan pokok = pokok ÷ tenor dibulatkan ke bawah, cicilan terakhir menutup sisa; bunga per bulan tetap), aset (susut
/// garis lurus per hari sampai hari ini WIB, sama dengan desktop), dan biaya berulang.
const SQL_PINJAMAN_ASET: &str = "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
         AND d.tabel IN ('loans', 'assets', 'recurring_costs') AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true')),
     hari AS (SELECT (now() AT TIME ZONE 'Asia/Jakarta')::date AS ini),
     pj AS (SELECT kantor_id, row_id, COALESCE(data->>'name', '') AS nama, COALESCE(angka(data->>'principal'), 0) AS pokok,
                   COALESCE(angka(data->>'tenor'), 0) AS tenor, COALESCE(angka(data->>'interest'), 0) AS bunga,
                   COALESCE(angka(data->>'day'), 1) AS tanggal, COALESCE(angka(data->>'paid_n'), 0) AS dibayar,
                   COALESCE(data->>'last_period', '') AS terakhir
            FROM d WHERE tabel = 'loans'),
     pj2 AS (SELECT *, div(pokok, NULLIF(tenor, 0)) AS cicilan,
                    CASE WHEN tenor <= 0 OR dibayar >= tenor THEN 0 ELSE pokok - div(pokok, tenor) * dibayar END AS sisa
             FROM pj),
     aset AS (SELECT a.kantor_id, a.row_id, COALESCE(a.data->>'name', '') AS nama, COALESCE(angka(a.data->>'cost'), 0) AS harga,
                     tanggal(a.data->>'bought') AS beli, COALESCE(angka(a.data->>'life_months'), 0) AS umur,
                     COALESCE(angka(a.data->>'salvage'), 0) AS residu
              FROM d a WHERE a.tabel = 'assets'),
     aset2 AS (SELECT *, CASE WHEN umur > 0 THEN div(harga - residu, umur) ELSE 0 END AS susut_bulan,
                      CASE WHEN umur > 0 AND beli IS NOT NULL THEN
                        div((harga - residu) * LEAST(GREATEST((SELECT ini FROM hari) + 1 - beli, 0), (beli + umur::int * interval '1 month')::date - beli),
                            GREATEST((beli + umur::int * interval '1 month')::date - beli, 1))
                      ELSE 0 END AS akumulasi
               FROM aset)
     SELECT json_build_object(
       'pinjaman', COALESCE((SELECT json_agg(json_build_object('kantor_id', kantor_id, 'pinjaman_id', row_id, 'nama', nama, 'pokok', pokok, 'tenor', tenor,
                  'bunga_per_bulan', bunga, 'tanggal_bayar', tanggal, 'sudah_dibayar', dibayar, 'sisa_pokok', sisa, 'lunas', tenor > 0 AND dibayar >= tenor,
                  'cicilan_berikut', CASE WHEN tenor <= 0 OR dibayar >= tenor THEN 0
                                          ELSE (CASE WHEN dibayar + 1 = tenor THEN sisa ELSE cicilan END) + bunga END,
                  'terakhir_dibayar', terakhir) ORDER BY (tenor > 0 AND dibayar >= tenor), nama COLLATE \"C\", row_id) FROM pj2), '[]'::json),
       'aset', COALESCE((SELECT json_agg(json_build_object('kantor_id', kantor_id, 'aset_id', row_id, 'nama', nama, 'harga', harga,
                  'tanggal_beli', COALESCE(beli::text, ''), 'umur_bulan', umur, 'nilai_sisa', residu, 'susut_per_bulan', susut_bulan,
                  'akumulasi_susut', akumulasi, 'nilai_buku', harga - akumulasi) ORDER BY beli DESC NULLS LAST, nama COLLATE \"C\", row_id) FROM aset2), '[]'::json),
       'biaya_berulang', COALESCE((SELECT json_agg(json_build_object('kantor_id', kantor_id, 'biaya_id', row_id, 'nama', COALESCE(data->>'name', ''),
                  'kategori', COALESCE(data->>'category', ''), 'jumlah', COALESCE(angka(data->>'amount'), 0), 'tanggal', COALESCE(angka(data->>'day'), 1),
                  'metode', COALESCE(data->>'method', ''), 'terakhir_dibayar', COALESCE(data->>'last_period', ''))
                  ORDER BY COALESCE(data->>'name', ''), row_id) FROM d WHERE tabel = 'recurring_costs'), '[]'::json))";

async fn pesanan_pembelian(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<ParamKantor>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    master(&s, &t, q, SQL_PESANAN, "pesanan").await
}

async fn promo(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<ParamKantor>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    master(&s, &t, q, SQL_PROMO, "promo").await
}

async fn member(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<ParamKantor>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    master(&s, &t, q, SQL_MEMBER, "member").await
}

async fn pinjaman_aset(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<ParamKantor>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    master(&s, &t, q, SQL_PINJAMAN_ASET, "pinjaman_aset").await
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/laporan/pesanan-pembelian", get(pesanan_pembelian))
        .route("/laporan/promo", get(promo))
        .route("/laporan/member", get(member))
        .route("/laporan/pinjaman-aset", get(pinjaman_aset))
}
