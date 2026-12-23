//! Laporan Parkiran dan Jurnal manual; angkanya sama dengan `parking_report` (crates/core/src/parkir.rs) dan
//! `manual_journals` (crates/core/src/ledger.rs) di aplikasi desktop UsahaKu.
use axum::{
    extract::{rejection::QueryRejection, Query, State},
    routing::get,
    Json, Router,
};
use serde_json::Value;

use super::{daftar_tanggal, Param, TenantSesi};
use crate::{api::ApiError, AppState};

/// Per jenis kendaraan: kendaraan yang KELUAR pada periode (menurut `exited_at`). Langganan = keluar gratis. Rata-rata menit dibulatkan.
/// Pendapatan iuran = tagihan langganan menurut `created_at`. `di_dalam` = karcis yang belum keluar saat ini (tidak menurut periode).
const SQL_PARKIR: &str = concat!(
    "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('parking_types', 'parking_sessions', 'parking_sub_bills')),
     s AS (SELECT kantor_id, data->>'type_id' AS jenis, COALESCE(data->>'sub_id', '') <> '' AS langganan,
                  COALESCE(angka(data->>'lost'), 0) AS hilang, COALESCE(angka(data->>'fee'), 0) AS tarif, COALESCE(angka(data->>'fine'), 0) AS denda,
                  CASE WHEN data->>'entered_at' ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}:[0-9]{2}'
                        AND data->>'exited_at' ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}:[0-9]{2}'
                       THEN extract(epoch FROM (replace(data->>'exited_at', 'T', ' ')::timestamp - replace(data->>'entered_at', 'T', ' ')::timestamp)) / 60 END AS menit
           FROM d WHERE tabel = 'parking_sessions' AND COALESCE(data->>'exited_at', '') <> ''
             AND tanggal(left(data->>'exited_at', 10)) ", rentang!(), "),
     per AS (SELECT s.kantor_id, s.jenis, COALESCE(t.data->>'name', 'Tanpa jenis') AS nama, count(*) AS n, count(*) FILTER (WHERE langganan) AS langganan,
                    sum(hilang) AS hilang, sum(tarif) AS tarif, sum(denda) AS denda, round(avg(menit))::bigint AS rata
             FROM s LEFT JOIN d t ON t.kantor_id = s.kantor_id AND t.tabel = 'parking_types' AND t.row_id = s.jenis
             GROUP BY s.kantor_id, s.jenis, t.data->>'name'),
     iuran AS (SELECT COALESCE(sum(angka(data->>'amount')), 0) AS jumlah FROM d
               WHERE tabel = 'parking_sub_bills' AND tanggal(left(data->>'created_at', 10)) ", rentang!(), ")
     SELECT json_build_object(
       'iuran', (SELECT jumlah FROM iuran),
       'total', (SELECT COALESCE(sum(tarif + denda), 0) FROM per) + (SELECT jumlah FROM iuran),
       'keluar', (SELECT COALESCE(sum(n), 0) FROM per),
       'di_dalam', (SELECT count(*) FROM d WHERE tabel = 'parking_sessions' AND COALESCE(data->>'exited_at', '') = ''),
       'per_jenis', COALESCE((SELECT json_agg(json_build_object('nama', nama, 'keluar', n, 'langganan', langganan, 'hilang', hilang,
                                'tarif', tarif, 'denda', denda, 'rata_menit', COALESCE(rata, 0)) ORDER BY nama COLLATE \"C\") FROM per), '[]'::json))"
);

/// Jurnal penyesuaian menurut tanggal jurnal; total = jumlah debit; `dibalik` = ada jurnal lain yang membalikkannya.
const SQL_JURNAL_MANUAL: &str = concat!(
    "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('manual_journals', 'manual_journal_lines', 'users')),
     j AS (SELECT kantor_id, row_id, data->>'number' AS nomor, data->>'date' AS tgl, COALESCE(data->>'description', '') AS uraian,
                  data->>'reverses' AS membalik, data->>'user_id' AS pengguna
           FROM d WHERE tabel = 'manual_journals' AND COALESCE(data->>'deleted', '0') NOT IN ('1', 'true')
             AND tanggal(left(data->>'date', 10)) ", rentang!(), ")
     SELECT COALESCE(json_agg(json_build_object('nomor', nomor, 'tanggal', tgl, 'uraian', uraian, 'kantor_id', kantor_id,
        'total', COALESCE((SELECT sum(angka(l.data->>'debit')) FROM d l WHERE l.tabel = 'manual_journal_lines' AND l.kantor_id = j.kantor_id
                            AND l.data->>'journal_id' = j.row_id AND COALESCE(l.data->>'deleted', '0') NOT IN ('1', 'true')), 0),
        'membalik', (SELECT b.data->>'number' FROM d b WHERE b.tabel = 'manual_journals' AND b.kantor_id = j.kantor_id AND b.row_id = j.membalik),
        'dibalik', EXISTS (SELECT 1 FROM d b WHERE b.tabel = 'manual_journals' AND b.kantor_id = j.kantor_id AND b.data->>'reverses' = j.row_id),
        'pengguna', (SELECT u.data->>'name' FROM d u WHERE u.tabel = 'users' AND u.kantor_id = j.kantor_id AND u.row_id = j.pengguna))
        ORDER BY tgl DESC, nomor DESC), '[]'::json) FROM j"
);

macro_rules! laporan {
    ($($nama:ident => $sql:ident),* $(,)?) => {
        $(async fn $nama(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
            daftar_tanggal(s, t, q, $sql, "laporan").await
        })*
    };
}
laporan! { parkir => SQL_PARKIR, jurnal_manual => SQL_JURNAL_MANUAL }

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/laporan/parkir", get(parkir))
        .route("/laporan/jurnal-manual", get(jurnal_manual))
}
