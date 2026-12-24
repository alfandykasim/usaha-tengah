//! Laporan online per tenant (P7), dihitung dari data terakhir yang sudah tersinkron.
//! Kontrak dan definisi angka: docs/api/laporan.md. Tenant selalu dari sesi, tidak dari parameter.
use axum::{
    extract::{rejection::QueryRejection, FromRequestParts, Path, Query, State},
    http::request::Parts,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use time::{format_description::well_known::Iso8601, Date};
use uuid::Uuid;

use crate::{
    api::{ok, ApiError, DATA_TIDAK_VALID, DILARANG, PERMINTAAN_SALAH},
    auth::Sesi,
    AppState,
};

const KANTOR_TIDAK_DITEMUKAN: ApiError = ApiError::new(
    axum::http::StatusCode::NOT_FOUND,
    "KANTOR_TIDAK_DITEMUKAN",
    "Kantor tidak ditemukan.",
);
const MAKS_HARI: i64 = 366;

/// Usaha (tenant) yang boleh dibaca sesi ini. Satu akun bisa menjadi anggota beberapa usaha: tanpa
/// `tenant_id` di query, laporan menggabungkan semua usaha aktifnya; dengan `tenant_id`, hanya usaha itu
/// (bukan anggota → 404, sama dengan usaha yang tidak ada). Konfigurasi serial dan lainnya tetap per usaha.
pub struct TenantSesi(pub(crate) Vec<Uuid>);

impl FromRequestParts<AppState> for TenantSesi {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let sesi = Sesi::from_request_parts(parts, state).await?;
        let semua: Vec<Uuid> = sqlx::query_scalar(
            "SELECT a.tenant_id FROM tenant_anggota a JOIN tenants t ON t.id = a.tenant_id
             WHERE a.user_id = $1 AND t.aktif ORDER BY a.tenant_id",
        )
        .bind(sesi.user_id)
        .fetch_all(&state.db)
        .await?;
        if semua.is_empty() {
            return Err(DILARANG);
        }
        let pilihan = parts
            .uri
            .query()
            .and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("tenant_id=")));
        match pilihan {
            None | Some("") => Ok(Self(semua)),
            Some(id) => {
                let id = Uuid::parse_str(id).map_err(|_| DATA_TIDAK_VALID)?;
                if semua.contains(&id) {
                    Ok(Self(vec![id]))
                } else {
                    Err(crate::api::TIDAK_DITEMUKAN)
                }
            }
        }
    }
}

// Potongan SQL bersama. Tiap query hanya membaca baris kantor milik $1 (tenant dari sesi).
// $2 = kantor (boleh null), $3/$4 = rentang tanggal (teks YYYY-MM-DD yang sudah divalidasi), $5 = kelompok.
macro_rules! tx_cte {
    () => {
        "tx AS (
           SELECT d.kantor_id, d.row_id, tanggal(left(d.data->>'created_at', 10)) AS tgl,
                  CASE WHEN d.data->>'created_at' ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}[ T][0-9]{2}' THEN substr(d.data->>'created_at', 12, 2)::int END AS jam,
                  d.data->>'kind' AS jenis, d.data->>'module' AS modul,
                  COALESCE(d.data->>'category', '') AS kategori, angka(d.data->>'amount') AS jumlah
           FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
           WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2)
             AND d.tabel = 'transactions' AND NOT d.dihapus AND COALESCE(d.data->>'voided_at', '') = ''
             AND angka(d.data->>'amount') IS NOT NULL)"
    };
}

macro_rules! kas_cte {
    () => {
        "kas AS (
           SELECT tanggal(left(p.data->>'created_at', 10)) AS tgl, tx.jenis, COALESCE(p.data->>'method', '') AS metode,
                  COALESCE(angka(p.data->>'amount'), 0) AS jumlah
           FROM data_sinkron p JOIN tx ON tx.kantor_id = p.kantor_id AND tx.row_id = p.data->>'transaction_id'
           WHERE p.tabel = 'payments' AND NOT p.dihapus AND COALESCE(p.data->>'method', '') <> 'saldo')"
    };
}

macro_rules! rentang {
    () => {
        "BETWEEN $3::text::date AND $4::text::date"
    };
}

/// Nama periode menurut `kelompok` ($5): hari, Senin minggu itu, atau bulan.
macro_rules! periode {
    ($kolom:literal) => {
        concat!(
            "CASE $5::text WHEN 'bulan' THEN to_char(",
            $kolom,
            ", 'YYYY-MM')
                           WHEN 'minggu' THEN to_char(date_trunc('week', ",
            $kolom,
            "::timestamp), 'YYYY-MM-DD')
                           ELSE to_char(",
            $kolom,
            ", 'YYYY-MM-DD') END"
        )
    };
}

const SQL_DATA_PER: &str = "SELECT COALESCE(json_agg(json_build_object(
         'kantor_id', k.id, 'nama', k.nama, 'aktif', k.aktif, 'tenant_id', k.tenant_id,
         'tenant', (SELECT t.nama FROM tenants t WHERE t.id = k.tenant_id),
         'terakhir_sinkron', to_char(s.terakhir_sinkron AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
       ) ORDER BY k.nama, k.id), '[]'::json)
     FROM kantor k LEFT JOIN status_sinkron s ON s.kantor_id = k.id
     WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR k.id = $2)";

const SQL_RINGKASAN: &str = concat!(
    "WITH ", tx_cte!(), ", ", kas_cte!(), ",
     omzet AS (SELECT tgl, count(*) AS n, COALESCE(sum(jumlah), 0) AS total FROM tx
               WHERE jenis = 'masuk' AND modul <> 'saldo'
                 AND kategori NOT IN ('Modal','Pinjaman','Saldo awal kas','Saldo utang awal','Prive pemilik','Bayar pinjaman','Pindah kas')
                 AND tgl ", rentang!(), " GROUP BY tgl),
     uang AS (SELECT tgl, COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0) AS masuk,
                     COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0) AS keluar
              FROM kas WHERE tgl ", rentang!(), " GROUP BY tgl),
     hari AS (SELECT COALESCE(o.tgl, u.tgl) AS tgl, COALESCE(o.total, 0) AS omzet, COALESCE(o.n, 0) AS n,
                     COALESCE(u.masuk, 0) AS masuk, COALESCE(u.keluar, 0) AS keluar
              FROM omzet o FULL JOIN uang u ON u.tgl = o.tgl),
     periode AS (SELECT ", periode!("tgl"), " AS periode, sum(omzet) AS omzet, sum(n) AS jumlah_transaksi,
                        sum(masuk) AS kas_masuk, sum(keluar) AS kas_keluar FROM hari GROUP BY 1)
     SELECT json_build_object(
       'total', json_build_object(
          'omzet', COALESCE((SELECT sum(omzet) FROM periode), 0),
          'jumlah_transaksi', COALESCE((SELECT sum(jumlah_transaksi) FROM periode), 0),
          'kas_masuk', COALESCE((SELECT sum(kas_masuk) FROM periode), 0),
          'kas_keluar', COALESCE((SELECT sum(kas_keluar) FROM periode), 0)),
       'periode', COALESCE((SELECT json_agg(p ORDER BY p.periode) FROM periode p), '[]'::json))"
);

const SQL_PENJUALAN_HARI: &str = concat!(
    "WITH ",
    tx_cte!(),
    ",
     hari AS (SELECT tgl, count(*) FILTER (WHERE jenis = 'masuk') AS n,
                     COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0) AS penjualan,
                     COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0) AS retur
              FROM tx WHERE modul = 'kasir' AND tgl ",
    rentang!(),
    " GROUP BY tgl),
     periode AS (SELECT ",
    periode!("tgl"),
    " AS periode, sum(penjualan) AS penjualan, sum(retur) AS retur,
                        sum(n) AS jumlah_transaksi FROM hari GROUP BY 1)
     SELECT COALESCE(json_agg(p ORDER BY p.periode), '[]'::json) FROM periode p"
);

const SQL_PENJUALAN_KANTOR: &str = concat!(
    "WITH ", tx_cte!(), ",
     agg AS (SELECT kantor_id, count(*) FILTER (WHERE jenis = 'masuk') AS n,
                    COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0) AS penjualan,
                    COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0) AS retur
             FROM tx WHERE modul = 'kasir' AND tgl ", rentang!(), " GROUP BY kantor_id)
     SELECT COALESCE(json_agg(json_build_object(
              'kantor_id', k.id, 'nama', k.nama, 'penjualan', COALESCE(a.penjualan, 0),
              'retur', COALESCE(a.retur, 0), 'jumlah_transaksi', COALESCE(a.n, 0)) ORDER BY k.nama, k.id), '[]'::json)
     FROM kantor k LEFT JOIN agg a ON a.kantor_id = k.id
     WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR k.id = $2)"
);

const SQL_KAS: &str = concat!(
    "WITH ", tx_cte!(), ", ", kas_cte!(), ",
     f AS (SELECT * FROM kas WHERE tgl ", rentang!(), ")
     SELECT json_build_object(
       'total', (SELECT json_build_object(
                   'masuk', COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0),
                   'keluar', COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0),
                   'saldo', COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0) - COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0))
                 FROM f),
       'per_metode', COALESCE((SELECT json_agg(m ORDER BY m.masuk DESC, m.metode) FROM (
                        SELECT metode, COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0) AS masuk,
                               COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0) AS keluar
                        FROM f GROUP BY metode) m), '[]'::json),
       'periode', COALESCE((SELECT json_agg(p ORDER BY p.periode) FROM (
                        SELECT ", periode!("tgl"), " AS periode, COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0) AS masuk,
                               COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0) AS keluar
                        FROM f GROUP BY 1) p), '[]'::json))"
);

pub(crate) const SQL_STOK: &str = "WITH produk AS (
       SELECT d.kantor_id, d.row_id AS produk_id, d.data->>'name' AS nama, COALESCE(d.data->>'category', '') AS kategori,
              COALESCE(angka(d.data->>'min_stock'), 0) AS min_stok, angka(d.data->>'stock') AS stok_kolom
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'products' AND NOT d.dihapus
         AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true') AND COALESCE(d.data->>'track_stock', '1') NOT IN ('0', 'false')),
     stok AS (
       SELECT m.kantor_id, m.data->>'product_id' AS produk_id, COALESCE(sum(angka(m.data->>'qty')), 0) AS stok
       FROM data_sinkron m JOIN kantor k ON k.id = m.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR m.kantor_id = $2) AND m.tabel = 'stock_moves' AND NOT m.dihapus
       GROUP BY 1, 2),
     hasil AS (
       SELECT p.kantor_id, p.produk_id, p.nama, p.kategori, COALESCE(p.stok_kolom, s.stok, 0) AS stok, p.min_stok,
              COALESCE(p.stok_kolom, s.stok, 0) <= p.min_stok AS menipis
       FROM produk p LEFT JOIN stok s ON s.kantor_id = p.kantor_id AND s.produk_id = p.produk_id
       ORDER BY 7 DESC, p.nama, p.produk_id)
     SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'produk_id', produk_id, 'nama', nama,
              'kategori', kategori, 'stok', stok, 'min_stok', min_stok, 'menipis', menipis)), '[]'::json) FROM hasil";

const SQL_PRODUK: &str = "WITH stok AS (
       SELECT m.kantor_id, m.data->>'product_id' AS produk_id, COALESCE(sum(angka(m.data->>'qty')), 0) AS stok
       FROM data_sinkron m JOIN kantor k ON k.id = m.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR m.kantor_id = $2) AND m.tabel = 'stock_moves' AND NOT m.dihapus
       GROUP BY 1, 2),
     hasil AS (
       SELECT d.kantor_id, d.row_id AS produk_id, d.data->>'name' AS nama, COALESCE(d.data->>'sku', '') AS sku,
              COALESCE(d.data->>'barcode', '') AS barcode, COALESCE(d.data->>'category', '') AS kategori,
              COALESCE(d.data->>'unit', 'pcs') AS satuan, COALESCE(angka(d.data->>'price'), 0) AS harga,
              COALESCE(angka(d.data->>'cost'), 0) AS modal, COALESCE(angka(d.data->>'min_stock'), 0) AS min_stok,
              COALESCE(d.data->>'track_stock', '1') NOT IN ('0', 'false') AS melacak,
              COALESCE(angka(d.data->>'stock'), s.stok, 0) AS stok
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       LEFT JOIN stok s ON s.kantor_id = d.kantor_id AND s.produk_id = d.row_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'products' AND NOT d.dihapus
         AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true')
       ORDER BY 3, 2)
     SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'produk_id', produk_id, 'nama', nama, 'sku', sku,
              'barcode', barcode, 'kategori', kategori, 'satuan', satuan, 'harga', harga, 'modal', modal, 'melacak_stok', melacak,
              'stok', CASE WHEN melacak THEN stok END, 'min_stok', min_stok,
              'menipis', melacak AND stok <= min_stok)), '[]'::json) FROM hasil";

const SQL_PELANGGAN: &str = "WITH hasil AS (
       SELECT d.kantor_id, d.row_id AS pelanggan_id, d.data->>'name' AS nama, COALESCE(d.data->>'phone', '') AS telepon,
              COALESCE(d.data->>'address', '') AS alamat, COALESCE(d.data->>'email', '') AS email,
              COALESCE(d.data->>'member_no', '') AS no_member, COALESCE(d.data->>'grp', '') AS grup,
              COALESCE(angka(d.data->>'credit_limit'), 0) AS batas_kredit, COALESCE(d.data->>'birthday', '') AS ulang_tahun,
              COALESCE(d.data->>'note', '') AS catatan
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'customers' AND NOT d.dihapus
         AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true')
       ORDER BY 3, 2)
     SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'pelanggan_id', pelanggan_id, 'nama', nama, 'telepon', telepon,
              'alamat', alamat, 'email', email, 'no_member', no_member, 'grup', grup, 'batas_kredit', batas_kredit,
              'ulang_tahun', ulang_tahun, 'catatan', catatan)), '[]'::json) FROM hasil";

/// Jadwal kerja per karyawan (bitmask hari: Senin = bit 0 … Minggu = bit 6, sama dengan desktop) dan hari libur usaha.
const SQL_JADWAL_KERJA: &str = "WITH d AS (
       SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
         AND d.tabel IN ('work_schedules', 'holidays', 'users') AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true')),
     j AS (SELECT s.kantor_id, s.data->>'user_id' AS user_id, COALESCE(u.data->>'name', s.data->>'user_id') AS nama,
                  COALESCE(angka(s.data->>'weekdays'), 0)::int AS bit, COALESCE(s.data->>'start', '') AS masuk,
                  COALESCE(s.data->>'end', '') AS pulang, COALESCE(angka(s.data->>'grace_min'), 0) AS toleransi
           FROM d s LEFT JOIN d u ON u.tabel = 'users' AND u.kantor_id = s.kantor_id AND u.row_id = s.data->>'user_id'
           WHERE s.tabel = 'work_schedules')
     SELECT json_build_object(
       'jadwal', COALESCE((SELECT json_agg(json_build_object('kantor_id', kantor_id, 'user_id', user_id, 'nama', nama,
                  'hari', (SELECT COALESCE(json_agg(h.nm ORDER BY h.i), '[]'::json)
                           FROM unnest(ARRAY['Senin','Selasa','Rabu','Kamis','Jumat','Sabtu','Minggu']) WITH ORDINALITY h(nm, i)
                           WHERE bit & (1 << (h.i::int - 1)) <> 0),
                  'masuk', masuk, 'pulang', pulang, 'toleransi_menit', toleransi) ORDER BY nama COLLATE \"C\", user_id) FROM j), '[]'::json),
       'libur', COALESCE((SELECT json_agg(json_build_object('kantor_id', kantor_id, 'libur_id', row_id, 'tanggal', COALESCE(data->>'day', ''),
                  'nama', COALESCE(data->>'name', '')) ORDER BY data->>'day', row_id) FROM d WHERE tabel = 'holidays'), '[]'::json))";

/// Absensi dan gaji per karyawan untuk satu bulan ($3 `YYYY-MM`, bawaan bulan ini WIB). Kehadiran sama dengan `month_summary`
/// di desktop: hari wajib = hari terjadwal bukan libur sampai kemarin; hadir = hari dengan absen pulang; terlambat = absen masuk
/// pertama lewat jam masuk + toleransi; tidak hadir = hari wajib tanpa absen sama sekali. Karyawan tanpa jadwal tidak punya hari wajib.
const SQL_ABSENSI_GAJI: &str = "WITH p AS (
       SELECT b AS bulan, (b || '-01')::date AS awal, ((b || '-01')::date + interval '1 month - 1 day')::date AS akhir,
              LEAST(((b || '-01')::date + interval '1 month - 1 day')::date, (now() AT TIME ZONE 'Asia/Jakarta')::date - 1) AS sampai
       FROM (SELECT COALESCE($3, to_char(now() AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM')) AS b) x),
     d AS (SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
           WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
             AND d.tabel IN ('users', 'attendance', 'payslips', 'work_schedules', 'holidays')
             AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true')),
     jadwal AS (SELECT kantor_id, data->>'user_id' AS uid, COALESCE(angka(data->>'weekdays'), 0)::int AS bit,
                       CASE WHEN data->>'start' ~ '^[0-9]{2}:[0-9]{2}$' THEN substr(data->>'start', 1, 2)::int * 60 + substr(data->>'start', 4, 2)::int END AS masuk,
                       COALESCE(angka(data->>'grace_min'), 0) AS toleransi
                FROM d WHERE tabel = 'work_schedules'),
     libur AS (SELECT DISTINCT kantor_id, tanggal(data->>'day') AS tgl FROM d WHERE tabel = 'holidays'),
     absen AS (SELECT a.kantor_id, a.data->>'user_id' AS uid, tanggal(a.data->>'day') AS tgl, COALESCE(a.data->>'clock_in', '') AS masuk,
                      COALESCE(a.data->>'clock_out', '') AS pulang
               FROM d a, p WHERE a.tabel = 'attendance' AND tanggal(a.data->>'day') BETWEEN p.awal AND p.akhir),
     wajib AS (SELECT j.kantor_id, j.uid, h.tgl::date AS tgl, j.masuk, j.toleransi
               FROM jadwal j, p, generate_series(p.awal, p.sampai, interval '1 day') h(tgl)
               WHERE j.bit & (1 << (extract(isodow FROM h.tgl)::int - 1)) <> 0
                 AND NOT EXISTS (SELECT 1 FROM libur l WHERE l.kantor_id = j.kantor_id AND l.tgl = h.tgl::date)),
     pertama AS (SELECT kantor_id, uid, tgl, min(masuk) AS masuk FROM absen GROUP BY 1, 2, 3),
     rekap AS (SELECT w.kantor_id, w.uid, count(*) AS wajib,
                      count(*) FILTER (WHERE pm.uid IS NULL) AS tidak_hadir,
                      count(*) FILTER (WHERE CASE WHEN pm.masuk ~ '^.{11}[0-9]{2}:[0-9]{2}'
                             THEN substr(pm.masuk, 12, 2)::int * 60 + substr(pm.masuk, 15, 2)::int - w.masuk > w.toleransi END) AS terlambat
               FROM wajib w LEFT JOIN pertama pm ON pm.kantor_id = w.kantor_id AND pm.uid = w.uid AND pm.tgl = w.tgl GROUP BY 1, 2),
     hadir AS (SELECT kantor_id, uid, count(DISTINCT tgl) FILTER (WHERE pulang <> '') AS hadir FROM absen GROUP BY 1, 2),
     slip AS (SELECT DISTINCT ON (s.kantor_id, s.data->>'user_id') s.kantor_id, s.data->>'user_id' AS uid, s.data->>'user_name' AS nm,
                     COALESCE(angka(s.data->>'base'), 0) AS pokok, COALESCE(angka(s.data->>'commission'), 0) AS komisi,
                     COALESCE(angka(s.data->>'bonus'), 0) AS bonus, COALESCE(angka(s.data->>'deduction'), 0) AS potongan,
                     COALESCE(angka(s.data->>'total'), 0) AS total, COALESCE(s.data->>'paid', '0') IN ('1', 'true') AS dibayar
              FROM d s, p WHERE s.tabel = 'payslips' AND s.data->>'period' = p.bulan ORDER BY s.kantor_id, s.data->>'user_id', s.row_id),
     orang AS (SELECT kantor_id, uid FROM jadwal UNION SELECT kantor_id, uid FROM absen UNION SELECT kantor_id, uid FROM slip),
     hasil AS (SELECT o.kantor_id, o.uid, COALESCE(u.data->>'name', sl.nm, o.uid) AS nama,
                      (SELECT count(*) > 0 FROM jadwal j WHERE j.kantor_id = o.kantor_id AND j.uid = o.uid) AS berjadwal,
                      COALESCE(r.wajib, 0) AS wajib, COALESCE(h.hadir, 0) AS hadir, COALESCE(r.terlambat, 0) AS terlambat,
                      COALESCE(r.tidak_hadir, 0) AS tidak_hadir, sl.uid IS NOT NULL AS ada_slip,
                      COALESCE(sl.pokok, 0) AS pokok, COALESCE(sl.komisi, 0) AS komisi, COALESCE(sl.bonus, 0) AS bonus,
                      COALESCE(sl.potongan, 0) AS potongan, COALESCE(sl.total, 0) AS total, COALESCE(sl.dibayar, false) AS dibayar
               FROM orang o LEFT JOIN d u ON u.tabel = 'users' AND u.kantor_id = o.kantor_id AND u.row_id = o.uid
               LEFT JOIN rekap r ON r.kantor_id = o.kantor_id AND r.uid = o.uid
               LEFT JOIN hadir h ON h.kantor_id = o.kantor_id AND h.uid = o.uid
               LEFT JOIN slip sl ON sl.kantor_id = o.kantor_id AND sl.uid = o.uid)
     SELECT json_build_object('bulan', (SELECT bulan FROM p),
       'karyawan', COALESCE((SELECT json_agg(json_build_object('kantor_id', kantor_id, 'user_id', uid, 'nama', nama, 'berjadwal', berjadwal,
                  'wajib', wajib, 'hadir', hadir, 'terlambat', terlambat, 'tidak_hadir', tidak_hadir, 'ada_slip', ada_slip,
                  'gaji_pokok', pokok, 'komisi', komisi, 'bonus', bonus, 'potongan', potongan, 'total_gaji', total, 'dibayar', dibayar)
                  ORDER BY nama COLLATE \"C\", uid) FROM hasil), '[]'::json),
       'total_gaji', (SELECT COALESCE(sum(total), 0) FROM hasil),
       'sudah_dibayar', (SELECT COALESCE(sum(total) FILTER (WHERE dibayar), 0) FROM hasil))";

// Kategori kas pemilik/pembiayaan: bukan pendapatan dan bukan biaya usaha (sama dengan OWNER_SQL di aplikasi).
macro_rules! non_usaha {
    () => {
        "('Modal','Pinjaman','Saldo awal kas','Saldo utang awal','Prive pemilik','Bayar pinjaman','Pindah kas')"
    };
}

const SQL_TRANSAKSI: &str = concat!(
    "SELECT COALESCE(json_agg(q), '[]'::json) FROM (
       SELECT d.row_id AS id, d.kantor_id, k.nama AS kantor, d.data->>'created_at' AS waktu, d.data->>'kind' AS jenis,
              d.data->>'module' AS modul, COALESCE(d.data->>'category', '') AS kategori,
              COALESCE(d.data->>'description', '') AS keterangan, angka(d.data->>'amount') AS jumlah,
              COALESCE(d.data->>'method', '') AS metode, COALESCE(d.data->>'paid', '1') IN ('1', 'true') AS lunas
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
         AND COALESCE(d.data->>'voided_at', '') = '' AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "
       ORDER BY d.data->>'created_at' DESC, d.row_id LIMIT 200) q"
);

const SQL_PEMBELIAN: &str = concat!(
    "WITH baris AS (SELECT i.kantor_id, i.data->>'purchase_id' AS pid, count(*) AS n
                    FROM data_sinkron i JOIN kantor k ON k.id = i.kantor_id
                    WHERE k.tenant_id = ANY($1::uuid[]) AND i.tabel = 'purchase_items' AND NOT i.dihapus GROUP BY 1, 2)
     SELECT COALESCE(json_agg(q), '[]'::json) FROM (
       SELECT d.row_id AS id, d.kantor_id, k.nama AS kantor, d.data->>'created_at' AS waktu,
              COALESCE(s.data->>'name', 'Tanpa supplier') AS supplier, angka(d.data->>'total') AS total,
              COALESCE(b.n, 0) AS jumlah_barang, COALESCE(d.data->>'note', '') AS catatan
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       LEFT JOIN data_sinkron s ON s.kantor_id = d.kantor_id AND s.tabel = 'suppliers' AND s.row_id = d.data->>'supplier_id'
       LEFT JOIN baris b ON b.kantor_id = d.kantor_id AND b.pid = d.row_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'purchases' AND NOT d.dihapus
         AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "
       ORDER BY d.data->>'created_at' DESC, d.row_id LIMIT 200) q"
);

#[derive(Deserialize)]
struct Param {
    dari: String,
    sampai: String,
    kantor_id: Option<Uuid>,
    kelompok: Option<String>,
    per: Option<String>,
    akun: Option<String>,
}

#[derive(Deserialize)]
struct ParamKantor {
    kantor_id: Option<Uuid>,
}

struct Konteks {
    tenant: Vec<Uuid>,
    kantor: Option<Uuid>,
    dari: String,
    sampai: String,
    kelompok: String,
    per: String,
}

fn tanggal(teks: &str) -> Result<Date, ApiError> {
    Date::parse(teks, &Iso8601::DATE).map_err(|_| DATA_TIDAK_VALID)
}

async fn konteks(
    db: &PgPool,
    tenant: &[Uuid],
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Konteks, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    let (dari, sampai) = (tanggal(&p.dari)?, tanggal(&p.sampai)?);
    if dari > sampai || (sampai - dari).whole_days() > MAKS_HARI {
        return Err(DATA_TIDAK_VALID);
    }
    let kelompok = p.kelompok.unwrap_or_else(|| "hari".into());
    let per = p.per.unwrap_or_else(|| "hari".into());
    if !["hari", "minggu", "bulan"].contains(&kelompok.as_str())
        || !["hari", "barang", "kantor"].contains(&per.as_str())
    {
        return Err(DATA_TIDAK_VALID);
    }
    pastikan_kantor(db, tenant, p.kantor_id).await?;
    Ok(Konteks {
        tenant: tenant.to_vec(),
        kantor: p.kantor_id,
        dari: dari.to_string(),
        sampai: sampai.to_string(),
        kelompok,
        per,
    })
}

/// Kantor milik tenant lain dan kantor yang tidak ada sama-sama 404, agar keberadaannya tidak bocor.
pub(crate) async fn pastikan_kantor(
    db: &PgPool,
    tenant: &[Uuid],
    kantor: Option<Uuid>,
) -> Result<(), ApiError> {
    let Some(kantor) = kantor else { return Ok(()) };
    let ada: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM kantor WHERE id = $1 AND tenant_id = ANY($2::uuid[])")
            .bind(kantor)
            .bind(tenant)
            .fetch_optional(db)
            .await?;
    ada.map(|_| ()).ok_or(KANTOR_TIDAK_DITEMUKAN)
}

async fn data_per(db: &PgPool, tenant: &[Uuid], kantor: Option<Uuid>) -> Result<Value, ApiError> {
    Ok(sqlx::query_scalar(SQL_DATA_PER)
        .bind(tenant)
        .bind(kantor)
        .fetch_one(db)
        .await?)
}

/// Query laporan berparameter: $1 tenant, $2 kantor, $3 dari, $4 sampai, $5 kelompok.
async fn jalankan(db: &PgPool, sql: &'static str, k: &Konteks) -> Result<Value, ApiError> {
    Ok(sqlx::query_scalar(sql)
        .bind(&k.tenant)
        .bind(k.kantor)
        .bind(&k.dari)
        .bind(&k.sampai)
        .bind(&k.kelompok)
        .fetch_one(db)
        .await?)
}

async fn daftar_kantor(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
) -> Result<Json<Value>, ApiError> {
    Ok(ok(data_per(&s.db, &tenant, None).await?))
}

/// Usaha yang boleh dibaca sesi ini, termasuk yang belum punya kantor (tidak muncul di `/kantor`).
async fn daftar_usaha(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
) -> Result<Json<Value>, ApiError> {
    let usaha: Value = sqlx::query_scalar(
        "SELECT COALESCE(json_agg(json_build_object('id', t.id, 'nama', t.nama,
                'kantor', (SELECT count(*) FROM kantor k WHERE k.tenant_id = t.id)) ORDER BY t.nama, t.id), '[]'::json)
         FROM tenants t WHERE t.id = ANY($1::uuid[]) AND t.aktif",
    )
    .bind(&tenant)
    .fetch_one(&s.db)
    .await?;
    Ok(ok(usaha))
}

async fn ringkasan(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, &tenant, q).await?;
    let hasil = jalankan(&s.db, SQL_RINGKASAN, &k).await?;
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai, "kelompok": k.kelompok,
        "data_per": data_per(&s.db, &tenant, k.kantor).await?, "total": hasil["total"], "periode": hasil["periode"],
    })))
}

async fn penjualan(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, &tenant, q).await?;
    let sql = match k.per.as_str() {
        "barang" => paritas::SQL_PENJUALAN_BARANG,
        "kantor" => SQL_PENJUALAN_KANTOR,
        _ => SQL_PENJUALAN_HARI,
    };
    // Query yang tidak memakai $5 tidak boleh diberi parameter itu (Postgres menolak parameter tak terpakai).
    let baris: Value = if k.per == "hari" {
        jalankan(&s.db, sql, &k).await?
    } else {
        sqlx::query_scalar(sql)
            .bind(&k.tenant)
            .bind(k.kantor)
            .bind(&k.dari)
            .bind(&k.sampai)
            .fetch_one(&s.db)
            .await?
    };
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai, "per": k.per, "kelompok": k.kelompok,
        "data_per": data_per(&s.db, &tenant, k.kantor).await?, "baris": baris,
    })))
}

async fn kas(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, &tenant, q).await?;
    let hasil = jalankan(&s.db, SQL_KAS, &k).await?;
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai, "kelompok": k.kelompok,
        "data_per": data_per(&s.db, &tenant, k.kantor).await?,
        "total": hasil["total"], "per_metode": hasil["per_metode"], "periode": hasil["periode"],
    })))
}

async fn stok(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<ParamKantor>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, &tenant, p.kantor_id).await?;
    let produk: Value = sqlx::query_scalar(SQL_STOK)
        .bind(&tenant)
        .bind(p.kantor_id)
        .fetch_one(&s.db)
        .await?;
    Ok(ok(
        json!({ "kantor_id": p.kantor_id, "data_per": data_per(&s.db, &tenant, p.kantor_id).await?, "produk": produk }),
    ))
}

/// Daftar master hanya-baca (tanpa tanggal): $1 tenant, $2 kantor.
async fn master(
    s: &AppState,
    tenant: &[Uuid],
    q: Result<Query<ParamKantor>, QueryRejection>,
    sql: &'static str,
    kunci: &str,
) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, tenant, p.kantor_id).await?;
    let baris: Value = sqlx::query_scalar(sql)
        .bind(tenant)
        .bind(p.kantor_id)
        .fetch_one(&s.db)
        .await?;
    Ok(ok(
        json!({ "kantor_id": p.kantor_id, "data_per": data_per(&s.db, tenant, p.kantor_id).await?, kunci: baris }),
    ))
}

async fn produk(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<ParamKantor>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    master(&s, &tenant, q, SQL_PRODUK, "produk").await
}

async fn pelanggan(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<ParamKantor>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    master(&s, &tenant, q, SQL_PELANGGAN, "pelanggan").await
}

async fn jadwal_kerja(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<ParamKantor>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    master(&s, &tenant, q, SQL_JADWAL_KERJA, "jadwal_kerja").await
}

#[derive(Deserialize)]
struct ParamBulan {
    kantor_id: Option<Uuid>,
    bulan: Option<String>,
}

async fn absensi_gaji(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<ParamBulan>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    let b = p.bulan.as_deref();
    let valid = b.is_none_or(|b| {
        b.len() == 7 && b.as_bytes()[4] == b'-' && b[..4].bytes().all(|c| c.is_ascii_digit()) && matches!(b[5..].parse::<u32>(), Ok(1..=12))
    });
    if !valid {
        return Err(PERMINTAAN_SALAH);
    }
    pastikan_kantor(&s.db, &tenant, p.kantor_id).await?;
    let data: Value = sqlx::query_scalar(SQL_ABSENSI_GAJI)
        .bind(&tenant)
        .bind(p.kantor_id)
        .bind(b)
        .fetch_one(&s.db)
        .await?;
    Ok(ok(
        json!({ "kantor_id": p.kantor_id, "data_per": data_per(&s.db, &tenant, p.kantor_id).await?, "absensi_gaji": data }),
    ))
}

/// Query bertanggal tanpa $5 (kelompok): $1 tenant, $2 kantor, $3 dari, $4 sampai.
async fn jalankan4(db: &PgPool, sql: &'static str, k: &Konteks) -> Result<Value, ApiError> {
    Ok(sqlx::query_scalar(sql)
        .bind(&k.tenant)
        .bind(k.kantor)
        .bind(&k.dari)
        .bind(&k.sampai)
        .fetch_one(db)
        .await?)
}

async fn jenis_usaha(
    State(s): State<AppState>,
    TenantSesi(t): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    daftar_tanggal(s, t, q, SQL_JENIS_USAHA, "ringkasan").await
}

/// Pratinjau Superadmin: ringkasan bulan berjalan satu tenant (Asia/Jakarta), tanpa impersonate.
async fn pratinjau(
    State(s): State<AppState>,
    _: crate::admin::Superadmin,
    axum::extract::Path(tenant): axum::extract::Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let ada: Option<i32> = sqlx::query_scalar("SELECT 1 FROM tenants WHERE id = $1")
        .bind(tenant)
        .fetch_optional(&s.db)
        .await?;
    ada.ok_or(crate::api::TIDAK_DITEMUKAN)?;
    let (dari, sampai): (String, String) = sqlx::query_as(
        "SELECT to_char(date_trunc('month', now() AT TIME ZONE 'Asia/Jakarta'), 'YYYY-MM-DD'),
                to_char(now() AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD')",
    )
    .fetch_one(&s.db)
    .await?;
    let tenant = vec![tenant];
    let k = Konteks {
        tenant: tenant.clone(),
        kantor: None,
        dari,
        sampai,
        kelompok: "bulan".into(),
        per: "hari".into(),
    };
    let hasil = jalankan(&s.db, SQL_RINGKASAN, &k).await?;
    Ok(ok(
        json!({ "dari": k.dari, "sampai": k.sampai, "total": hasil["total"], "data_per": data_per(&s.db, &tenant, None).await? }),
    ))
}

async fn daftar_tanggal(
    s: AppState,
    tenant: Vec<Uuid>,
    q: Result<Query<Param>, QueryRejection>,
    sql: &'static str,
    kunci: &str,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, &tenant, q).await?;
    let baris = jalankan4(&s.db, sql, &k).await?;
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai,
        "data_per": data_per(&s.db, &tenant, k.kantor).await?, kunci: baris,
    })))
}

async fn transaksi(
    State(s): State<AppState>,
    TenantSesi(t): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    daftar_tanggal(s, t, q, SQL_TRANSAKSI, "baris").await
}

const SQL_STRUK: &str = "
  SELECT json_build_object(
    'id', t.row_id, 'waktu', t.data->>'created_at', 'jenis', t.data->>'kind', 'modul', t.data->>'module',
    'keterangan', COALESCE(t.data->>'description', ''), 'jumlah', angka(t.data->>'amount'),
    'batal', COALESCE(t.data->>'voided_at', '') <> '',
    'kasir', (SELECT u.data->>'name' FROM data_sinkron u WHERE u.kantor_id = t.kantor_id AND u.tabel = 'users' AND u.row_id = t.data->>'user_id'),
    'item', COALESCE((SELECT json_agg(json_build_object('nama', COALESCE(i.data->>'name', ''), 'qty', COALESCE(angka(i.data->>'qty'), 0),
              'harga', COALESCE(angka(i.data->>'price'), 0), 'diskon', COALESCE(angka(i.data->>'discount'), 0),
              'subtotal', COALESCE(angka(i.data->>'qty'), 0) * COALESCE(angka(i.data->>'price'), 0) - COALESCE(angka(i.data->>'discount'), 0))
              ORDER BY i.row_id)
            FROM data_sinkron i WHERE i.kantor_id = t.kantor_id AND i.tabel = 'sale_items' AND NOT i.dihapus
              AND i.data->>'transaction_id' = t.row_id), '[]'::json),
    'pembayaran', COALESCE((SELECT json_agg(json_build_object('metode', COALESCE(p.data->>'method', ''), 'jumlah', COALESCE(angka(p.data->>'amount'), 0))
              ORDER BY p.row_id)
            FROM data_sinkron p WHERE p.kantor_id = t.kantor_id AND p.tabel = 'payments' AND NOT p.dihapus
              AND p.data->>'transaction_id' = t.row_id), '[]'::json))
  FROM data_sinkron t
  WHERE t.kantor_id = $1 AND t.tabel = 'transactions' AND t.row_id = $2 AND NOT t.dihapus";

#[derive(Deserialize)]
struct ParamStruk {
    kantor_id: Uuid,
}

/// Rincian satu transaksi: kasir, barang (`sale_items`), dan pembayaran. Kantor wajib milik usaha sesi.
async fn struk(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    Path(id): Path<String>,
    q: Result<Query<ParamStruk>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, &tenant, Some(p.kantor_id)).await?;
    let data: Option<Value> = sqlx::query_scalar(SQL_STRUK).bind(p.kantor_id).bind(&id).fetch_optional(&s.db).await?;
    data.map(|d| ok(json!({ "struk": d }))).ok_or(ApiError::new(
        axum::http::StatusCode::NOT_FOUND,
        "TRANSAKSI_TIDAK_DITEMUKAN",
        "Transaksi tidak ditemukan.",
    ))
}

const SQL_RINCIAN_PEMBELIAN: &str = "
  SELECT json_build_object(
    'id', t.row_id, 'waktu', t.data->>'created_at', 'catatan', COALESCE(t.data->>'note', ''),
    'pemasok', COALESCE((SELECT s.data->>'name' FROM data_sinkron s WHERE s.kantor_id = t.kantor_id AND s.tabel = 'suppliers' AND s.row_id = t.data->>'supplier_id'), ''),
    'total', angka(t.data->>'total'),
    'item', COALESCE((SELECT json_agg(json_build_object(
              'nama', COALESCE((SELECT pr.data->>'name' FROM data_sinkron pr WHERE pr.kantor_id = t.kantor_id AND pr.tabel = 'products' AND pr.row_id = i.data->>'product_id'), i.data->>'name', ''),
              'qty', COALESCE(angka(i.data->>'qty'), 0), 'harga', COALESCE(angka(i.data->>'cost'), 0),
              'subtotal', COALESCE(angka(i.data->>'qty'), 0) * COALESCE(angka(i.data->>'cost'), 0)) ORDER BY i.row_id)
            FROM data_sinkron i WHERE i.kantor_id = t.kantor_id AND i.tabel = 'purchase_items' AND NOT i.dihapus
              AND i.data->>'purchase_id' = t.row_id), '[]'::json))
  FROM data_sinkron t
  WHERE t.kantor_id = $1 AND t.tabel = 'purchases' AND t.row_id = $2 AND NOT t.dihapus";

const SQL_RINCIAN_PESANAN: &str = "
  SELECT json_build_object(
    'id', t.row_id, 'waktu', t.data->>'created_at', 'nomor', COALESCE(t.data->>'number', ''), 'status', COALESCE(t.data->>'status', ''),
    'perkiraan_tiba', COALESCE(t.data->>'expected_date', ''), 'catatan', COALESCE(t.data->>'note', ''),
    'pemasok', COALESCE((SELECT s.data->>'name' FROM data_sinkron s WHERE s.kantor_id = t.kantor_id AND s.tabel = 'suppliers' AND s.row_id = t.data->>'supplier_id'), ''),
    'item', COALESCE((SELECT json_agg(json_build_object(
              'nama', COALESCE((SELECT pr.data->>'name' FROM data_sinkron pr WHERE pr.kantor_id = t.kantor_id AND pr.tabel = 'products' AND pr.row_id = i.data->>'product_id'), i.data->>'name', ''),
              'qty', COALESCE(angka(i.data->>'qty'), 0), 'diterima', COALESCE(angka(i.data->>'received'), 0),
              'sisa', GREATEST(COALESCE(angka(i.data->>'qty'), 0) - COALESCE(angka(i.data->>'received'), 0), 0),
              'harga', COALESCE(angka(i.data->>'cost'), 0),
              'subtotal', COALESCE(angka(i.data->>'qty'), 0) * COALESCE(angka(i.data->>'cost'), 0)) ORDER BY i.row_id)
            FROM data_sinkron i WHERE i.kantor_id = t.kantor_id AND i.tabel = 'purchase_order_items' AND NOT i.dihapus
              AND COALESCE(i.data->>'deleted', '0') NOT IN ('1', 'true') AND i.data->>'order_id' = t.row_id), '[]'::json))
  FROM data_sinkron t
  WHERE t.kantor_id = $1 AND t.tabel = 'purchase_orders' AND t.row_id = $2 AND NOT t.dihapus
    AND COALESCE(t.data->>'deleted', '0') NOT IN ('1', 'true')";

/// Satu dokumen beserta barangnya (struk, pembelian, pesanan). Kantor wajib milik usaha sesi.
async fn rincian(s: &AppState, tenant: &[Uuid], id: &str, q: Result<Query<ParamStruk>, QueryRejection>, sql: &'static str, kunci: &str) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, tenant, Some(p.kantor_id)).await?;
    let data: Option<Value> = sqlx::query_scalar(sql).bind(p.kantor_id).bind(id).fetch_optional(&s.db).await?;
    data.map(|d| ok(json!({ kunci: d }))).ok_or(ApiError::new(
        axum::http::StatusCode::NOT_FOUND,
        "DATA_TIDAK_DITEMUKAN",
        "Data tidak ditemukan.",
    ))
}

async fn rincian_pembelian(State(s): State<AppState>, TenantSesi(t): TenantSesi, Path(id): Path<String>, q: Result<Query<ParamStruk>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    rincian(&s, &t, &id, q, SQL_RINCIAN_PEMBELIAN, "pembelian").await
}

async fn rincian_pesanan(State(s): State<AppState>, TenantSesi(t): TenantSesi, Path(id): Path<String>, q: Result<Query<ParamStruk>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    rincian(&s, &t, &id, q, SQL_RINCIAN_PESANAN, "pesanan").await
}

async fn pembelian(
    State(s): State<AppState>,
    TenantSesi(t): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    daftar_tanggal(s, t, q, SQL_PEMBELIAN, "baris").await
}

const SQL_JENIS_USAHA: &str = concat!(
    "WITH d AS (SELECT d.tabel, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus
                  AND d.tabel IN ('laundry_orders', 'rooms', 'rent_bills', 'bookings')),
     laundry AS (SELECT COALESCE(data->>'status', '') AS status, COALESCE(angka(data->>'total'), 0) AS jumlah FROM d
                 WHERE tabel = 'laundry_orders' AND tanggal(left(data->>'created_at', 10)) ", rentang!(), "),
     booking AS (SELECT COALESCE(data->>'status', '') AS status, COALESCE(angka(data->>'price'), 0) AS jumlah FROM d
                 WHERE tabel = 'bookings' AND tanggal(left(data->>'start_at', 10)) ", rentang!(), "),
     kamar AS (SELECT data FROM d WHERE tabel = 'rooms' AND COALESCE(data->>'deleted', '0') NOT IN ('1', 'true')),
     sewa AS (SELECT COALESCE(angka(data->>'amount'), 0) AS jumlah FROM d
              WHERE tabel = 'rent_bills' AND tanggal(left(data->>'created_at', 10)) ", rentang!(), ")
     SELECT json_build_object(
       'laundry', json_build_object(
          'pesanan', (SELECT count(*) FROM laundry), 'total', (SELECT COALESCE(sum(jumlah), 0) FROM laundry),
          'per_status', COALESCE((SELECT json_agg(json_build_object('status', status, 'jumlah', n) ORDER BY status)
                                  FROM (SELECT status, count(*) AS n FROM laundry GROUP BY 1) x), '[]'::json)),
       'kos', json_build_object(
          'kamar', (SELECT count(*) FROM kamar),
          'terisi', (SELECT count(*) FROM kamar WHERE COALESCE(data->>'tenant_id', '') <> ''),
          'tagihan', (SELECT count(*) FROM sewa), 'total_tagihan', (SELECT COALESCE(sum(jumlah), 0) FROM sewa)),
       'booking', json_build_object(
          'jumlah', (SELECT count(*) FROM booking), 'pendapatan', (SELECT COALESCE(sum(jumlah), 0) FROM booking WHERE status = 'selesai'),
          'per_status', COALESCE((SELECT json_agg(json_build_object('status', status, 'jumlah', n) ORDER BY status)
                                  FROM (SELECT status, count(*) AS n FROM booking GROUP BY 1) x), '[]'::json)))"
);

mod analisis;
mod dasbor;
mod data;
mod jenis;
mod buku;
mod layanan;
mod parkir;
mod lainnya;
mod paritas;
mod perhatian;
pub(crate) use perhatian::daftar_perhatian;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/kantor", get(daftar_kantor))
        .route("/usaha", get(daftar_usaha))
        .route("/laporan/ringkasan", get(ringkasan))
        .route("/laporan/penjualan", get(penjualan))
        .route("/laporan/kas", get(kas))
        .route("/laporan/stok", get(stok))
        .route("/laporan/produk", get(produk))
        .route("/laporan/pelanggan", get(pelanggan))
        .route("/laporan/jadwal-kerja", get(jadwal_kerja))
        .route("/laporan/absensi-gaji", get(absensi_gaji))
        .route("/admin/tenant/{id}/pratinjau", get(pratinjau))
        .route("/laporan/jenis-usaha", get(jenis_usaha))
        .merge(paritas::routes())
        .merge(jenis::routes())
        .merge(parkir::routes())
        .merge(layanan::routes())
        .merge(buku::routes())
        .merge(lainnya::routes())
        .merge(data::routes())
        .merge(dasbor::routes())
        .merge(perhatian::routes())
        .merge(analisis::routes())
        .route("/laporan/transaksi", get(transaksi))
        .route("/laporan/transaksi/{id}", get(struk))
        .route("/laporan/pembelian/{id}", get(rincian_pembelian))
        .route("/laporan/pesanan-pembelian/{id}", get(rincian_pesanan))
        .route("/laporan/pembelian", get(pembelian))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

    /// Tenant + satu kantor + akun pemilik yang sudah masuk; mengembalikan (kantor_id, cookie).
    async fn tenant(db: &PgPool, email: &str, nama: &str) -> (Uuid, String) {
        let pemilik = buat_user(db, email, "owner").await;
        let tenant = buat_tenant(db, nama, pemilik).await;
        let kantor: Uuid =
            sqlx::query_scalar("INSERT INTO kantor (tenant_id, nama) VALUES ($1, $2) RETURNING id")
                .bind(tenant)
                .bind(format!("Kantor {nama}"))
                .fetch_one(db)
                .await
                .unwrap();
        (kantor, masuk(db, email).await)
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

    async fn tx(
        db: &PgPool,
        kantor: Uuid,
        id: &str,
        (jenis, modul, kategori): (&str, &str, &str),
        jumlah: i64,
        waktu: &str,
    ) {
        baris(db, kantor, "transactions", id, json!({ "kind": jenis, "module": modul, "category": kategori, "amount": jumlah, "created_at": waktu, "voided_at": null })).await;
    }

    async fn bayar(
        db: &PgPool,
        kantor: Uuid,
        id: &str,
        tx_id: &str,
        metode: &str,
        jumlah: i64,
        waktu: &str,
    ) {
        baris(db, kantor, "payments", id, json!({ "transaction_id": tx_id, "method": metode, "amount": jumlah, "created_at": waktu })).await;
    }

    async fn ambil(db: &PgPool, cookie: Option<&str>, path: &str) -> (StatusCode, Value) {
        let (status, _, body) = kirim_ke(app_tes(db), "GET", path, json!(null), cookie).await;
        (status, body)
    }

    /// Data contoh satu kantor (lihat angka yang diharapkan di tes).
    async fn isi_contoh(db: &PgPool, k: Uuid) {
        tx(
            db,
            k,
            "t1",
            ("masuk", "kasir", ""),
            10_000,
            "2026-12-14 09:00:00",
        )
        .await;
        baris(db, k, "transactions", "t2", json!({ "kind": "masuk", "module": "kasir", "category": "", "amount": 5000, "created_at": "2026-12-14 10:00:00", "voided_at": "2026-12-14 10:30:00" })).await;
        tx(
            db,
            k,
            "t3",
            ("masuk", "umum", "Modal"),
            100_000,
            "2026-12-14 08:00:00",
        )
        .await;
        tx(
            db,
            k,
            "t4",
            ("keluar", "umum", "Listrik & air"),
            2000,
            "2026-12-14 11:00:00",
        )
        .await;
        tx(
            db,
            k,
            "t5",
            ("keluar", "kasir", ""),
            1500,
            "2026-12-14 12:00:00",
        )
        .await;
        tx(
            db,
            k,
            "t6",
            ("masuk", "kasir", ""),
            20_000,
            "2026-12-15 09:00:00",
        )
        .await;
        tx(
            db,
            k,
            "t7",
            ("masuk", "kasir", ""),
            3000,
            "2026-12-13 09:00:00",
        )
        .await;
        tx(
            db,
            k,
            "t8",
            ("masuk", "kasir", ""),
            99_999,
            "2026-11-30 09:00:00",
        )
        .await;
        // Data rusak dari perangkat: dilewati, tidak menggagalkan laporan.
        baris(db, k, "transactions", "rusak1", json!({ "kind": "masuk", "module": "kasir", "amount": "abc", "created_at": "2026-12-14 09:00:00" })).await;
        baris(db, k, "transactions", "rusak2", json!({ "kind": "masuk", "module": "kasir", "amount": 777, "created_at": "bukan tanggal" })).await;
        baris(db, k, "transactions", "rusak3", json!({ "kind": "masuk", "module": "kasir", "amount": 1.5, "created_at": "2026-12-14 09:00:00" })).await;

        bayar(db, k, "p1", "t1", "tunai", 10_000, "2026-12-14 09:00:00").await;
        bayar(db, k, "p2", "t3", "tunai", 100_000, "2026-12-14 08:00:00").await;
        bayar(db, k, "p3", "t4", "tunai", 2000, "2026-12-14 11:00:00").await;
        bayar(db, k, "p5", "t5", "tunai", 1500, "2026-12-14 12:00:00").await;
        bayar(db, k, "p6", "t7", "qris", 3000, "2026-12-13 09:00:00").await;
        bayar(db, k, "p7", "t1", "saldo", 700, "2026-12-14 09:00:00").await; // saldo member bukan uang masuk
        bayar(db, k, "p8", "t2", "tunai", 5000, "2026-12-14 10:00:00").await; // transaksi dibatalkan

        let item = |tx_id: &str,
                    pid: &str,
                    nama: &str,
                    qty: i64,
                    harga: i64,
                    modal: i64,
                    diskon: i64| json!({ "transaction_id": tx_id, "product_id": pid, "name": nama, "qty": qty, "price": harga, "cost": modal, "discount": diskon });
        baris(
            db,
            k,
            "sale_items",
            "i1",
            item("t1", "p-1", "Kopi", 2, 3000, 2000, 500),
        )
        .await;
        baris(
            db,
            k,
            "sale_items",
            "i2",
            item("t1", "p-2", "Teh", 1, 4000, 1000, 0),
        )
        .await;
        baris(
            db,
            k,
            "sale_items",
            "i3",
            item("t6", "p-1", "Kopi", 5, 3000, 2000, 0),
        )
        .await;
        baris(
            db,
            k,
            "sale_items",
            "i4",
            item("t2", "p-1", "Kopi", 100, 3000, 2000, 0),
        )
        .await;
    }

    const RENTANG: &str = "dari=2026-12-01&sampai=2026-12-31";

    #[sqlx::test(migrations = "../migrations")]
    async fn ringkasan_menghitung_omzet_dan_kas(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        isi_contoh(&db, k).await;
        let (status, body) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/ringkasan?{RENTANG}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let d = &body["data"];
        assert_eq!(
            d["total"],
            json!({ "omzet": 33_000, "jumlah_transaksi": 3, "kas_masuk": 113_000, "kas_keluar": 3500 })
        );
        assert_eq!(d["kantor_id"], json!(null));
        assert_eq!(
            d["periode"][1],
            json!({ "periode": "2026-12-14", "omzet": 10_000, "jumlah_transaksi": 1, "kas_masuk": 110_000, "kas_keluar": 3500 })
        );
        assert_eq!(d["periode"].as_array().unwrap().len(), 3);

        let (_, minggu) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/ringkasan?{RENTANG}&kelompok=minggu"),
        )
        .await;
        assert_eq!(minggu["data"]["periode"][0]["periode"], "2026-12-07");
        assert_eq!(
            minggu["data"]["periode"][1],
            json!({ "periode": "2026-12-14", "omzet": 30_000, "jumlah_transaksi": 2, "kas_masuk": 110_000, "kas_keluar": 3500 })
        );
        let (_, bulan) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/ringkasan?{RENTANG}&kelompok=bulan"),
        )
        .await;
        assert_eq!(
            (
                bulan["data"]["periode"].as_array().unwrap().len(),
                bulan["data"]["periode"][0]["omzet"].as_i64()
            ),
            (1, Some(33_000))
        );
        // Rentang sempit: hanya hari itu.
        let (_, satu) = ambil(
            &db,
            Some(&cookie),
            "/api/v1/laporan/ringkasan?dari=2026-12-15&sampai=2026-12-15",
        )
        .await;
        assert_eq!(satu["data"]["total"]["omzet"], 20_000);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn laporan_parkir_dan_jurnal_manual(db: PgPool) {
        let (k, cookie) = tenant(&db, "pk@x.id", "PK").await;
        baris(&db, k, "parking_types", "mtr", json!({"id": "mtr", "name": "Motor"})).await;
        // Keluar 2 jam (tarif 4000), langganan keluar gratis, dan satu karcis hilang berdenda; satu lagi masih di dalam.
        let sesi = |id: &str, masuk: &str, keluar: Option<&str>, sub: Option<&str>, hilang: i64, tarif: i64, denda: i64| {
            json!({"id": id, "type_id": "mtr", "entered_at": masuk, "exited_at": keluar, "sub_id": sub, "lost": hilang, "fee": tarif, "fine": denda})
        };
        baris(&db, k, "parking_sessions", "s1", sesi("s1", "2026-12-10 08:00:00", Some("2026-12-10 10:00:00"), None, 0, 4000, 0)).await;
        baris(&db, k, "parking_sessions", "s2", sesi("s2", "2026-12-11 08:00:00", Some("2026-12-11 09:00:00"), Some("b1"), 0, 0, 0)).await;
        baris(&db, k, "parking_sessions", "s3", sesi("s3", "2026-12-12 08:00:00", Some("2026-12-12 08:00:00"), None, 1, 0, 10_000)).await;
        baris(&db, k, "parking_sessions", "s4", sesi("s4", "2026-12-13 08:00:00", None, None, 0, 0, 0)).await;
        baris(&db, k, "parking_sessions", "s5", sesi("s5", "2026-11-10 08:00:00", Some("2026-11-10 09:00:00"), None, 0, 2000, 0)).await;
        baris(&db, k, "parking_sub_bills", "b1", json!({"id": "b1", "sub_id": "b1", "period": "2026-12", "amount": 50_000, "created_at": "2026-12-05 09:00:00"})).await;
        let (status, body) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/parkir?{RENTANG}")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let d = &body["data"]["laporan"];
        assert_eq!((d["keluar"].as_i64(), d["di_dalam"].as_i64(), d["iuran"].as_i64(), d["total"].as_i64()), (Some(3), Some(1), Some(50_000), Some(64_000)));
        assert_eq!(d["per_jenis"][0], json!({"nama": "Motor", "keluar": 3, "langganan": 1, "hilang": 1, "tarif": 4000, "denda": 10_000, "rata_menit": 60}));

        baris(&db, k, "manual_journals", "j1", json!({"id": "j1", "number": "JM-1", "date": "2026-12-20", "description": "Koreksi", "reverses": null})).await;
        baris(&db, k, "manual_journals", "j2", json!({"id": "j2", "number": "JM-2", "date": "2026-12-21", "description": "Balik", "reverses": "j1"})).await;
        baris(&db, k, "manual_journal_lines", "l1", json!({"id": "l1", "journal_id": "j1", "account": "Kas", "debit": 7000, "credit": 0})).await;
        baris(&db, k, "manual_journal_lines", "l2", json!({"id": "l2", "journal_id": "j1", "account": "Modal", "debit": 0, "credit": 7000})).await;
        let (status, body) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/jurnal-manual?{RENTANG}")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let j = &body["data"]["laporan"];
        assert_eq!((j[0]["nomor"].as_str(), j[0]["membalik"].as_str()), (Some("JM-2"), Some("JM-1")));
        assert_eq!((j[1]["total"].as_i64(), j[1]["dibalik"].as_bool()), (Some(7000), Some(true)));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn akuntansi_jurnal_buku_besar_dan_neraca(db: PgPool) {
        let (k, cookie) = tenant(&db, "ak@x.id", "AK").await;
        // Penjualan 11.000 (PPN 1.000), dibayar tunai 6.000 sisanya piutang, HPP 4.000; pembayaran susulan 5.000 via QRIS.
        baris(&db, k, "transactions", "t1", json!({"id": "t1", "number": "TR-1", "kind": "masuk", "module": "kasir", "description": "Jual", "amount": 11_000, "category": "", "created_at": "2026-12-10 10:00:00", "voided_at": null, "tax": 1000})).await;
        baris(&db, k, "payments", "p1", json!({"id": "p1", "transaction_id": "t1", "method": "tunai", "amount": 6000, "account": "", "created_at": "2026-12-10 10:00:00"})).await;
        baris(&db, k, "payments", "p2", json!({"id": "p2", "transaction_id": "t1", "method": "qris", "amount": 5000, "account": "QRIS Toko", "created_at": "2026-12-12 09:00:00"})).await;
        baris(&db, k, "sale_items", "i1", json!({"id": "i1", "transaction_id": "t1", "qty": 2, "cost": 2000})).await;
        let (status, body) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/akuntansi?{RENTANG}&akun=Piutang%20usaha")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let a = &body["data"]["akuntansi"];
        assert_eq!(a["jurnal_total"], 2);
        assert_eq!((a["neraca"]["seimbang"].as_bool(), a["uji"]["tidak_seimbang"].as_i64()), (Some(true), Some(0)));
        assert_eq!(a["neraca"]["total_debit"], 11_000 + 4000 + 5000);
        // Piutang: debit 5.000 saat nota, kredit 5.000 saat dilunasi → saldo 0.
        assert_eq!((a["buku"]["akhir"].as_i64(), a["buku"]["baris"].as_array().unwrap().len()), (Some(0), 2));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn laporan_fnb(db: PgPool) {
        let (k, cookie) = tenant(&db, "fb@x.id", "FB").await;
        baris(&db, k, "fnb_orders", "o1", json!({"id": "o1", "table_no": "3", "status": "lunas", "opened_at": "2026-12-10 12:00:00"})).await;
        baris(&db, k, "fnb_orders", "o2", json!({"id": "o2", "table_no": "4", "status": "terbuka", "opened_at": "2026-12-11 12:00:00"})).await;
        baris(&db, k, "fnb_order_lines", "l1", json!({"id": "l1", "order_id": "o1", "name": "Kopi", "price": 10_000, "qty": 2, "status": "diantar", "station": "bar", "created_at": "2026-12-10 12:00:00", "ready_at": "2026-12-10 12:06:00"})).await;
        baris(&db, k, "fnb_order_lines", "l2", json!({"id": "l2", "order_id": "o1", "name": "Teh", "price": 5000, "qty": 1, "status": "batal"})).await;
        baris(&db, k, "fnb_order_lines", "l3", json!({"id": "l3", "order_id": "o2", "name": "Kopi", "price": 10_000, "qty": 1, "status": "baru"})).await;
        let (status, body) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/fnb?{RENTANG}")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let d = &body["data"]["laporan"];
        assert_eq!((d["pesanan"].as_i64(), d["lunas"].as_i64(), d["omzet"].as_i64(), d["terbuka_sekarang"].as_i64(), d["nilai_terbuka_sekarang"].as_i64()), (Some(2), Some(1), Some(20_000), Some(1), Some(10_000)));
        assert_eq!(d["per_menu"][0], json!({"menu": "Kopi", "qty": 2, "omzet": 20_000}));
        assert_eq!((d["rata_siap_menit"].as_i64(), d["per_stasiun"][0]["stasiun"].as_str(), d["per_jam"][0]["jam"].as_i64()), (Some(6), Some("bar"), Some(12)));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn laporan_rental_dan_loker(db: PgPool) {
        let (k, cookie) = tenant(&db, "rl@x.id", "RL").await;
        baris(&db, k, "rental_units", "u1", json!({"id": "u1", "name": "PC 01"})).await;
        baris(&db, k, "rental_sessions", "s1", json!({"id": "s1", "unit_id": "u1", "customer": "Rizky", "started_at": "2026-12-10 10:00:00", "ended_at": "2026-12-10 11:30:00", "paused_min": 30, "fee": 6000, "package_price": 0})).await;
        baris(&db, k, "rental_sessions", "s2", json!({"id": "s2", "unit_id": "u1", "started_at": "2026-12-11 10:00:00"})).await;
        baris(&db, k, "rental_items", "i1", json!({"id": "i1", "session_id": "s1", "name": "Teh", "qty": 2, "price": 3000})).await;
        let (status, body) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/rental?{RENTANG}")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let d = &body["data"]["laporan"];
        assert_eq!((d["sesi"].as_i64(), d["menit"].as_i64(), d["jualan"].as_i64(), d["pendapatan"].as_i64(), d["berjalan"].as_i64()), (Some(1), Some(60), Some(6000), Some(12_000), Some(1)));
        assert_eq!(d["per_unit"][0]["nama"], "PC 01");

        baris(&db, k, "locker_types", "t1", json!({"id": "t1", "name": "Kecil"})).await;
        baris(&db, k, "locker_items", "b1", json!({"id": "b1", "ticket_no": "L-1", "type_id": "t1", "stored_at": "2026-12-10 09:00:00", "picked_at": "2026-12-10 12:00:00", "fee": 5000, "fine": 2000, "lost": 0})).await;
        baris(&db, k, "locker_items", "b2", json!({"id": "b2", "ticket_no": "L-2", "type_id": "t1", "stored_at": "2026-12-11 09:00:00"})).await;
        baris(&db, k, "locker_subs", "g1", json!({"id": "g1", "type_id": "t1", "name": "Dewi", "monthly_fee": 50_000, "active": 1})).await;
        baris(&db, k, "locker_sub_bills", "r1", json!({"id": "r1", "sub_id": "g1", "period": "2026-12", "amount": 50_000, "created_at": "2026-12-12 08:00:00"})).await;
        let (status, body) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/loker?{RENTANG}")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let d = &body["data"]["laporan"];
        assert_eq!((d["diambil"].as_i64(), d["dititip"].as_i64(), d["langganan"].as_i64(), d["iuran"].as_i64(), d["pendapatan"].as_i64()), (Some(1), Some(1), Some(1), Some(50_000), Some(57_000)));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn penjualan_per_hari_barang_dan_kantor(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        isi_contoh(&db, k).await;
        // Seperti laporan aplikasi, barang yang terjual harus ada di daftar barang.
        baris(
            &db,
            k,
            "products",
            "p-1",
            json!({ "name": "Kopi", "category": "Minuman", "cost": 2000 }),
        )
        .await;
        baris(
            &db,
            k,
            "products",
            "p-2",
            json!({ "name": "Teh", "category": "Minuman", "cost": 1000 }),
        )
        .await;
        let (_, hari) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/penjualan?{RENTANG}"),
        )
        .await;
        assert_eq!(
            hari["data"]["baris"][1],
            json!({ "periode": "2026-12-14", "penjualan": 10_000, "retur": 1500, "jumlah_transaksi": 1 })
        );

        let (_, barang) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/penjualan?{RENTANG}&per=barang"),
        )
        .await;
        let b = barang["data"]["baris"].as_array().unwrap();
        assert_eq!(b.len(), 2, "{barang}");
        assert_eq!(
            (
                b[0]["nama"].as_str(),
                b[0]["qty"].as_i64(),
                b[0]["omzet"].as_i64(),
                b[0]["modal"].as_i64(),
                b[0]["laba"].as_i64()
            ),
            (
                Some("Kopi"),
                Some(7),
                Some(20_500),
                Some(14_000),
                Some(6500)
            )
        );
        assert_eq!(
            (b[1]["nama"].as_str(), b[1]["laba"].as_i64()),
            (Some("Teh"), Some(3000))
        );

        let (_, kantor) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/penjualan?{RENTANG}&per=kantor"),
        )
        .await;
        assert_eq!(
            kantor["data"]["baris"],
            json!([{ "kantor_id": k, "nama": "Kantor A", "penjualan": 33_000, "retur": 1500, "jumlah_transaksi": 3 }])
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kas_per_metode_dan_saldo(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        isi_contoh(&db, k).await;
        let (_, body) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/kas?{RENTANG}"),
        )
        .await;
        let d = &body["data"];
        assert_eq!(
            d["total"],
            json!({ "masuk": 113_000, "keluar": 3500, "saldo": 109_500 })
        );
        assert_eq!(
            d["per_metode"],
            json!([{ "metode": "tunai", "masuk": 110_000, "keluar": 3500 }, { "metode": "qris", "masuk": 3000, "keluar": 0 }])
        );
        assert_eq!(d["periode"].as_array().unwrap().len(), 2);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn stok_dan_barang_menipis(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let produk = |nama: &str, min: Value, ekstra: Value| {
            let mut p = json!({ "name": nama, "category": "Minuman", "min_stock": min });
            p.as_object_mut()
                .unwrap()
                .extend(ekstra.as_object().unwrap().clone());
            p
        };
        baris(
            &db,
            k,
            "products",
            "pr1",
            produk("Kopi", json!(5), json!({})),
        )
        .await;
        baris(
            &db,
            k,
            "products",
            "pr2",
            produk("Teh", json!(5), json!({})),
        )
        .await;
        baris(
            &db,
            k,
            "products",
            "pr3",
            produk("Dihapus", json!(5), json!({ "deleted": 1 })),
        )
        .await;
        baris(
            &db,
            k,
            "products",
            "pr4",
            produk("Jasa", json!(5), json!({ "track_stock": 0 })),
        )
        .await;
        baris(
            &db,
            k,
            "products",
            "pr5",
            produk("Gula", json!(null), json!({})),
        )
        .await;
        for (id, produk_id, qty) in [
            ("m1", "pr1", 10),
            ("m2", "pr1", -2),
            ("m3", "pr1", -4),
            ("m4", "pr2", 20),
            ("m5", "pr3", 50),
        ] {
            baris(
                &db,
                k,
                "stock_moves",
                id,
                json!({ "product_id": produk_id, "qty": qty }),
            )
            .await;
        }
        let (status, body) = ambil(&db, Some(&cookie), "/api/v1/laporan/stok").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let hasil: Vec<(&str, i64, bool)> = body["data"]["produk"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    p["nama"].as_str().unwrap(),
                    p["stok"].as_i64().unwrap(),
                    p["menipis"].as_bool().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            hasil,
            [("Gula", 0, true), ("Kopi", 4, true), ("Teh", 20, false)]
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn daftar_produk_dan_pelanggan_hanya_baca(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (kb, _) = tenant(&db, "b@x.id", "B").await;
        baris(&db, k, "products", "p1", json!({ "name": "Kopi", "price": 12000, "cost": 8000, "category": "Minuman", "unit": "gelas", "min_stock": 5 })).await;
        baris(
            &db,
            k,
            "products",
            "p2",
            json!({ "name": "Jasa", "price": 5000, "track_stock": 0 }),
        )
        .await;
        baris(
            &db,
            k,
            "products",
            "p3",
            json!({ "name": "Dihapus", "deleted": 1 }),
        )
        .await;
        baris(&db, kb, "products", "px", json!({ "name": "Rahasia B" })).await;
        baris(
            &db,
            k,
            "stock_moves",
            "m1",
            json!({ "product_id": "p1", "qty": 3 }),
        )
        .await;
        baris(
            &db,
            k,
            "customers",
            "c1",
            json!({ "name": "Budi", "phone": "0812", "member_no": "M-1", "credit_limit": 50000 }),
        )
        .await;
        baris(
            &db,
            k,
            "customers",
            "c2",
            json!({ "name": "Ani", "deleted": 1 }),
        )
        .await;
        baris(&db, kb, "customers", "cx", json!({ "name": "Rahasia B" })).await;
        let (st, body) = ambil(&db, Some(&cookie), "/api/v1/laporan/produk").await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let p = body["data"]["produk"].as_array().unwrap();
        assert_eq!(p.len(), 2, "{body}");
        assert_eq!(
            (
                p[1]["nama"].as_str(),
                p[1]["harga"].as_i64(),
                p[1]["modal"].as_i64(),
                p[1]["stok"].as_i64(),
                p[1]["menipis"].as_bool()
            ),
            (Some("Kopi"), Some(12000), Some(8000), Some(3), Some(true))
        );
        assert!(p[0]["stok"].is_null(), "barang jasa tidak melacak stok");
        let (st, body) = ambil(&db, Some(&cookie), "/api/v1/laporan/pelanggan").await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let c = body["data"]["pelanggan"].as_array().unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(
            (
                c[0]["nama"].as_str(),
                c[0]["no_member"].as_str(),
                c[0]["batas_kredit"].as_i64()
            ),
            (Some("Budi"), Some("M-1"), Some(50000))
        );
        assert!(!body.to_string().contains("Rahasia B"));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn jadwal_kerja_memakai_nama_hari_dan_nama_karyawan(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (kb, _) = tenant(&db, "b@x.id", "B").await;
        baris(&db, k, "users", "u1", json!({ "name": "Budi" })).await;
        // 63 = Senin sampai Sabtu; 65 = Senin dan Minggu.
        baris(&db, k, "work_schedules", "s1", json!({ "user_id": "u1", "weekdays": 63, "start": "08:00", "end": "17:00", "grace_min": 10 })).await;
        baris(&db, k, "work_schedules", "s2", json!({ "user_id": "u9", "weekdays": 65, "start": "09:00", "end": "15:00", "grace_min": 5 })).await;
        baris(&db, k, "holidays", "h1", json!({ "day": "2026-12-25", "name": "Natal" })).await;
        baris(&db, kb, "holidays", "hb", json!({ "day": "2026-01-01", "name": "Rahasia B" })).await;
        let (st, body) = ambil(&db, Some(&cookie), "/api/v1/laporan/jadwal-kerja").await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let j = &body["data"]["jadwal_kerja"];
        assert_eq!(j["jadwal"][0]["nama"], "Budi");
        assert_eq!(j["jadwal"][0]["hari"], json!(["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu"]));
        assert_eq!(j["jadwal"][1]["nama"], "u9", "pengguna tak dikenal tampil dengan ID");
        assert_eq!(j["jadwal"][1]["hari"], json!(["Senin", "Minggu"]));
        assert_eq!(j["libur"].as_array().unwrap().len(), 1);
        assert_eq!(j["libur"][0]["nama"], "Natal");
        assert!(!body.to_string().contains("Rahasia B"));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn struk_memuat_item_pembayaran_dan_tertutup_antar_tenant(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (kb, cookie_b) = tenant(&db, "b@x.id", "B").await;
        baris(&db, k, "users", "u1", json!({ "name": "Sari" })).await;
        baris(&db, k, "transactions", "t1", json!({ "kind": "masuk", "module": "kasir", "amount": 30000, "user_id": "u1", "created_at": "2025-03-04 10:00:00" })).await;
        baris(&db, k, "sale_items", "i1", json!({ "transaction_id": "t1", "name": "Beras", "qty": 2, "price": 15000, "discount": 0 })).await;
        baris(&db, k, "payments", "p1", json!({ "transaction_id": "t1", "method": "tunai", "amount": 30000 })).await;
        let u = format!("/api/v1/laporan/transaksi/t1?kantor_id={k}");
        let (st, body) = ambil(&db, Some(&cookie), &u).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let g = &body["data"]["struk"];
        assert_eq!((g["kasir"].as_str(), g["item"][0]["nama"].as_str(), g["item"][0]["subtotal"].as_i64(), g["pembayaran"][0]["metode"].as_str()), (Some("Sari"), Some("Beras"), Some(30000), Some("tunai")));
        // Tenant lain: kantor bukan miliknya → 404; kantornya sendiri tanpa transaksi itu → 404.
        assert_eq!(ambil(&db, Some(&cookie_b), &u).await.0, StatusCode::NOT_FOUND);
        assert_eq!(ambil(&db, Some(&cookie_b), &format!("/api/v1/laporan/transaksi/t1?kantor_id={kb}")).await.0, StatusCode::NOT_FOUND);
        assert_eq!(ambil(&db, None, &u).await.0, StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn rincian_pembelian_dan_pesanan_tertutup_antar_tenant(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (_, cookie_b) = tenant(&db, "b@x.id", "B").await;
        baris(&db, k, "suppliers", "s1", json!({ "name": "PT Maju" })).await;
        baris(&db, k, "products", "pr1", json!({ "name": "Beras" })).await;
        baris(&db, k, "purchases", "b1", json!({ "supplier_id": "s1", "total": 50000, "created_at": "2025-03-04 10:00:00" })).await;
        baris(&db, k, "purchase_items", "bi1", json!({ "purchase_id": "b1", "product_id": "pr1", "qty": 10, "cost": 5000 })).await;
        baris(&db, k, "purchase_orders", "po1", json!({ "supplier_id": "s1", "number": "PO-1", "status": "sent" })).await;
        baris(&db, k, "purchase_order_items", "poi1", json!({ "order_id": "po1", "product_id": "pr1", "qty": 10, "cost": 5000, "received": 4 })).await;
        let (st, body) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/pembelian/b1?kantor_id={k}")).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let g = &body["data"]["pembelian"];
        assert_eq!((g["pemasok"].as_str(), g["item"][0]["nama"].as_str(), g["item"][0]["subtotal"].as_i64()), (Some("PT Maju"), Some("Beras"), Some(50000)));
        let (st, body) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/pesanan-pembelian/po1?kantor_id={k}")).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let g = &body["data"]["pesanan"];
        assert_eq!((g["nomor"].as_str(), g["item"][0]["nama"].as_str(), g["item"][0]["sisa"].as_i64()), (Some("PO-1"), Some("Beras"), Some(6)));
        for u in [format!("/api/v1/laporan/pembelian/b1?kantor_id={k}"), format!("/api/v1/laporan/pesanan-pembelian/po1?kantor_id={k}")] {
            assert_eq!(ambil(&db, Some(&cookie_b), &u).await.0, StatusCode::NOT_FOUND);
            assert_eq!(ambil(&db, None, &u).await.0, StatusCode::UNAUTHORIZED);
        }
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn absensi_gaji_per_karyawan_sesuai_ringkasan_desktop(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (kb, _) = tenant(&db, "b@x.id", "B").await;
        baris(&db, k, "users", "u1", json!({ "name": "Budi" })).await;
        // Maret 2025: Senin–Jumat = 21 hari, dikurangi libur Senin 3 Maret = 20 hari wajib.
        baris(&db, k, "work_schedules", "s1", json!({ "user_id": "u1", "weekdays": 31, "start": "08:00", "end": "17:00", "grace_min": 10 })).await;
        baris(&db, k, "holidays", "h1", json!({ "day": "2025-03-03", "name": "Libur" })).await;
        for (id, hari, masuk, pulang) in [("a1", "2025-03-04", "08:05:00", "17:00:00"), ("a2", "2025-03-05", "08:30:00", "17:00:00"), ("a3", "2025-03-06", "08:00:00", "")] {
            baris(&db, k, "attendance", id, json!({ "user_id": "u1", "day": hari, "clock_in": format!("{hari} {masuk}"), "clock_out": if pulang.is_empty() { String::new() } else { format!("{hari} {pulang}") } })).await;
        }
        baris(&db, k, "payslips", "p1", json!({ "user_id": "u1", "user_name": "Budi", "period": "2025-03", "base": 3000000, "commission": 100000, "bonus": 0, "deduction": 50000, "total": 3050000, "paid": 1 })).await;
        baris(&db, kb, "payslips", "pb", json!({ "user_id": "ub", "user_name": "Rahasia B", "period": "2025-03", "total": 9 })).await;
        let (st, body) = ambil(&db, Some(&cookie), "/api/v1/laporan/absensi-gaji?bulan=2025-03").await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let g = &body["data"]["absensi_gaji"];
        let r = &g["karyawan"][0];
        assert_eq!(g["karyawan"].as_array().unwrap().len(), 1);
        assert_eq!(
            (r["nama"].as_str(), r["wajib"].as_i64(), r["hadir"].as_i64(), r["terlambat"].as_i64(), r["tidak_hadir"].as_i64()),
            (Some("Budi"), Some(20), Some(2), Some(1), Some(17))
        );
        assert_eq!((r["total_gaji"].as_i64(), r["dibayar"].as_bool()), (Some(3050000), Some(true)));
        assert_eq!((g["total_gaji"].as_i64(), g["sudah_dibayar"].as_i64()), (Some(3050000), Some(3050000)));
        assert!(!body.to_string().contains("Rahasia B"));
        let (st, _) = ambil(&db, Some(&cookie), "/api/v1/laporan/absensi-gaji?bulan=2025-13").await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn laporan_pesanan_promo_member_dan_pinjaman_aset(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (kb, _) = tenant(&db, "b@x.id", "B").await;
        baris(&db, k, "suppliers", "s1", json!({ "name": "Toko A" })).await;
        baris(&db, k, "purchase_orders", "po1", json!({ "number": "PO-1", "supplier_id": "s1", "status": "dipesan", "expected_date": "2026-01-10", "created_at": "2026-01-02 09:00:00" })).await;
        baris(&db, k, "purchase_order_items", "i1", json!({ "order_id": "po1", "qty": 10, "cost": 5000, "received": 4 })).await;
        baris(&db, k, "purchase_order_items", "i2", json!({ "order_id": "po1", "qty": 5, "cost": 2000, "received": 5 })).await;
        baris(&db, k, "promos", "pr1", json!({ "name": "Diskon 10%", "kind": "percent", "value": 10, "active": 1 })).await;
        baris(&db, kb, "promos", "prb", json!({ "name": "Rahasia B", "kind": "percent", "value": 5, "active": 1 })).await;
        baris(&db, k, "customers", "c1", json!({ "name": "Budi", "member_no": "M-1" })).await;
        baris(&db, k, "customers", "c2", json!({ "name": "Tanpa Member" })).await;
        baris(&db, k, "balance_moves", "b1", json!({ "customer_id": "c1", "amount": 50000, "kind": "isi" })).await;
        baris(&db, k, "balance_moves", "b2", json!({ "customer_id": "c1", "amount": -20000, "kind": "belanja" })).await;
        baris(&db, k, "point_moves", "m1", json!({ "customer_id": "c1", "amount": 100, "kind": "belanja" })).await;
        baris(&db, k, "point_moves", "m2", json!({ "customer_id": "c1", "amount": -30, "kind": "tukar" })).await;
        baris(&db, k, "member_packages", "mp1", json!({ "customer_id": "c1", "module": "laundry", "name": "10 kg", "quota": 10, "price": 1, "expires": "" })).await;
        baris(&db, k, "member_packages", "mp2", json!({ "customer_id": "c1", "module": "laundry", "name": "Lama", "quota": 10, "price": 1, "expires": "2000-01-01" })).await;
        baris(&db, k, "loans", "l1", json!({ "name": "KUR", "principal": 1200000, "tenor": 12, "interest": 10000, "day": 5, "paid_n": 3 })).await;
        baris(&db, k, "assets", "a1", json!({ "name": "Mesin", "cost": 12000000, "bought": "2000-01-01", "life_months": 12, "salvage": 0 })).await;
        baris(&db, k, "recurring_costs", "r1", json!({ "name": "Sewa", "category": "Sewa", "amount": 1500000, "day": 5, "method": "tunai" })).await;

        let (st, body) = ambil(&db, Some(&cookie), "/api/v1/laporan/pesanan-pembelian").await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let po = &body["data"]["pesanan"][0];
        assert_eq!((po["nomor"].as_str(), po["pemasok"].as_str(), po["item"].as_i64()), (Some("PO-1"), Some("Toko A"), Some(2)));
        assert_eq!((po["qty"].as_i64(), po["diterima"].as_i64(), po["sisa"].as_i64(), po["nilai"].as_i64()), (Some(15), Some(9), Some(6), Some(60000)));

        let (_, body) = ambil(&db, Some(&cookie), "/api/v1/laporan/promo").await;
        assert_eq!(body["data"]["promo"].as_array().unwrap().len(), 1);
        assert_eq!(body["data"]["promo"][0]["nama"], "Diskon 10%");
        assert!(!body.to_string().contains("Rahasia B"));

        let (_, body) = ambil(&db, Some(&cookie), "/api/v1/laporan/member").await;
        let m = &body["data"]["member"];
        assert_eq!(m["member"].as_array().unwrap().len(), 1, "pelanggan tanpa member/saldo/poin tidak ikut");
        assert_eq!((m["member"][0]["saldo"].as_i64(), m["member"][0]["poin"].as_i64(), m["member"][0]["paket_aktif"].as_i64()), (Some(30000), Some(70), Some(1)));
        assert_eq!((m["total_saldo"].as_i64(), m["total_poin"].as_i64()), (Some(30000), Some(70)));

        let (_, body) = ambil(&db, Some(&cookie), "/api/v1/laporan/pinjaman-aset").await;
        let x = &body["data"]["pinjaman_aset"];
        let l = &x["pinjaman"][0];
        assert_eq!((l["sisa_pokok"].as_i64(), l["cicilan_berikut"].as_i64(), l["lunas"].as_bool()), (Some(900000), Some(110000), Some(false)));
        let a = &x["aset"][0];
        assert_eq!((a["susut_per_bulan"].as_i64(), a["akumulasi_susut"].as_i64(), a["nilai_buku"].as_i64()), (Some(1000000), Some(12000000), Some(0)));
        assert_eq!((x["biaya_berulang"][0]["nama"].as_str(), x["biaya_berulang"][0]["jumlah"].as_i64()), (Some("Sewa"), Some(1500000)));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn penjelajah_data_membaca_semua_tabel_per_halaman_tanpa_rahasia(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (kb, _) = tenant(&db, "b@x.id", "B").await;
        for i in 0..25 {
            baris(&db, k, "audit_log", &format!("a{i}"), json!({ "action": format!("aksi{i}"), "created_at": format!("2026-12-01 10:{i:02}:00") })).await;
        }
        baris(
            &db,
            k,
            "users",
            "u1",
            json!({ "name": "Kasir", "password_hash": "rahasia123", "pin": "1234" }),
        )
        .await;
        baris(&db, kb, "audit_log", "b1", json!({ "action": "milik-B" })).await;
        let (st, body) = ambil(
            &db,
            Some(&cookie),
            "/api/v1/data/audit_log?halaman=3&per=10",
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["total"], 25);
        assert_eq!(body["data"]["baris"].as_array().unwrap().len(), 5);
        let (_, body) = ambil(&db, Some(&cookie), "/api/v1/data/audit_log?cari=aksi7").await;
        assert_eq!(body["data"]["total"], 1);
        let (_, body) = ambil(&db, Some(&cookie), "/api/v1/data/users").await;
        let teks = body.to_string();
        assert!(
            teks.contains("Kasir") && !teks.contains("rahasia123") && !teks.contains("1234"),
            "{teks}"
        );
        assert!(!ambil(&db, Some(&cookie), "/api/v1/data/audit_log")
            .await
            .1
            .to_string()
            .contains("milik-B"));
        let (st, _) = ambil(&db, Some(&cookie), "/api/v1/data/pg_user").await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        let (_, body) = ambil(&db, Some(&cookie), "/api/v1/data").await;
        let hitung = |n: &str| {
            body["data"]["tabel"]
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["nama"] == n)
                .unwrap()["jumlah"]
                .clone()
        };
        assert_eq!(
            (hitung("audit_log"), hitung("users"), hitung("loans")),
            (25.into(), 1.into(), 0.into())
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn daftar_usaha_memuat_usaha_tanpa_kantor(db: PgPool) {
        let (_, cookie) = tenant(&db, "a@x.id", "A").await;
        let pemilik: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE email = 'a@x.id'")
            .fetch_one(&db)
            .await
            .unwrap();
        crate::tes_util::buat_tenant(&db, "Kosong", pemilik).await;
        let (_, _) = tenant(&db, "b@x.id", "B").await;
        let (st, body) = ambil(&db, Some(&cookie), "/api/v1/usaha").await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let nama: Vec<(&str, i64)> = body["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|u| (u["nama"].as_str().unwrap(), u["kantor"].as_i64().unwrap()))
            .collect();
        assert_eq!(nama, [("A", 1), ("Kosong", 0)]);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn tenant_tidak_bisa_membaca_tenant_lain(db: PgPool) {
        let (ka, cookie_a) = tenant(&db, "a@x.id", "A").await;
        let (kb, cookie_b) = tenant(&db, "b@x.id", "B").await;
        isi_contoh(&db, ka).await;
        tx(
            &db,
            kb,
            "b1",
            ("masuk", "kasir", ""),
            777_777,
            "2026-12-14 09:00:00",
        )
        .await;
        bayar(
            &db,
            kb,
            "bp1",
            "b1",
            "tunai",
            777_777,
            "2026-12-14 09:00:00",
        )
        .await;
        baris(
            &db,
            kb,
            "products",
            "bpr",
            json!({ "name": "Rahasia B", "min_stock": 1 }),
        )
        .await;
        baris(&db, kb, "sale_items", "bi", json!({ "transaction_id": "b1", "product_id": "bpr", "name": "Rahasia B", "qty": 1, "price": 777_777, "cost": 0, "discount": 0 })).await;

        // Tiap pemilik hanya melihat kantornya sendiri di semua laporan.
        for path in [
            "ringkasan",
            "penjualan",
            "penjualan?per=barang",
            "penjualan?per=kantor",
            "kas",
        ] {
            let sambung = if path.contains('?') { '&' } else { '?' };
            let url = format!("/api/v1/laporan/{path}{sambung}{RENTANG}");
            let (_, a) = ambil(&db, Some(&cookie_a), &url).await;
            let (_, b) = ambil(&db, Some(&cookie_b), &url).await;
            assert!(
                !a.to_string().contains("777777") && !a.to_string().contains("Rahasia B"),
                "A melihat data B di {path}: {a}"
            );
            assert!(
                b.to_string().contains("777777") || b.to_string().contains("777_777"),
                "B tidak melihat datanya di {path}: {b}"
            );
            assert!(
                !b.to_string().contains("Kopi") && !b.to_string().contains("33000"),
                "B melihat data A di {path}: {b}"
            );
        }
        let (_, stok_a) = ambil(&db, Some(&cookie_a), "/api/v1/laporan/stok").await;
        assert!(!stok_a.to_string().contains("Rahasia B"));

        // Memilih kantor tenant lain (atau yang tidak ada) = 404 yang sama.
        for kantor in [kb, Uuid::nil()] {
            for path in ["ringkasan", "penjualan", "kas"] {
                let (status, body) = ambil(
                    &db,
                    Some(&cookie_a),
                    &format!("/api/v1/laporan/{path}?{RENTANG}&kantor_id={kantor}"),
                )
                .await;
                assert_eq!(
                    (status, body["error"]["kode"].as_str()),
                    (StatusCode::NOT_FOUND, Some("KANTOR_TIDAK_DITEMUKAN")),
                    "{path}"
                );
            }
            assert_eq!(
                ambil(
                    &db,
                    Some(&cookie_a),
                    &format!("/api/v1/laporan/stok?kantor_id={kantor}")
                )
                .await
                .0,
                StatusCode::NOT_FOUND
            );
        }
        let (_, daftar) = ambil(&db, Some(&cookie_a), "/api/v1/kantor").await;
        assert_eq!(daftar["data"].as_array().unwrap().len(), 1);
        assert_eq!(daftar["data"][0]["kantor_id"], json!(ka));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn gabungan_menjumlahkan_kantor_dan_filter_satu_kantor(db: PgPool) {
        let (k1, cookie) = tenant(&db, "a@x.id", "A").await;
        let tenant_id: Uuid = sqlx::query_scalar("SELECT tenant_id FROM kantor WHERE id = $1")
            .bind(k1)
            .fetch_one(&db)
            .await
            .unwrap();
        let k2: Uuid = sqlx::query_scalar(
            "INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'Cabang 2') RETURNING id",
        )
        .bind(tenant_id)
        .fetch_one(&db)
        .await
        .unwrap();
        tx(
            &db,
            k1,
            "a1",
            ("masuk", "kasir", ""),
            1000,
            "2026-12-14 09:00:00",
        )
        .await;
        tx(
            &db,
            k2,
            "a1",
            ("masuk", "kasir", ""),
            4000,
            "2026-12-14 09:00:00",
        )
        .await; // id sama di kantor lain
        let (_, semua) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/ringkasan?{RENTANG}"),
        )
        .await;
        assert_eq!(semua["data"]["total"]["omzet"], 5000);
        let (_, satu) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/ringkasan?{RENTANG}&kantor_id={k2}"),
        )
        .await;
        assert_eq!(
            (
                satu["data"]["total"]["omzet"].as_i64(),
                satu["data"]["kantor_id"].clone()
            ),
            (Some(4000), json!(k2))
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn data_per_memuat_waktu_sinkron_terakhir(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (_, sebelum) = ambil(&db, Some(&cookie), "/api/v1/kantor").await;
        assert_eq!(sebelum["data"][0]["terakhir_sinkron"], json!(null));
        sqlx::query("INSERT INTO status_sinkron (kantor_id, terakhir_sinkron, skema_versi) VALUES ($1, '2026-12-13T08:30:00Z', 42)").bind(k).execute(&db).await.unwrap();
        let (_, laporan) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/ringkasan?{RENTANG}"),
        )
        .await;
        assert_eq!(
            laporan["data"]["data_per"][0]["terakhir_sinkron"],
            "2026-12-13T08:30:00Z"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn hanya_owner_dengan_sesi_boleh(db: PgPool) {
        buat_user(&db, "admin@x.id", "superadmin").await;
        let admin = masuk(&db, "admin@x.id").await;
        for path in [
            "/api/v1/kantor",
            "/api/v1/laporan/ringkasan?dari=2026-12-01&sampai=2026-12-31",
            "/api/v1/laporan/penjualan?dari=2026-12-01&sampai=2026-12-31",
            "/api/v1/laporan/kas?dari=2026-12-01&sampai=2026-12-31",
            "/api/v1/laporan/stok",
        ] {
            let (status, body) = ambil(&db, Some(&admin), path).await;
            assert_eq!(
                (status, body["error"]["kode"].as_str()),
                (StatusCode::FORBIDDEN, Some("DILARANG")),
                "superadmin tanpa impersonate {path}"
            );
            assert_eq!(
                ambil(&db, None, path).await.0,
                StatusCode::UNAUTHORIZED,
                "tanpa sesi {path}"
            );
        }
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn parameter_tidak_valid_ditolak(db: PgPool) {
        let (_, cookie) = tenant(&db, "a@x.id", "A").await;
        let dasar = "/api/v1/laporan/ringkasan";
        let salah_422 = [
            "?dari=2026-13-01&sampai=2026-12-31",
            "?dari=2026-12-31&sampai=2026-12-01",
            "?dari=2025-01-01&sampai=2026-12-31",
            "?dari=2026-12-01&sampai=2026-12-31&kelompok=tahun",
            "?dari=2026-12-01&sampai=bukan",
        ];
        for q in salah_422 {
            assert_eq!(
                ambil(&db, Some(&cookie), &format!("{dasar}{q}")).await.0,
                StatusCode::UNPROCESSABLE_ENTITY,
                "{q}"
            );
        }
        assert_eq!(
            ambil(
                &db,
                Some(&cookie),
                &format!("/api/v1/laporan/penjualan?{RENTANG}&per=x")
            )
            .await
            .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        for q in [
            "",
            "?dari=2026-12-01",
            "?dari=2026-12-01&sampai=2026-12-31&kantor_id=bukan-uuid",
        ] {
            assert_eq!(
                ambil(&db, Some(&cookie), &format!("{dasar}{q}")).await.0,
                StatusCode::BAD_REQUEST,
                "{q}"
            );
        }
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn laba_rugi_transaksi_pembelian_piutang_dan_utang(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (_, cookie_b) = tenant(&db, "b@x.id", "B").await;
        let w = "2026-12-14 09:00:00";
        tx(&db, k, "t1", ("masuk", "kasir", ""), 10_000, w).await;
        baris(&db, k, "sale_items", "i1", json!({ "transaction_id": "t1", "product_id": "p", "name": "Beras", "qty": 2, "price": 5000, "cost": 3000 })).await;
        tx(&db, k, "t2", ("keluar", "kasir", ""), 1_500, w).await;
        tx(&db, k, "t3", ("keluar", "umum", "Listrik"), 2_000, w).await;
        tx(&db, k, "t4", ("keluar", "umum", "Prive pemilik"), 500, w).await;
        tx(&db, k, "t5", ("masuk", "laundry", ""), 4_000, w).await;
        tx(&db, k, "t6", ("keluar", "pembelian", ""), 3_000, w).await;
        // Piutang pelanggan: 8.000 belum lunas, dibayar 3.000.
        baris(&db, k, "transactions", "t7", json!({ "kind": "masuk", "module": "kasir", "category": "", "amount": 8000, "paid": 0, "customer_id": "c1", "created_at": "2026-12-01 08:00:00", "voided_at": null })).await;
        baris(
            &db,
            k,
            "customers",
            "c1",
            json!({ "name": "Bu Ani", "phone": "0811" }),
        )
        .await;
        bayar(&db, k, "y1", "t7", "tunai", 3_000, w).await;
        // Utang supplier: pembelian 7.000 belum lunas, dibayar 2.000.
        baris(&db, k, "transactions", "t8", json!({ "kind": "keluar", "module": "pembelian", "category": "", "amount": 7000, "paid": 0, "created_at": "2026-12-02 08:00:00", "voided_at": null })).await;
        baris(&db, k, "purchases", "pb1", json!({ "supplier_id": "s1", "total": 7000, "transaction_id": "t8", "created_at": "2026-12-02 08:00:00" })).await;
        baris(
            &db,
            k,
            "suppliers",
            "s1",
            json!({ "name": "CV Sumber", "phone": "0822" }),
        )
        .await;
        baris(
            &db,
            k,
            "purchase_items",
            "pi1",
            json!({ "purchase_id": "pb1", "product_id": "p", "qty": 1, "cost": 7000 }),
        )
        .await;
        bayar(&db, k, "y2", "t8", "tunai", 2_000, w).await;

        let ambil_data = |cookie: String, jalur: String| {
            let db = db.clone();
            async move { ambil(&db, Some(&cookie), &format!("/api/v1/laporan/{jalur}")).await }
        };
        let (status, lr) = ambil_data(cookie.clone(), format!("laba-rugi?{RENTANG}")).await;
        assert_eq!(status, StatusCode::OK, "{lr}");
        let d = &lr["data"];
        assert_eq!(
            (
                d["penjualan"].as_i64(),
                d["retur"].as_i64(),
                d["hpp"].as_i64(),
                d["laba_kotor"].as_i64()
            ),
            (Some(18_000), Some(1_500), Some(6_000), Some(10_500))
        );
        assert_eq!(
            (
                d["pendapatan_lain"].as_i64(),
                d["biaya_total"].as_i64(),
                d["pembelian"].as_i64()
            ),
            (Some(4_000), Some(2_000), Some(10_000))
        );
        assert_eq!(d["laba_bersih"], 12_500);
        assert_eq!(d["biaya"], json!([{ "nama": "Listrik", "jumlah": 2000 }]));

        let (_, trx) = ambil_data(cookie.clone(), format!("transaksi?{RENTANG}")).await;
        assert_eq!(trx["data"]["baris"].as_array().unwrap().len(), 8);
        let (_, pem) = ambil_data(cookie.clone(), format!("pembelian?{RENTANG}")).await;
        assert_eq!(pem["data"]["baris"][0]["supplier"], "CV Sumber");
        assert_eq!(pem["data"]["baris"][0]["jumlah_barang"], 1);
        let (_, pi) = ambil_data(cookie.clone(), "piutang".into()).await;
        assert_eq!(
            (
                pi["data"]["baris"][0]["nama"].as_str(),
                pi["data"]["baris"][0]["total"].as_i64()
            ),
            (Some("Bu Ani"), Some(5_000))
        );
        let (_, ut) = ambil_data(cookie.clone(), "utang-supplier".into()).await;
        assert_eq!(
            (
                ut["data"]["baris"][0]["nama"].as_str(),
                ut["data"]["baris"][0]["total"].as_i64()
            ),
            (Some("CV Sumber"), Some(5_000))
        );
        // Tenant lain tidak melihat data ini; tanpa sesi ditolak.
        for jalur in [
            format!("laba-rugi?{RENTANG}"),
            format!("transaksi?{RENTANG}"),
            "piutang".into(),
            "utang-supplier".into(),
        ] {
            let (_, b) = ambil_data(cookie_b.clone(), jalur.clone()).await;
            assert!(
                b["data"]["baris"].as_array().is_none_or(|x| x.is_empty())
                    && b["data"]["penjualan"].as_i64().unwrap_or(0) == 0,
                "{jalur}: {b}"
            );
            assert_eq!(
                ambil(&db, None, &format!("/api/v1/laporan/{jalur}"))
                    .await
                    .0,
                StatusCode::UNAUTHORIZED
            );
        }
    }

    /// Dua kantor dalam satu tenant dengan data golden yang sama: laporan gabungan harus tepat dua kali laporan satu kantor,
    /// dan memilih kantor A atau B memberi angka yang sama dengan data satu kantor (tidak ada kebocoran antarkantor).
    #[sqlx::test(migrations = "../migrations")]
    async fn laporan_gabungan_dua_kantor_menjumlahkan_dan_kantor_terpisah(db: PgPool) {
        let golden: Value =
            serde_json::from_str(include_str!("../tests/golden/paritas.json")).unwrap();
        let (a, cookie) = tenant(&db, "a@x.id", "A").await;
        let b: Uuid = sqlx::query_scalar("INSERT INTO kantor (tenant_id, nama) SELECT tenant_id, 'Kantor B' FROM kantor WHERE id = $1 RETURNING id")
            .bind(a)
            .fetch_one(&db)
            .await
            .unwrap();
        for kantor in [a, b] {
            for r in golden["rows"].as_array().unwrap() {
                sqlx::query("INSERT INTO data_sinkron (kantor_id, tabel, row_id, updated_at, dihapus, data) VALUES ($1, $2, $3, now(), $4, $5)")
                    .bind(kantor)
                    .bind(r["tabel"].as_str().unwrap())
                    .bind(r["id"].as_str().unwrap())
                    .bind(r["dihapus"].as_bool().unwrap())
                    .bind(&r["data"])
                    .execute(&db)
                    .await
                    .unwrap();
            }
        }
        let rentang = "dari=2026-12-01&sampai=2026-12-31";
        let data = |jalur: String| {
            let (db, cookie) = (db.clone(), cookie.clone());
            async move {
                let (st, j) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/{jalur}")).await;
                assert_eq!(st, StatusCode::OK, "{jalur}: {j}");
                j["data"].clone()
            }
        };
        // (jalur, kunci hasil, bidang angka yang dijumlahkan)
        let cek: [(&str, &str, &[&str]); 7] = [
            (
                "laba-rugi",
                "",
                &[
                    "penjualan",
                    "retur",
                    "hpp",
                    "pembelian",
                    "biaya_total",
                    "pendapatan_lain",
                    "laba_bersih",
                ],
            ),
            (
                "arus-kas",
                "arus",
                &[
                    "masuk",
                    "keluar",
                    "modal_masuk",
                    "prive_keluar",
                    "pembelian",
                    "refund",
                ],
            ),
            (
                "dasbor",
                "dasbor",
                &[
                    "pemasukan",
                    "pengeluaran",
                    "transaksi",
                    "piutang",
                    "laba_kotor",
                    "laundry_berjalan",
                    "tagihan_sewa_belum",
                ],
            ),
            (
                "laundry",
                "laporan",
                &["pesanan", "omzet", "express", "hpp_bahan", "diskon"],
            ),
            (
                "kos",
                "laporan",
                &[
                    "kamar",
                    "terisi",
                    "diterima",
                    "ditagih",
                    "sisa",
                    "proyeksi_bulanan",
                ],
            ),
            (
                "booking",
                "laporan",
                &["total", "selesai", "batal", "tidak_datang", "pendapatan"],
            ),
            ("kas", "total", &["masuk", "keluar", "saldo"]),
        ];
        let mut beda: Vec<String> = Vec::new();
        for (jalur, kunci, bidang) in cek {
            let ambil_kunci = |v: Value| {
                if kunci.is_empty() {
                    v
                } else {
                    v[kunci].clone()
                }
            };
            let gabungan = ambil_kunci(data(format!("{jalur}?{rentang}")).await);
            let satu_a = ambil_kunci(data(format!("{jalur}?{rentang}&kantor_id={a}")).await);
            let satu_b = ambil_kunci(data(format!("{jalur}?{rentang}&kantor_id={b}")).await);
            for f in bidang {
                let (g, x, y) = (
                    gabungan[*f].as_i64().unwrap_or(0),
                    satu_a[*f].as_i64().unwrap_or(0),
                    satu_b[*f].as_i64().unwrap_or(0),
                );
                if x != y || g != x + y {
                    beda.push(format!(
                        "{jalur}.{f}: gabungan {g}, kantor A {x}, kantor B {y}"
                    ));
                }
            }
        }
        // Penjualan per kantor: dua baris dengan angka sama; stok dua kali jumlah barang.
        let per_kantor = data(format!("penjualan?{rentang}&per=kantor")).await["baris"].clone();
        let p = per_kantor.as_array().unwrap();
        if p.len() != 2 || p[0]["penjualan"] != p[1]["penjualan"] {
            beda.push(format!("penjualan per kantor: {per_kantor}"));
        }
        let stok_a = data(format!("stok?kantor_id={a}")).await["produk"]
            .as_array()
            .unwrap()
            .len();
        let stok_gabungan = data("stok".into()).await["produk"]
            .as_array()
            .unwrap()
            .len();
        if stok_gabungan != stok_a * 2 {
            beda.push(format!(
                "stok: gabungan {stok_gabungan}, satu kantor {stok_a}"
            ));
        }
        // Pastikan angkanya bukan nol semua (tes tidak kosong): penjualan gabungan dua kali satu kantor, dan > 0.
        let lr_g = data(format!("laba-rugi?{rentang}")).await["penjualan"]
            .as_i64()
            .unwrap();
        let lr_a = data(format!("laba-rugi?{rentang}&kantor_id={a}")).await["penjualan"]
            .as_i64()
            .unwrap();
        assert!(lr_a > 0 && lr_g == 2 * lr_a, "{lr_g} vs {lr_a}");
        assert!(
            beda.is_empty(),
            "laporan gabungan dua kantor tidak konsisten:\n{}",
            beda.join("\n")
        );
    }

    /// Tes golden: baris sinkron dan angka acuan dihasilkan oleh kode inti aplikasi desktop UsahaKu
    /// (lihat tests/golden/README.md). Angka laporan Central harus sama dengan laporan di aplikasi.
    #[sqlx::test(migrations = "../migrations")]
    async fn angka_laporan_sama_dengan_aplikasi_desktop(db: PgPool) {
        let golden: Value =
            serde_json::from_str(include_str!("../tests/golden/paritas.json")).unwrap();
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        for r in golden["rows"].as_array().unwrap() {
            sqlx::query("INSERT INTO data_sinkron (kantor_id, tabel, row_id, updated_at, dihapus, data) VALUES ($1, $2, $3, now(), $4, $5)")
                .bind(k)
                .bind(r["tabel"].as_str().unwrap())
                .bind(r["id"].as_str().unwrap())
                .bind(r["dihapus"].as_bool().unwrap())
                .bind(&r["data"])
                .execute(&db)
                .await
                .unwrap();
        }
        let e = &golden["expected"];
        let rentang = "dari=2026-12-01&sampai=2026-12-31";
        let data = |jalur: String| {
            let (db, cookie) = (db.clone(), cookie.clone());
            async move {
                let (st, b) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/{jalur}")).await;
                assert_eq!(st, StatusCode::OK, "{jalur}: {b}");
                b["data"].clone()
            }
        };
        let mut beda: Vec<String> = Vec::new();
        let mut cek = |nama: &str, pusat: Value, aplikasi: Value| {
            if pusat != aplikasi {
                beda.push(format!(
                    "{nama}\n  pusat    : {pusat}\n  aplikasi : {aplikasi}"
                ));
            }
        };
        let pasang = |daftar: &Value, a: &str, b: &str| -> Value {
            Value::Array(
                daftar
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| json!({ "name": x[a], "amount": x[b] }))
                    .collect(),
            )
        };

        // Laba rugi dan arus kas: periode ini, periode sebelumnya, dan periode kosong.
        for (kunci, dari, sampai) in [
            ("report", "2026-12-01", "2026-12-31"),
            ("report_sebelumnya", "2026-11-01", "2026-11-30"),
            ("report_kosong", "2027-01-01", "2027-01-31"),
        ] {
            let r = &e[kunci];
            let q = format!("dari={dari}&sampai={sampai}");
            let lr = data(format!("laba-rugi?{q}")).await;
            cek(
                &format!("{kunci}: laba rugi"),
                json!({
                    "sales": lr["penjualan"], "returns": lr["retur"], "net_sales": lr["penjualan_bersih"], "cogs": lr["hpp"],
                    "gross_profit": lr["laba_kotor"], "other_income": pasang(&lr["pendapatan_lain_rinci"], "nama", "jumlah"),
                    "expenses": pasang(&lr["biaya"], "nama", "jumlah"), "expense_total": lr["biaya_total"],
                    "stock_loss": lr["kerugian_barang"], "stock_gain": lr["kelebihan_barang"], "depreciation": lr["penyusutan"],
                    "net_profit": lr["laba_bersih"], "purchases": lr["pembelian"],
                }),
                json!({
                    "sales": r["sales"], "returns": r["returns"], "net_sales": r["net_sales"], "cogs": r["cogs"],
                    "gross_profit": r["gross_profit"], "other_income": r["other_income"], "expenses": r["expenses"],
                    "expense_total": r["expense_total"], "stock_loss": r["stock_loss"], "stock_gain": r["stock_gain"],
                    "depreciation": r["depreciation"], "net_profit": r["net_profit"], "purchases": r["purchases"],
                }),
            );
            let a = &data(format!("arus-kas?{q}")).await["arus"];
            cek(
                &format!("{kunci}: arus kas"),
                json!({
                    "cash_in": a["masuk"], "cash_out": a["keluar"], "cash_by_method": pasang(&a["per_metode"], "nama", "jumlah"),
                    "cash_by_account": pasang(&a["per_rekening"], "nama", "jumlah"), "owner_in": a["modal_masuk"], "owner_out": a["prive_keluar"],
                    "purchases": a["pembelian"], "refunds": a["refund"], "balance_in": a["isi_saldo"], "paid_by_balance": a["bayar_saldo"],
                    "balance_total": a["saldo_member"],
                }),
                json!({
                    "cash_in": r["cash_in"], "cash_out": r["cash_out"], "cash_by_method": r["cash_by_method"], "cash_by_account": r["cash_by_account"],
                    "owner_in": r["owner_in"], "owner_out": r["owner_out"], "purchases": r["purchases"], "refunds": r["refunds"],
                    "balance_in": r["balance_in"], "paid_by_balance": r["paid_by_balance"], "balance_total": r["balance_total"],
                }),
            );
        }

        // Grafik penjualan per hari dan jam ramai.
        let jam = &data(format!("jam-ramai?{rentang}")).await["jam"];
        cek(
            "jam ramai: per hari",
            jam["per_hari"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| json!([x["tanggal"], x["jumlah"]]))
                .collect(),
            e["chart"]["by_day"].clone(),
        );
        cek(
            "jam ramai: per jam",
            jam["per_jam"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x["jumlah"].clone())
                .collect(),
            e["chart"]["by_hour"].clone(),
        );

        // Penjualan per barang dan per kategori.
        let barang = data(format!("penjualan?{rentang}&per=barang")).await["baris"].clone();
        cek("per barang", barang.as_array().unwrap().iter().map(|x| json!({ "product_id": x["produk_id"], "name": x["nama"], "category": x["kategori"],
            "qty": x["qty"], "revenue": x["omzet"], "cost": x["modal"], "profit": x["laba"] })).collect(),
            e["per_barang"].as_array().unwrap().iter().map(|x| json!({ "product_id": x["product_id"], "name": x["name"], "category": x["category"],
            "qty": x["qty"], "revenue": x["revenue"], "cost": x["cost"], "profit": x["profit"] })).collect());
        let mut kat: std::collections::BTreeMap<String, [i64; 4]> =
            std::collections::BTreeMap::new();
        for x in e["per_barang"].as_array().unwrap() {
            let nama = x["category"]
                .as_str()
                .filter(|c| !c.is_empty())
                .unwrap_or("Tanpa kategori")
                .to_string();
            let v = kat.entry(nama).or_default();
            for (i, f) in ["qty", "revenue", "cost", "profit"].iter().enumerate() {
                v[i] += x[*f].as_i64().unwrap();
            }
        }
        let mut kat: Vec<_> = kat.into_iter().collect();
        kat.sort_by(|a, b| b.1[1].cmp(&a.1[1]).then(a.0.cmp(&b.0)));
        cek(
            "per kategori",
            data(format!("kategori?{rentang}")).await["baris"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| json!([x["kategori"], x["qty"], x["omzet"], x["modal"], x["laba"]]))
                .collect(),
            kat.iter()
                .map(|(n, v)| json!([n, v[0], v[1], v[2], v[3]]))
                .collect(),
        );

        // Kasir dan shift.
        let ksr = &data(format!("kasir?{rentang}")).await["kasir"];
        cek("per kasir", ksr["kasir"].as_array().unwrap().iter().map(|x| json!({ "user_id": x["user_id"], "name": x["nama"], "tx_count": x["transaksi"],
            "sales": x["penjualan"], "voided": x["batal"], "by_method": pasang(&x["per_metode"], "nama", "jumlah") })).collect(),
            e["per_kasir"].as_array().unwrap().iter().map(|x| json!({ "user_id": x["user_id"], "name": x["name"], "tx_count": x["tx_count"],
            "sales": x["sales"], "voided": x["voided"], "by_method": x["by_method"] })).collect());
        cek("shift", ksr["shift"].as_array().unwrap().iter().map(|x| json!({ "id": x["id"], "user_name": x["kasir"], "opened_at": x["dibuka"],
            "closed_at": x["ditutup"], "opening_cash": x["modal_awal"], "cash_in": x["kas_masuk"], "cash_out": x["kas_keluar"],
            "expected_cash": x["seharusnya"], "counted_cash": x["dihitung"], "difference": x["selisih"], "tx_count": x["transaksi"],
            "by_method": x["per_metode"].as_array().unwrap().iter().map(|m| json!({ "method": m["nama"], "total": m["jumlah"] })).collect::<Vec<_>>() })).collect(),
            e["shift"].as_array().unwrap().iter().map(|x| json!({ "id": x["id"], "user_name": x["user_name"], "opened_at": x["opened_at"],
            "closed_at": x["closed_at"], "opening_cash": x["opening_cash"], "cash_in": x["cash_in"], "cash_out": x["cash_out"],
            "expected_cash": x["expected_cash"], "counted_cash": x["counted_cash"], "difference": x["difference"], "tx_count": x["tx_count"],
            "by_method": x["by_method"] })).collect());

        // Pajak: per hari (satu bulan) dan per bulan (dua bulan).
        for (kunci, dari, sampai) in [
            ("pajak", "2026-12-01", "2026-12-31"),
            ("pajak_tahunan", "2026-11-01", "2026-12-31"),
        ] {
            let baris = data(format!("pajak?dari={dari}&sampai={sampai}")).await["baris"].clone();
            cek(kunci, baris.as_array().unwrap().iter().map(|x| json!({ "period": x["periode"], "count": x["nota"], "sales": x["penjualan"],
                "dpp": x["dpp"], "service": x["layanan"], "tax": x["ppn"], "fees": x["biaya_tambahan"] })).collect(), e[kunci].clone());
        }

        // Kerugian barang dan riwayat opname (termasuk rincian opname).
        let rg = &data(format!("kerugian?{rentang}")).await["kerugian"];
        let r = &e["report"];
        cek(
            "kerugian: total",
            json!([rg["rugi"], rg["kelebihan"]]),
            json!([r["stock_loss"], r["stock_gain"]]),
        );
        let mut pusat: Vec<Value> = rg["rincian"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| {
                json!([
                    x["waktu"],
                    x["produk"],
                    x["jenis"],
                    x["catatan"],
                    x["qty"],
                    x["nilai"]
                ])
            })
            .collect();
        let mut app: Vec<Value> = r["losses"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| {
                json!([
                    x["created_at"],
                    x["product"],
                    x["kind"],
                    x["note"],
                    x["qty"],
                    x["value"]
                ])
            })
            .collect();
        pusat.sort_by_key(|v| v.to_string());
        app.sort_by_key(|v| v.to_string());
        cek("kerugian: rincian", Value::Array(pusat), Value::Array(app));
        cek(
            "opname",
            rg["opname"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    json!([
                        x["waktu"],
                        x["pengguna"],
                        x["catatan"],
                        x["dicacah"],
                        x["berubah"],
                        x["selisih_qty"],
                        x["selisih_nilai"]
                    ])
                })
                .collect(),
            r["opnames"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    json!([
                        x["created_at"],
                        x["user_name"],
                        x["note"],
                        x["counted"],
                        x["changed"],
                        x["qty_diff"],
                        x["value_diff"]
                    ])
                })
                .collect(),
        );
        let o1 = rg["opname"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["id"] == "o1")
            .unwrap();
        cek(
            "opname: rincian o1",
            o1["barang"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    json!([
                        x["produk"],
                        x["sistem"],
                        x["hitung"],
                        x["selisih"],
                        x["nilai"]
                    ])
                })
                .collect(),
            e["opname_o1"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    json!([
                        x["product"],
                        x["system_qty"],
                        x["counted_qty"],
                        x["diff"],
                        x["value"]
                    ])
                })
                .collect(),
        );

        // Piutang dan utang supplier per 2026-12-14; saldo kas.
        let pi = data("piutang?per_tanggal=2026-12-14".into()).await["baris"].clone();
        cek(
            "piutang",
            pi.as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    json!([
                        x["pihak_id"],
                        x["nama"],
                        x["telepon"],
                        x["umur_0_30"],
                        x["umur_31_60"],
                        x["umur_60_lebih"],
                        x["total"],
                        x["tertua"]
                    ])
                })
                .collect(),
            e["piutang"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    json!([
                        x["customer_id"],
                        x["name"],
                        x["phone"],
                        x["d0_30"],
                        x["d31_60"],
                        x["d60"],
                        x["total"],
                        x["oldest"]
                    ])
                })
                .collect(),
        );
        let ut = data("utang-supplier?per_tanggal=2026-12-14".into()).await["baris"].clone();
        cek(
            "utang supplier",
            ut.as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    json!([
                        x["pihak_id"],
                        x["nama"],
                        x["telepon"],
                        x["bank"],
                        x["jumlah"],
                        x["total"],
                        x["tertua"],
                        x["jatuh_tempo"],
                        x["lewat_tempo"]
                    ])
                })
                .collect(),
            e["utang_supplier"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    json!([
                        x["supplier_id"],
                        x["name"],
                        x["phone"],
                        x["bank"],
                        x["count"],
                        x["total"],
                        x["oldest"],
                        x["next_due"],
                        x["overdue"]
                    ])
                })
                .collect(),
        );
        cek(
            "saldo kas",
            pasang(&data("saldo-kas".into()).await["baris"], "nama", "jumlah"),
            e["saldo_kas"].clone(),
        );

        // Laundry, kos, dan booking: periode ini dan periode kosong. Angka pecahan (kg) dibandingkan sebagai bilangan.
        let f = |v: &Value| json!(v.as_f64().unwrap_or(0.0));
        for (kunci, dari, sampai) in [
            ("", "2026-12-01", "2026-12-31"),
            ("_kosong", "2027-02-01", "2027-02-28"),
        ] {
            let q = format!("dari={dari}&sampai={sampai}");
            let l = &data(format!("laundry?{q}")).await["laporan"];
            let a = &e[format!("laundry{kunci}")];
            cek(
                &format!("laundry{kunci}: ringkasan"),
                json!([
                    l["pesanan"],
                    l["omzet"],
                    l["express"],
                    l["terlambat"],
                    f(&l["kg"]),
                    l["hpp_bahan"],
                    l["diskon"]
                ]),
                json!([
                    a["orders"],
                    a["revenue"],
                    a["express"],
                    a["late"],
                    f(&a["kg"]),
                    a["material_cost"],
                    a["discount"]
                ]),
            );
            cek(
                &format!("laundry{kunci}: per layanan"),
                l["per_layanan"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| {
                        json!([
                            x["nama"],
                            x["satuan"],
                            f(&x["qty"]),
                            x["total"],
                            x["pesanan"]
                        ])
                    })
                    .collect(),
                a["by_service"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| json!([x["name"], x["unit"], f(&x["qty"]), x["total"], x["orders"]]))
                    .collect(),
            );
            cek(
                &format!("laundry{kunci}: per hari"),
                l["per_hari"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| json!([x["tanggal"], x["pesanan"], x["omzet"]]))
                    .collect(),
                a["by_day"].clone(),
            );
            let u = if kunci.is_empty() {
                e["upah_laundry"].clone()
            } else {
                json!([])
            };
            cek(
                &format!("laundry{kunci}: upah"),
                l["upah"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| json!([x["pekerja"], x["tahap"], x["tugas"], f(&x["kg"]), x["upah"]]))
                    .collect(),
                u.as_array()
                    .unwrap()
                    .iter()
                    .map(|x| json!([x["worker"], x["stage"], x["orders"], f(&x["kg"]), x["wage"]]))
                    .collect(),
            );

            let ks = &data(format!("kos?{q}")).await["laporan"];
            let a = &e[format!("kos{kunci}")];
            cek(
                &format!("kos{kunci}: ringkasan"),
                json!([
                    ks["kamar"],
                    ks["terisi"],
                    ks["diterima"],
                    ks["ditagih"],
                    ks["sisa"],
                    ks["proyeksi_bulanan"]
                ]),
                json!([
                    a["rooms"],
                    a["occupied"],
                    a["received"],
                    a["billed"],
                    a["outstanding"],
                    a["monthly_projection"]
                ]),
            );
            cek(
                &format!("kos{kunci}: per kamar"),
                ks["per_kamar"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| json!([x["kamar"], x["penghuni"], x["dibayar"], x["belum_dibayar"]]))
                    .collect(),
                a["by_room"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| json!([x["room"], x["tenant"], x["paid"], x["unpaid"]]))
                    .collect(),
            );

            let bk = &data(format!("booking?{q}")).await["laporan"];
            let a = &e[format!("booking{kunci}")];
            cek(
                &format!("booking{kunci}: ringkasan"),
                json!([
                    bk["total"],
                    bk["selesai"],
                    bk["batal"],
                    bk["tidak_datang"],
                    bk["pendapatan"],
                    bk["per_jam"]
                ]),
                json!([
                    a["total"],
                    a["done"],
                    a["cancelled"],
                    a["no_show"],
                    a["revenue"],
                    a["by_hour"]
                ]),
            );
            cek(
                &format!("booking{kunci}: per kapster"),
                bk["per_sumber"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| {
                        json!([
                            x["nama"],
                            x["selesai"],
                            x["menit"],
                            x["pendapatan"],
                            x["komisi"]
                        ])
                    })
                    .collect(),
                a["by_resource"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| {
                        json!([
                            x["name"],
                            x["done"],
                            x["minutes"],
                            x["revenue"],
                            x["commission"]
                        ])
                    })
                    .collect(),
            );
            cek(
                &format!("booking{kunci}: per layanan"),
                bk["per_layanan"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| json!([x["nama"], x["selesai"], x["menit"], x["pendapatan"]]))
                    .collect(),
                a["by_service"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| json!([x["name"], x["done"], x["minutes"], x["revenue"]]))
                    .collect(),
            );
        }

        // Dasbor (ringkasan aplikasi): angka, pemasukan per modul, barang terlaris, dan stok menipis. Urutan seri tidak dibandingkan.
        for (kunci, dari, sampai) in [
            ("ringkasan", "2026-12-01", "2026-12-31"),
            ("ringkasan_kosong", "2027-02-01", "2027-02-28"),
        ] {
            let ds = &data(format!("dasbor?dari={dari}&sampai={sampai}")).await["dasbor"];
            let a = &e[kunci];
            cek(
                &format!("{kunci}: angka"),
                json!([
                    ds["pemasukan"],
                    ds["pengeluaran"],
                    ds["bersih"],
                    ds["transaksi"],
                    ds["piutang"],
                    ds["laba_kotor"],
                    ds["laundry_berjalan"],
                    ds["tagihan_sewa_belum"]
                ]),
                json!([
                    a["income"],
                    a["expense"],
                    a["net"],
                    a["tx_count"],
                    a["receivable"],
                    a["gross_profit"],
                    a["laundry_open"],
                    a["unpaid_rent"]
                ]),
            );
            let urut = |mut v: Vec<Value>| {
                v.sort_by_key(|x| x.to_string());
                Value::Array(v)
            };
            cek(
                &format!("{kunci}: per modul"),
                urut(
                    ds["per_modul"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| json!([x["modul"], x["total"]]))
                        .collect(),
                ),
                urut(
                    a["by_module"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| json!([x["module"], x["total"]]))
                        .collect(),
                ),
            );
            cek(
                &format!("{kunci}: terlaris"),
                urut(
                    ds["terlaris"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| json!([x["nama"], x["qty"], x["total"]]))
                        .collect(),
                ),
                urut(
                    a["top_products"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| json!([x["name"], x["qty"], x["total"]]))
                        .collect(),
                ),
            );
            cek(
                &format!("{kunci}: stok menipis"),
                urut(
                    ds["stok_menipis"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| json!([x["nama"], x["stok"], x["min_stok"]]))
                        .collect(),
                ),
                urut(
                    a["low_stock"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| json!([x["name"], x["stock"], x["min_stock"]]))
                        .collect(),
                ),
            );
        }
        // Stok: daftar barang yang dihitung stoknya sama dengan daftar barang aplikasi (stok, batas minimum, menipis).
        let stok = data("stok".into()).await["produk"].clone();
        let mut pusat: Vec<Value> = stok
            .as_array()
            .unwrap()
            .iter()
            .map(|x| json!([x["produk_id"], x["stok"], x["min_stok"], x["menipis"]]))
            .collect();
        let mut app: Vec<Value> = e["produk"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| x["track_stock"] == true)
            .map(|x| {
                json!([
                    x["id"],
                    x["stock"],
                    x["min_stock"],
                    x["stock"].as_i64() <= x["min_stock"].as_i64()
                ])
            })
            .collect();
        pusat.sort_by_key(|v| v.to_string());
        app.sort_by_key(|v| v.to_string());
        cek("stok", Value::Array(pusat), Value::Array(app));
        // Penjualan per hari dan per kantor, serta buku kas, harus berjumlah sama dengan laporan aplikasi.
        let jumlah = |v: &Value, k: &str| -> i64 {
            v.as_array()
                .unwrap()
                .iter()
                .filter_map(|x| x[k].as_i64())
                .sum()
        };
        let r = &e["report"];
        for per in ["hari", "kantor"] {
            let p = data(format!("penjualan?{rentang}&per={per}")).await["baris"].clone();
            cek(
                &format!("penjualan per {per}: jumlah"),
                json!([jumlah(&p, "penjualan"), jumlah(&p, "retur")]),
                json!([r["sales"], r["returns"]]),
            );
        }
        let kas = data(format!("kas?{rentang}")).await;
        let am = &e["report"]["cash_by_method"];
        cek(
            "kas: masuk dan keluar",
            json!([kas["total"]["masuk"], kas["total"]["keluar"]]),
            json!([r["cash_in"], r["cash_out"]]),
        );
        cek(
            "kas: per metode (masuk)",
            Value::Array(
                kas["per_metode"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|x| x["masuk"].as_i64() != Some(0))
                    .map(|x| json!({ "name": x["metode"], "amount": x["masuk"] }))
                    .collect(),
            ),
            am.clone(),
        );

        assert!(
            beda.is_empty(),
            "angka Central berbeda dari aplikasi desktop:\n{}",
            beda.join("\n")
        );

        // Tenant lain tidak melihat satu pun data ini; tanpa sesi ditolak.
        let (_, cookie_b) = tenant(&db, "b@x.id", "B").await;
        for jalur in [
            "laba-rugi",
            "arus-kas",
            "jam-ramai",
            "kategori",
            "kasir",
            "pajak",
            "kerugian",
            "penjualan?per=barang",
            "laundry",
            "kos",
            "booking",
        ] {
            let sambung = if jalur.contains('?') { "&" } else { "?" };
            let url = format!("/api/v1/laporan/{jalur}{sambung}{rentang}");
            let (_, b) = ambil(&db, Some(&cookie_b), &url).await;
            let teks = b.to_string();
            assert!(
                !teks.contains("Sari")
                    && !teks.contains("Minuman")
                    && !teks.contains("BCA")
                    && !teks.contains("Mesin"),
                "{jalur}: {teks}"
            );
            assert_eq!(ambil(&db, None, &url).await.0, StatusCode::UNAUTHORIZED);
        }
        for jalur in ["piutang", "utang-supplier", "saldo-kas"] {
            let (_, b) = ambil(&db, Some(&cookie_b), &format!("/api/v1/laporan/{jalur}")).await;
            assert_eq!(b["data"]["baris"], json!([]), "{jalur}");
        }
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn jenis_usaha_ringkas_laundry_kos_dan_booking(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (_, cookie_b) = tenant(&db, "b@x.id", "B").await;
        baris(
            &db,
            k,
            "laundry_orders",
            "l1",
            json!({ "status": "selesai", "total": 14000, "created_at": "2026-12-05 08:00:00" }),
        )
        .await;
        baris(
            &db,
            k,
            "laundry_orders",
            "l2",
            json!({ "status": "diterima", "total": 7000, "created_at": "2026-12-06 08:00:00" }),
        )
        .await;
        baris(
            &db,
            k,
            "laundry_orders",
            "l3",
            json!({ "status": "selesai", "total": 9999, "created_at": "2026-11-06 08:00:00" }),
        )
        .await;
        baris(
            &db,
            k,
            "rooms",
            "r1",
            json!({ "number": "1", "tenant_id": "c1", "deleted": 0 }),
        )
        .await;
        baris(
            &db,
            k,
            "rooms",
            "r2",
            json!({ "number": "2", "tenant_id": null, "deleted": 0 }),
        )
        .await;
        baris(
            &db,
            k,
            "rooms",
            "r3",
            json!({ "number": "3", "tenant_id": "c2", "deleted": 1 }),
        )
        .await;
        baris(
            &db,
            k,
            "rent_bills",
            "b1",
            json!({ "amount": 500000, "created_at": "2026-12-01 08:00:00" }),
        )
        .await;
        baris(
            &db,
            k,
            "bookings",
            "k1",
            json!({ "status": "selesai", "price": 35000, "start_at": "2026-12-10 09:00" }),
        )
        .await;
        baris(
            &db,
            k,
            "bookings",
            "k2",
            json!({ "status": "batal", "price": 20000, "start_at": "2026-12-11 09:00" }),
        )
        .await;
        let (status, b) = ambil(
            &db,
            Some(&cookie),
            &format!("/api/v1/laporan/jenis-usaha?{RENTANG}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{b}");
        let r = &b["data"]["ringkasan"];
        assert_eq!(
            (
                r["laundry"]["pesanan"].as_i64(),
                r["laundry"]["total"].as_i64()
            ),
            (Some(2), Some(21_000))
        );
        assert_eq!(
            (
                r["kos"]["kamar"].as_i64(),
                r["kos"]["terisi"].as_i64(),
                r["kos"]["total_tagihan"].as_i64()
            ),
            (Some(2), Some(1), Some(500_000))
        );
        assert_eq!(
            (
                r["booking"]["jumlah"].as_i64(),
                r["booking"]["pendapatan"].as_i64()
            ),
            (Some(2), Some(35_000))
        );
        let (_, kosong) = ambil(
            &db,
            Some(&cookie_b),
            &format!("/api/v1/laporan/jenis-usaha?{RENTANG}"),
        )
        .await;
        assert_eq!(kosong["data"]["ringkasan"]["laundry"]["pesanan"], 0);
        assert_eq!(
            ambil(&db, None, &format!("/api/v1/laporan/jenis-usaha?{RENTANG}"))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn pratinjau_superadmin_membaca_ringkasan_tenant(db: PgPool) {
        let (k, owner) = tenant(&db, "a@x.id", "A").await;
        let tid: Uuid = sqlx::query_scalar("SELECT tenant_id FROM kantor WHERE id = $1")
            .bind(k)
            .fetch_one(&db)
            .await
            .unwrap();
        buat_user(&db, "adm@x.id", "superadmin").await;
        let admin = masuk(&db, "adm@x.id").await;
        let hari: String = sqlx::query_scalar(
            "SELECT to_char(now() AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS')",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        tx(&db, k, "t1", ("masuk", "kasir", ""), 12_000, &hari).await;
        let jalur = format!("/api/v1/admin/tenant/{tid}/pratinjau");
        let (status, b) = ambil(&db, Some(&admin), &jalur).await;
        assert_eq!(status, StatusCode::OK, "{b}");
        assert_eq!(b["data"]["total"]["omzet"], 12_000);
        assert_eq!(
            ambil(&db, Some(&owner), &jalur).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            ambil(
                &db,
                Some(&admin),
                &format!("/api/v1/admin/tenant/{}/pratinjau", Uuid::nil())
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn satu_akun_banyak_usaha_laporan_digabung_atau_dipilih(db: PgPool) {
        let (k1, cookie) = tenant(&db, "a@x.id", "A").await;
        let pemilik: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE email = 'a@x.id'")
            .fetch_one(&db)
            .await
            .unwrap();
        let t2 = buat_tenant(&db, "A2", pemilik).await;
        let k2: Uuid = sqlx::query_scalar(
            "INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'Kantor A2') RETURNING id",
        )
        .bind(t2)
        .fetch_one(&db)
        .await
        .unwrap();
        let (k3, _) = tenant(&db, "c@x.id", "C").await; // usaha orang lain
        let t1: Uuid = sqlx::query_scalar("SELECT tenant_id FROM kantor WHERE id = $1")
            .bind(k1)
            .fetch_one(&db)
            .await
            .unwrap();
        let t3: Uuid = sqlx::query_scalar("SELECT tenant_id FROM kantor WHERE id = $1")
            .bind(k3)
            .fetch_one(&db)
            .await
            .unwrap();
        let w = "2026-12-14 09:00:00";
        tx(&db, k1, "a", ("masuk", "kasir", ""), 1_000, w).await;
        tx(&db, k2, "b", ("masuk", "kasir", ""), 20_000, w).await;
        tx(&db, k3, "c", ("masuk", "kasir", ""), 300_000, w).await;
        let omzet = |q: String| {
            let (db, cookie) = (db.clone(), cookie.clone());
            async move {
                let (st, b) = ambil(
                    &db,
                    Some(&cookie),
                    &format!("/api/v1/laporan/ringkasan?{RENTANG}{q}"),
                )
                .await;
                (st, b["data"]["total"]["omzet"].as_i64())
            }
        };
        // Tanpa tenant_id: gabungan semua usaha milik akun, tidak termasuk usaha orang lain.
        assert_eq!(omzet(String::new()).await, (StatusCode::OK, Some(21_000)));
        assert_eq!(
            omzet(format!("&tenant_id={t1}")).await,
            (StatusCode::OK, Some(1_000))
        );
        assert_eq!(
            omzet(format!("&tenant_id={t2}")).await,
            (StatusCode::OK, Some(20_000))
        );
        // Bukan anggota (usaha orang lain atau tidak ada) 404; id rusak 422.
        assert_eq!(
            omzet(format!("&tenant_id={t3}")).await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            omzet("&tenant_id=bukan-uuid".into()).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        // Kantor usaha lain tetap 404 walau akun punya banyak usaha; kantor sendiri dari usaha mana pun boleh.
        assert_eq!(
            omzet(format!("&kantor_id={k3}")).await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            omzet(format!("&kantor_id={k2}")).await,
            (StatusCode::OK, Some(20_000))
        );
        // Daftar kantor memuat nama usaha agar tampilan gabungan bisa membedakan.
        let (_, kantor) = ambil(&db, Some(&cookie), "/api/v1/kantor").await;
        assert_eq!(kantor["data"].as_array().unwrap().len(), 2);
        assert!(kantor["data"][0]["tenant"].is_string());
        // Usaha dinonaktifkan: keluar dari gabungan.
        sqlx::query("UPDATE tenants SET aktif = false WHERE id = $1")
            .bind(t2)
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(omzet(String::new()).await, (StatusCode::OK, Some(1_000)));
        assert_eq!(
            omzet(format!("&tenant_id={t2}")).await.0,
            StatusCode::NOT_FOUND
        );
    }
}
