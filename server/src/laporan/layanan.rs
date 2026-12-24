//! Laporan Rental Waktu dan Loker; angkanya sama dengan `rental_report` (crates/core/src/rental.rs) di aplikasi desktop UsahaKu.
use axum::{
    extract::{rejection::QueryRejection, Query, State},
    routing::get,
    Json, Router,
};
use serde_json::Value;

use super::{daftar_tanggal, Param, TenantSesi};
use crate::{api::ApiError, AppState};

/// Sesi rental SELESAI pada periode (menurut `ended_at`). Menit = lama pakai dikurangi jeda; pendapatan = tarif open + harga paket + jualan tambahan.
/// `berjalan` = sesi yang belum selesai saat ini (tidak menurut periode).
const SQL_RENTAL: &str = concat!(
    "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('rental_units', 'rental_sessions', 'rental_items')),
     s AS (SELECT x.kantor_id, x.row_id AS id, COALESCE(u.data->>'name', 'Tanpa unit') AS unit, COALESCE(x.data->>'customer', '') AS pelanggan,
                  x.data->>'started_at' AS mulai, x.data->>'ended_at' AS selesai, COALESCE(x.data->>'package_id', '') <> '' AS paket,
                  COALESCE(angka(x.data->>'fee'), 0) + COALESCE(angka(x.data->>'package_price'), 0) AS tarif,
                  COALESCE((SELECT sum(angka(i.data->>'qty') * angka(i.data->>'price')) FROM d i WHERE i.tabel = 'rental_items' AND i.kantor_id = x.kantor_id
                             AND i.data->>'session_id' = x.row_id AND COALESCE(i.data->>'deleted', '0') NOT IN ('1', 'true')), 0) AS jualan,
                  CASE WHEN x.data->>'started_at' ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}:[0-9]{2}' AND x.data->>'ended_at' ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}:[0-9]{2}'
                       THEN greatest(0, round(extract(epoch FROM (replace(x.data->>'ended_at', 'T', ' ')::timestamp - replace(x.data->>'started_at', 'T', ' ')::timestamp)) / 60
                                              - COALESCE(angka(x.data->>'paused_min'), 0))) ELSE 0 END::bigint AS menit
           FROM d x LEFT JOIN d u ON u.kantor_id = x.kantor_id AND u.tabel = 'rental_units' AND u.row_id = x.data->>'unit_id'
           WHERE x.tabel = 'rental_sessions' AND COALESCE(x.data->>'ended_at', '') <> '' AND tanggal(left(x.data->>'ended_at', 10)) ", rentang!(), ")
     SELECT json_build_object(
       'sesi', (SELECT count(*) FROM s), 'menit', (SELECT COALESCE(sum(menit), 0) FROM s), 'paket', (SELECT count(*) FROM s WHERE paket),
       'jualan', (SELECT COALESCE(sum(jualan), 0) FROM s), 'pendapatan', (SELECT COALESCE(sum(tarif + jualan), 0) FROM s),
       'berjalan', (SELECT count(*) FROM d WHERE tabel = 'rental_sessions' AND COALESCE(data->>'ended_at', '') = ''),
       'per_unit', COALESCE((SELECT json_agg(json_build_object('nama', unit, 'sesi', n, 'menit', m, 'paket', p, 'pendapatan', j) ORDER BY unit COLLATE \"C\")
                             FROM (SELECT unit, count(*) AS n, sum(menit) AS m, count(*) FILTER (WHERE paket) AS p, sum(tarif + jualan) AS j FROM s GROUP BY unit) x), '[]'::json),
       'sesi_daftar', COALESCE((SELECT json_agg(json_build_object('id', id, 'kantor_id', kantor_id, 'unit', unit, 'pelanggan', pelanggan, 'mulai', mulai, 'selesai', selesai,
                                'menit', menit, 'paket', paket, 'tarif', tarif, 'jualan', jualan) ORDER BY selesai DESC)
                                FROM (SELECT * FROM s ORDER BY selesai DESC LIMIT 200) y), '[]'::json))"
);

/// Barang titipan Loker yang DIAMBIL pada periode (menurut `picked_at`); pendapatan = biaya + denda + iuran langganan (tagihan menurut `created_at`).
/// `dititip` = barang yang belum diambil saat ini; `langganan` = langganan aktif.
const SQL_LOKER: &str = concat!(
    "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('locker_types', 'locker_items', 'locker_subs', 'locker_sub_bills')),
     s AS (SELECT x.kantor_id, x.row_id AS id, x.data->>'ticket_no' AS no, COALESCE(t.data->>'name', 'Tanpa jenis') AS jenis, COALESCE(x.data->>'customer', '') AS pelanggan,
                  x.data->>'stored_at' AS titip, x.data->>'picked_at' AS ambil, COALESCE(angka(x.data->>'lost'), 0) AS hilang,
                  COALESCE(angka(x.data->>'fee'), 0) AS biaya, COALESCE(angka(x.data->>'fine'), 0) AS denda, COALESCE(x.data->>'sub_id', '') <> '' AS langganan
           FROM d x LEFT JOIN d t ON t.kantor_id = x.kantor_id AND t.tabel = 'locker_types' AND t.row_id = x.data->>'type_id'
           WHERE x.tabel = 'locker_items' AND COALESCE(x.data->>'picked_at', '') <> '' AND tanggal(left(x.data->>'picked_at', 10)) ", rentang!(), "),
     iuran AS (SELECT COALESCE(sum(angka(data->>'amount')), 0) AS jumlah FROM d
               WHERE tabel = 'locker_sub_bills' AND tanggal(left(data->>'created_at', 10)) ", rentang!(), ")
     SELECT json_build_object(
       'diambil', (SELECT count(*) FROM s), 'hilang', (SELECT COALESCE(sum(hilang), 0) FROM s), 'biaya', (SELECT COALESCE(sum(biaya), 0) FROM s),
       'denda', (SELECT COALESCE(sum(denda), 0) FROM s), 'iuran', (SELECT jumlah FROM iuran),
       'pendapatan', (SELECT COALESCE(sum(biaya + denda), 0) FROM s) + (SELECT jumlah FROM iuran),
       'dititip', (SELECT count(*) FROM d WHERE tabel = 'locker_items' AND COALESCE(data->>'picked_at', '') = ''),
       'langganan', (SELECT count(*) FROM d WHERE tabel = 'locker_subs' AND COALESCE(data->>'active', '1') IN ('1', 'true') AND COALESCE(data->>'deleted', '0') NOT IN ('1', 'true')),
       'per_jenis', COALESCE((SELECT json_agg(json_build_object('nama', jenis, 'diambil', n, 'hilang', h, 'biaya', b, 'denda', f) ORDER BY jenis COLLATE \"C\")
                              FROM (SELECT jenis, count(*) AS n, sum(hilang) AS h, sum(biaya) AS b, sum(denda) AS f FROM s GROUP BY jenis) x), '[]'::json),
       'barang', COALESCE((SELECT json_agg(json_build_object('id', id, 'kantor_id', kantor_id, 'no', no, 'jenis', jenis, 'pelanggan', pelanggan, 'titip', titip, 'ambil', ambil,
                           'hilang', hilang, 'biaya', biaya, 'denda', denda, 'langganan', langganan) ORDER BY ambil DESC)
                           FROM (SELECT * FROM s ORDER BY ambil DESC LIMIT 200) y), '[]'::json))"
);

macro_rules! laporan {
    ($($nama:ident => $sql:ident),* $(,)?) => {
        $(async fn $nama(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
            daftar_tanggal(s, t, q, $sql, "laporan").await
        })*
    };
}
laporan! { rental => SQL_RENTAL, loker => SQL_LOKER }

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/laporan/rental", get(rental)).route("/laporan/loker", get(loker))
}
