//! Laporan khusus jenis usaha (laundry, kos, booking) yang angkanya harus sama dengan laporan desktop UsahaKu
//! (`laundry_report`, `laundry_wages`, `kos_report`, `booking_report` di crates/core). Diuji dengan data golden
//! (`tests/golden/paritas.json`) bersama laporan lain di `laporan.rs`.
use axum::{
    extract::{rejection::QueryRejection, Query, State},
    routing::get,
    Json, Router,
};
use serde_json::Value;

use super::{daftar_tanggal, Param, TenantSesi};
use crate::{api::ApiError, AppState};

/// Pesanan menurut `created_at`; terlambat = lewat jatuh tempo (selesai setelahnya, atau belum selesai dan hari ini sudah lewat, WIB).
/// Upah borongan = gram tugas × tarif per kg (pengaturan `laundry_wash_rate` / `laundry_iron_rate`), dibulatkan seperti aplikasi.
const SQL_LAUNDRY: &str = concat!(
    "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('laundry_orders', 'laundry_items', 'laundry_tasks', 'shared_settings')),
     o AS (SELECT kantor_id, row_id, tanggal(left(data->>'created_at', 10)) AS tgl, COALESCE(angka(data->>'total'), 0) AS total,
                  COALESCE(angka(data->>'express_fee'), 0) AS express, COALESCE(angka(data->>'material_cost'), 0) AS bahan,
                  COALESCE(angka(data->>'discount'), 0) AS diskon, COALESCE(data->>'status', '') AS status,
                  tanggal(left(data->>'due_date', 10)) AS jatuh_tempo, COALESCE(data->>'ready_at', '') AS siap
           FROM d WHERE tabel = 'laundry_orders' AND tanggal(left(data->>'created_at', 10)) ", rentang!(), "),
     item AS (SELECT i.data->>'name' AS nama, COALESCE(i.data->>'unit', '') AS satuan, COALESCE(angka(i.data->>'charged_qty'), 0) AS qty,
                     COALESCE(angka(i.data->>'subtotal'), 0) AS total, o.row_id AS pesanan
              FROM d i JOIN o ON o.kantor_id = i.kantor_id AND o.row_id = i.data->>'order_id' WHERE i.tabel = 'laundry_items'),
     layanan AS (SELECT nama, satuan, sum(qty) AS qty, sum(total) AS total, count(DISTINCT pesanan) AS pesanan FROM item GROUP BY nama, satuan),
     tarif AS (SELECT kantor_id, row_id AS kunci, COALESCE(angka(data->>'value'), 0) AS nilai FROM d
               WHERE tabel = 'shared_settings' AND row_id IN ('laundry_wash_rate', 'laundry_iron_rate')),
     tugas AS (SELECT t.data->>'worker' AS pekerja, t.data->>'stage' AS tahap, COALESCE(angka(t.data->>'grams'), 0) AS gram,
                      COALESCE((SELECT nilai FROM tarif WHERE tarif.kantor_id = t.kantor_id
                                  AND kunci = CASE WHEN t.data->>'stage' = 'cuci' THEN 'laundry_wash_rate' ELSE 'laundry_iron_rate' END), 0) AS tarif
               FROM d t JOIN o ON o.kantor_id = t.kantor_id AND o.row_id = t.data->>'order_id'
               WHERE t.tabel = 'laundry_tasks' AND COALESCE(t.data->>'deleted', '0') NOT IN ('1', 'true')),
     upah AS (SELECT pekerja, tahap, count(*) AS tugas, sum(gram) AS gram, div(sum(gram * tarif) + 500, 1000)::bigint AS upah FROM tugas GROUP BY pekerja, tahap)
     SELECT json_build_object(
       'pesanan', (SELECT count(*) FROM o), 'omzet', (SELECT COALESCE(sum(total), 0) FROM o),
       'express', (SELECT count(*) FROM o WHERE express > 0),
       'terlambat', (SELECT count(*) FROM o WHERE jatuh_tempo IS NOT NULL AND (
            (siap <> '' AND tanggal(left(siap, 10)) > jatuh_tempo) OR
            (siap = '' AND status NOT IN ('selesai', 'diambil') AND (now() AT TIME ZONE 'Asia/Jakarta')::date > jatuh_tempo))),
       'kg', (SELECT COALESCE(sum(qty), 0) / 1000.0 FROM layanan WHERE satuan = 'kg'),
       'hpp_bahan', (SELECT COALESCE(sum(bahan), 0) FROM o), 'diskon', (SELECT COALESCE(sum(diskon), 0) FROM o),
       'per_layanan', COALESCE((SELECT json_agg(json_build_object('nama', nama, 'satuan', satuan, 'qty', qty / 1000.0, 'total', total, 'pesanan', pesanan)
                                ORDER BY total DESC, nama COLLATE \"C\") FROM layanan), '[]'::json),
       'per_hari', COALESCE((SELECT json_agg(json_build_object('tanggal', tgl::text, 'pesanan', n, 'omzet', j) ORDER BY tgl)
                             FROM (SELECT tgl, count(*) AS n, sum(total) AS j FROM o GROUP BY tgl) x), '[]'::json),
       'upah', COALESCE((SELECT json_agg(json_build_object('pekerja', pekerja, 'tahap', tahap, 'tugas', tugas, 'kg', gram / 1000.0, 'upah', upah)
                         ORDER BY pekerja COLLATE \"C\", tahap COLLATE \"C\") FROM upah), '[]'::json))"
);

/// Sewa kos: penerimaan = bagian tiap tagihan yang dibayar pada periode (paling banyak sebesar tagihannya, seperti aplikasi)
/// dikurangi pengembalian sisa sewa dan ditambah pembayaran tagihan tambahan. Tagihan memakai jatuh tempo; kamar adalah posisi saat ini.
const SQL_KOS: &str = concat!(
    "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('rooms', 'tenancies', 'rent_bills', 'transactions', 'payments', 'customers')),
     tx AS (SELECT kantor_id, row_id, data->>'module' AS modul, data->>'kind' AS jenis, COALESCE(data->>'category', '') AS kategori,
                   COALESCE(angka(data->>'amount'), 0) AS jumlah, data->>'ref_id' AS ref, COALESCE(data->>'voided_at', '') <> '' AS batal,
                   COALESCE(data->>'paid', '0') IN ('1', 'true') AS lunas, tanggal(left(data->>'created_at', 10)) AS tgl
            FROM d WHERE tabel = 'transactions'),
     bayar AS (SELECT kantor_id, data->>'transaction_id' AS trx, COALESCE(angka(data->>'amount'), 0) AS jumlah,
                      tanggal(left(data->>'created_at', 10)) AS tgl FROM d WHERE tabel = 'payments'),
     sewa AS (SELECT b.kantor_id, b.data->>'room_id' AS kamar, COALESCE(angka(b.data->>'amount'), 0) AS jumlah,
                     tanggal(b.data->>'due_date') AS jatuh_tempo, COALESCE(t.lunas, false) AS lunas,
                     LEAST(COALESCE(angka(b.data->>'amount'), 0),
                           COALESCE((SELECT sum(jumlah) FROM bayar p WHERE p.kantor_id = b.kantor_id AND p.trx = b.data->>'transaction_id'
                                       AND p.tgl ", rentang!(), "), 0)) AS dibayar_periode,
                     LEAST(COALESCE(angka(b.data->>'amount'), 0),
                           COALESCE((SELECT sum(jumlah) FROM bayar p WHERE p.kantor_id = b.kantor_id AND p.trx = b.data->>'transaction_id'), 0)) AS dibayar_semua
              FROM d b LEFT JOIN tx t ON t.kantor_id = b.kantor_id AND t.row_id = b.data->>'transaction_id'
              WHERE b.tabel = 'rent_bills' AND NOT COALESCE(t.batal, false)),
     kembali AS (SELECT tn.data->>'room_id' AS kamar, x.jumlah, x.tgl FROM tx x JOIN d tn ON tn.kantor_id = x.kantor_id AND tn.tabel = 'tenancies' AND tn.row_id = x.ref
                 WHERE x.modul = 'kos' AND x.jenis = 'keluar' AND NOT x.batal AND x.tgl ", rentang!(), "),
     tambahan AS (SELECT tn.data->>'room_id' AS kamar, p.jumlah FROM bayar p JOIN tx x ON x.kantor_id = p.kantor_id AND x.row_id = p.trx
                  JOIN d tn ON tn.kantor_id = x.kantor_id AND tn.tabel = 'tenancies' AND tn.row_id = x.ref
                  WHERE x.kategori = 'Tagihan tambahan kos' AND NOT x.batal AND p.tgl ", rentang!(), "),
     kamar AS (SELECT kantor_id, row_id, data->>'number' AS nomor, data->>'tenant_id' AS penghuni FROM d
               WHERE tabel = 'rooms' AND COALESCE(data->>'deleted', '0') NOT IN ('1', 'true')),
     jatuh AS (SELECT * FROM sewa WHERE jatuh_tempo ", rentang!(), ")
     SELECT json_build_object(
       'kamar', (SELECT count(*) FROM kamar), 'terisi', (SELECT count(*) FROM kamar WHERE penghuni IS NOT NULL),
       'diterima', (SELECT COALESCE(sum(dibayar_periode), 0) FROM sewa) - (SELECT COALESCE(sum(jumlah), 0) FROM kembali)
                   + (SELECT COALESCE(sum(jumlah), 0) FROM tambahan),
       'ditagih', (SELECT COALESCE(sum(jumlah), 0) FROM jatuh),
       'sisa', (SELECT COALESCE(sum(jumlah - dibayar_semua), 0) FROM jatuh),
       'proyeksi_bulanan', (SELECT COALESCE(sum(angka(data->>'price') / NULLIF(angka(data->>'period_months'), 0)), 0) FROM d
                            WHERE tabel = 'tenancies' AND data->>'end_date' IS NULL),
       'per_kamar', COALESCE((SELECT json_agg(json_build_object('kamar', nomor, 'penghuni', penghuni_nama,
              'dibayar', (SELECT COALESCE(sum(dibayar_periode), 0) FROM sewa s WHERE s.kantor_id = r.kantor_id AND s.kamar = r.row_id)
                         - (SELECT COALESCE(sum(jumlah), 0) FROM kembali k WHERE k.kamar = r.row_id)
                         + (SELECT COALESCE(sum(jumlah), 0) FROM tambahan t WHERE t.kamar = r.row_id),
              'belum_dibayar', (SELECT COALESCE(sum(jumlah - dibayar_semua), 0) FROM sewa s
                                WHERE s.kantor_id = r.kantor_id AND s.kamar = r.row_id AND NOT s.lunas))
              ORDER BY length(nomor), nomor COLLATE \"C\")
          FROM (SELECT kamar.*, COALESCE((SELECT c.data->>'name' FROM d c WHERE c.tabel = 'customers' AND c.kantor_id = kamar.kantor_id
                                            AND c.row_id = kamar.penghuni), '') AS penghuni_nama FROM kamar) r), '[]'::json))"
);

/// Jadwal booking menurut `start_at`. Pendapatan hanya yang selesai; "batal" tidak termasuk tidak datang; jam ramai tanpa yang batal.
const SQL_BOOKING: &str = concat!(
    "WITH d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('bookings', 'booking_resources')),
     b AS (SELECT kantor_id, data->>'resource_id' AS sumber, COALESCE(data->>'service', '') AS layanan, COALESCE(data->>'status', '') AS status,
                  COALESCE(angka(data->>'no_show'), 0) AS tidak_datang, COALESCE(angka(data->>'price'), 0) AS harga,
                  COALESCE(angka(data->>'duration_min'), 0) AS menit,
                  CASE WHEN data->>'start_at' ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}' THEN substr(data->>'start_at', 12, 2)::int END AS jam
           FROM d WHERE tabel = 'bookings' AND tanggal(left(data->>'start_at', 10)) ", rentang!(), "),
     selesai AS (SELECT b.*, r.data->>'name' AS nama_sumber, COALESCE(angka(r.data->>'commission_pct'), 0) AS komisi
                 FROM b LEFT JOIN d r ON r.kantor_id = b.kantor_id AND r.tabel = 'booking_resources' AND r.row_id = b.sumber
                 WHERE b.status = 'selesai'),
     per_sumber AS (SELECT COALESCE(nama_sumber, 'Tanpa kapster/tempat') AS nama, count(*) AS selesai, sum(menit) AS menit, sum(harga) AS pendapatan,
                           sum(harga * komisi / 100) AS komisi FROM selesai GROUP BY kantor_id, sumber, nama_sumber)
     SELECT json_build_object(
       'total', (SELECT count(*) FROM b), 'selesai', (SELECT count(*) FROM b WHERE status = 'selesai'),
       'batal', (SELECT count(*) FROM b WHERE status = 'batal' AND tidak_datang = 0), 'tidak_datang', (SELECT COALESCE(sum(tidak_datang), 0) FROM b),
       'pendapatan', (SELECT COALESCE(sum(harga), 0) FROM selesai),
       'per_sumber', COALESCE((SELECT json_agg(json_build_object('nama', nama, 'selesai', selesai, 'menit', menit, 'pendapatan', pendapatan, 'komisi', komisi)
                                ORDER BY pendapatan DESC, nama COLLATE \"C\") FROM per_sumber), '[]'::json),
       'per_layanan', COALESCE((SELECT json_agg(json_build_object('nama', layanan, 'selesai', n, 'menit', m, 'pendapatan', p) ORDER BY n DESC, layanan COLLATE \"C\")
                                FROM (SELECT layanan, count(*) AS n, sum(menit) AS m, sum(harga) AS p FROM selesai GROUP BY layanan) x), '[]'::json),
       'per_jam', (SELECT json_agg(COALESCE((SELECT count(*) FROM b WHERE status <> 'batal' AND jam = h), 0) ORDER BY h) FROM generate_series(0, 23) h))"
);

macro_rules! laporan {
    ($($nama:ident => $sql:ident),* $(,)?) => {
        $(async fn $nama(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
            daftar_tanggal(s, t, q, $sql, "laporan").await
        })*
    };
}
laporan! { laundry => SQL_LAUNDRY, kos => SQL_KOS, booking => SQL_BOOKING }

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/laporan/laundry", get(laundry))
        .route("/laporan/kos", get(kos))
        .route("/laporan/booking", get(booking))
}
