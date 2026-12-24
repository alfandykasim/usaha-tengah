//! Laporan Parkiran, Jurnal manual, dan Warung & Kafe (F&B); angkanya sama dengan `parking_report` (crates/core/src/parkir.rs) dan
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
     karcis AS (SELECT s.kantor_id, s.row_id AS id, s.data->>'ticket_no' AS no, COALESCE(s.data->>'plate', '') AS plat, COALESCE(t.data->>'name', '') AS jenis,
                       s.data->>'entered_at' AS masuk, COALESCE(s.data->>'exited_at', '') AS keluar, COALESCE(s.data->>'sub_id', '') <> '' AS langganan,
                       COALESCE(angka(s.data->>'lost'), 0) AS hilang, COALESCE(angka(s.data->>'fee'), 0) AS tarif, COALESCE(angka(s.data->>'fine'), 0) AS denda
                FROM d s LEFT JOIN d t ON t.kantor_id = s.kantor_id AND t.tabel = 'parking_types' AND t.row_id = s.data->>'type_id'
                WHERE s.tabel = 'parking_sessions' AND (tanggal(left(s.data->>'entered_at', 10)) ", rentang!(), " OR tanggal(left(s.data->>'exited_at', 10)) ", rentang!(), ")
                ORDER BY s.data->>'entered_at' DESC LIMIT 200),
     iuran AS (SELECT COALESCE(sum(angka(data->>'amount')), 0) AS jumlah FROM d
               WHERE tabel = 'parking_sub_bills' AND tanggal(left(data->>'created_at', 10)) ", rentang!(), ")
     SELECT json_build_object(
       'iuran', (SELECT jumlah FROM iuran),
       'total', (SELECT COALESCE(sum(tarif + denda), 0) FROM per) + (SELECT jumlah FROM iuran),
       'keluar', (SELECT COALESCE(sum(n), 0) FROM per),
       'di_dalam', (SELECT count(*) FROM d WHERE tabel = 'parking_sessions' AND COALESCE(data->>'exited_at', '') = ''),
       'karcis', COALESCE((SELECT json_agg(json_build_object('id', id, 'kantor_id', kantor_id, 'no', no, 'plat', plat, 'jenis', jenis, 'masuk', masuk, 'keluar', keluar,
                           'langganan', langganan, 'hilang', hilang, 'tarif', tarif, 'denda', denda)) FROM karcis), '[]'::json),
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

/// Pesanan meja Warung & Kafe menurut `opened_at`. Omzet = baris tidak batal pada pesanan lunas; pesanan terbuka dihitung terpisah
/// (nilai yang belum dibayar). `terbuka_sekarang` tidak menurut periode.
const SQL_FNB: &str = concat!(
    "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('fnb_orders', 'fnb_order_lines')),
     o AS (SELECT kantor_id, row_id, COALESCE(data->>'table_no', '') AS meja, COALESCE(data->>'status', '') AS status,
                  tanggal(left(data->>'opened_at', 10)) AS tgl
           FROM d WHERE tabel = 'fnb_orders' AND COALESCE(data->>'deleted', '0') NOT IN ('1', 'true')),
     l AS (SELECT o.kantor_id, o.row_id AS pesanan, o.meja, o.status AS status_pesanan, o.tgl, x.data->>'name' AS menu,
                  COALESCE(NULLIF(x.data->>'station', ''), 'dapur') AS stasiun, x.data->>'created_at' AS dibuat, x.data->>'ready_at' AS siap, x.data->>'delivered_at' AS antar,
                  COALESCE(angka(x.data->>'qty'), 0) AS qty, COALESCE(angka(x.data->>'price'), 0) * COALESCE(angka(x.data->>'qty'), 0) AS nilai
           FROM d x JOIN o ON o.kantor_id = x.kantor_id AND o.row_id = x.data->>'order_id'
           WHERE x.tabel = 'fnb_order_lines' AND COALESCE(x.data->>'status', '') <> 'batal' AND COALESCE(x.data->>'deleted', '0') NOT IN ('1', 'true')),
     p AS (SELECT * FROM o WHERE tgl ", rentang!(), "),
     lp AS (SELECT * FROM l WHERE tgl ", rentang!(), " AND status_pesanan = 'lunas'),
     lr AS (SELECT * FROM l WHERE tgl ", rentang!(), "),
     w AS (SELECT dibuat, siap, antar FROM lr WHERE dibuat ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}:[0-9]{2}')
     SELECT json_build_object(
       'pesanan', (SELECT count(*) FROM p), 'lunas', (SELECT count(*) FROM p WHERE status = 'lunas'),
       'batal', (SELECT count(*) FROM p WHERE status = 'batal'), 'terbuka', (SELECT count(*) FROM p WHERE status = 'terbuka'),
       'omzet', (SELECT COALESCE(sum(nilai), 0) FROM lp),
       'bawa_pulang', (SELECT count(*) FROM p WHERE meja LIKE 'Bawa pulang %'), 'antar', (SELECT count(*) FROM p WHERE meja LIKE 'Antar %'),
       'rata_siap_menit', (SELECT round(avg(extract(epoch FROM (replace(siap, 'T', ' ')::timestamp - replace(dibuat, 'T', ' ')::timestamp)) / 60))::bigint
                           FROM w WHERE siap ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}:[0-9]{2}'),
       'rata_antar_menit', (SELECT round(avg(extract(epoch FROM (replace(antar, 'T', ' ')::timestamp - replace(dibuat, 'T', ' ')::timestamp)) / 60))::bigint
                            FROM w WHERE antar ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}:[0-9]{2}'),
       'per_stasiun', COALESCE((SELECT json_agg(json_build_object('stasiun', stasiun, 'qty', q, 'omzet', j) ORDER BY stasiun COLLATE \"C\")
                                FROM (SELECT stasiun, sum(qty) AS q, sum(nilai) AS j FROM lr GROUP BY stasiun) x), '[]'::json),
       'per_jam', COALESCE((SELECT json_agg(json_build_object('jam', jam, 'qty', q) ORDER BY jam)
                            FROM (SELECT substr(dibuat, 12, 2)::int AS jam, sum(qty) AS q FROM lr
                                  WHERE dibuat ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}:[0-9]{2}' GROUP BY 1) x), '[]'::json),
       'terbuka_sekarang', (SELECT count(*) FROM o WHERE status = 'terbuka'),
       'nilai_terbuka_sekarang', (SELECT COALESCE(sum(nilai), 0) FROM l WHERE status_pesanan = 'terbuka'),
       'per_meja', COALESCE((SELECT json_agg(json_build_object('meja', meja, 'pesanan', n, 'omzet', j) ORDER BY j DESC, meja COLLATE \"C\")
                             FROM (SELECT meja, count(DISTINCT pesanan) AS n, sum(nilai) AS j FROM lp GROUP BY meja) x), '[]'::json),
       'per_menu', COALESCE((SELECT json_agg(json_build_object('menu', menu, 'qty', q, 'omzet', j) ORDER BY q DESC, menu COLLATE \"C\")
                             FROM (SELECT menu, sum(qty) AS q, sum(nilai) AS j FROM lp GROUP BY menu) x), '[]'::json))"
);

macro_rules! laporan {
    ($($nama:ident => $sql:ident),* $(,)?) => {
        $(async fn $nama(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
            daftar_tanggal(s, t, q, $sql, "laporan").await
        })*
    };
}
laporan! { parkir => SQL_PARKIR, jurnal_manual => SQL_JURNAL_MANUAL, fnb => SQL_FNB }

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/laporan/parkir", get(parkir))
        .route("/laporan/jurnal-manual", get(jurnal_manual))
        .route("/laporan/fnb", get(fnb))
}
