//! Laporan online per tenant (P7), dihitung dari data terakhir yang sudah tersinkron.
//! Kontrak dan definisi angka: docs/api/laporan.md. Tenant selalu dari sesi, tidak dari parameter.
use axum::{
    extract::{rejection::QueryRejection, FromRequestParts, Query, State},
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
pub struct TenantSesi(Vec<Uuid>);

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
         'kantor_id', k.id, 'nama', k.nama, 'tenant_id', k.tenant_id,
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

// shortcut: 100 barang teratas dan belum dikurangi retur barang; tambah paginasi/retur bila pemilik membutuhkan.
const SQL_PENJUALAN_BARANG: &str = concat!(
    "WITH ", tx_cte!(), ",
     item AS (SELECT i.kantor_id, i.data->>'product_id' AS produk_id, i.data->>'name' AS nama,
                     COALESCE(angka(i.data->>'qty'), 0)::numeric AS qty,
                     COALESCE(angka(i.data->>'qty'), 0)::numeric * COALESCE(angka(i.data->>'price'), 0)::numeric
                       - COALESCE(angka(i.data->>'discount'), 0)::numeric AS omzet,
                     COALESCE(angka(i.data->>'qty'), 0)::numeric * COALESCE(angka(i.data->>'cost'), 0)::numeric AS modal
              FROM data_sinkron i JOIN tx ON tx.kantor_id = i.kantor_id AND tx.row_id = i.data->>'transaction_id'
              WHERE i.tabel = 'sale_items' AND NOT i.dihapus AND tx.modul = 'kasir' AND tx.jenis = 'masuk'
                AND tx.tgl ", rentang!(), "),
     agg AS (SELECT kantor_id, produk_id, max(nama) AS nama, sum(qty) AS qty, sum(omzet) AS omzet, sum(modal) AS modal
             FROM item GROUP BY kantor_id, produk_id ORDER BY sum(omzet) DESC, produk_id LIMIT 100)
     SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'produk_id', produk_id, 'nama', nama,
              'qty', qty, 'omzet', omzet, 'modal', modal, 'laba', omzet - modal) ORDER BY omzet DESC, produk_id), '[]'::json)
     FROM agg"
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
       'per_metode', COALESCE((SELECT json_agg(m ORDER BY m.metode) FROM (
                        SELECT metode, COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0) AS masuk,
                               COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0) AS keluar
                        FROM f GROUP BY metode) m), '[]'::json),
       'periode', COALESCE((SELECT json_agg(p ORDER BY p.periode) FROM (
                        SELECT ", periode!("tgl"), " AS periode, COALESCE(sum(jumlah) FILTER (WHERE jenis = 'masuk'), 0) AS masuk,
                               COALESCE(sum(jumlah) FILTER (WHERE jenis = 'keluar'), 0) AS keluar
                        FROM f GROUP BY 1) p), '[]'::json))"
);

const SQL_STOK: &str = "WITH produk AS (
       SELECT d.kantor_id, d.row_id AS produk_id, d.data->>'name' AS nama, COALESCE(d.data->>'category', '') AS kategori,
              COALESCE(angka(d.data->>'min_stock'), 0) AS min_stok
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'products' AND NOT d.dihapus
         AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true') AND COALESCE(d.data->>'track_stock', '1') NOT IN ('0', 'false')),
     stok AS (
       SELECT m.kantor_id, m.data->>'product_id' AS produk_id, COALESCE(sum(angka(m.data->>'qty')), 0) AS stok
       FROM data_sinkron m JOIN kantor k ON k.id = m.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR m.kantor_id = $2) AND m.tabel = 'stock_moves' AND NOT m.dihapus
       GROUP BY 1, 2),
     hasil AS (
       SELECT p.kantor_id, p.produk_id, p.nama, p.kategori, COALESCE(s.stok, 0) AS stok, p.min_stok,
              COALESCE(s.stok, 0) <= p.min_stok AS menipis
       FROM produk p LEFT JOIN stok s ON s.kantor_id = p.kantor_id AND s.produk_id = p.produk_id
       ORDER BY 7 DESC, p.nama, p.produk_id LIMIT 500)
     SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'produk_id', produk_id, 'nama', nama,
              'kategori', kategori, 'stok', stok, 'min_stok', min_stok, 'menipis', menipis)), '[]'::json) FROM hasil";


// Kategori kas pemilik/pembiayaan: bukan pendapatan dan bukan biaya usaha (sama dengan OWNER_SQL di aplikasi).
macro_rules! non_usaha {
    () => {
        "('Modal','Pinjaman','Saldo awal kas','Saldo utang awal','Prive pemilik','Bayar pinjaman','Pindah kas')"
    };
}

// shortcut: HPP retur dan selisih stok (opname/rusak) belum dihitung; laba bersih di web = perkiraan,
// sama dengan laporan aplikasi bila tidak ada retur barang dan selisih stok pada periode itu.
const SQL_LABA_RUGI: &str = concat!(
    "WITH ", tx_cte!(), ",
     f AS (SELECT * FROM tx WHERE tgl ", rentang!(), "),
     item AS (SELECT COALESCE(angka(i.data->>'qty'), 0)::numeric * COALESCE(angka(i.data->>'cost'), 0)::numeric AS modal
              FROM data_sinkron i JOIN tx ON tx.kantor_id = i.kantor_id AND tx.row_id = i.data->>'transaction_id'
              WHERE i.tabel = 'sale_items' AND NOT i.dihapus AND tx.modul = 'kasir' AND tx.jenis = 'masuk'
                AND tx.tgl ", rentang!(), ")
     SELECT json_build_object(
       'penjualan', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'kasir' AND jenis = 'masuk'),
       'retur', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'kasir' AND jenis = 'keluar'),
       'hpp', (SELECT COALESCE(sum(modal), 0) FROM item),
       'pendapatan_lain', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE jenis = 'masuk'
                           AND modul NOT IN ('kasir', 'saldo', 'umum', 'pembelian')),
       'pembelian', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'pembelian'),
       'biaya', COALESCE((SELECT json_agg(json_build_object('nama', n, 'jumlah', j) ORDER BY j DESC, n) FROM (
                  SELECT CASE WHEN kategori = '' THEN 'Tanpa kategori' ELSE kategori END AS n, sum(jumlah) AS j
                  FROM f WHERE modul = 'umum' AND jenis = 'keluar' AND kategori NOT IN ", non_usaha!(), " GROUP BY 1) b), '[]'::json))"
);

const SQL_TRANSAKSI: &str = concat!(
    "SELECT COALESCE(json_agg(q), '[]'::json) FROM (
       SELECT d.row_id AS id, k.nama AS kantor, d.data->>'created_at' AS waktu, d.data->>'kind' AS jenis,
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
       SELECT d.row_id AS id, k.nama AS kantor, d.data->>'created_at' AS waktu,
              COALESCE(s.data->>'name', 'Tanpa supplier') AS supplier, angka(d.data->>'total') AS total,
              COALESCE(b.n, 0) AS jumlah_barang, COALESCE(d.data->>'note', '') AS catatan
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       LEFT JOIN data_sinkron s ON s.kantor_id = d.kantor_id AND s.tabel = 'suppliers' AND s.row_id = d.data->>'supplier_id'
       LEFT JOIN baris b ON b.kantor_id = d.kantor_id AND b.pid = d.row_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'purchases' AND NOT d.dihapus
         AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "
       ORDER BY d.data->>'created_at' DESC, d.row_id LIMIT 200) q"
);

/// Sisa tagihan belum lunas per pihak (pelanggan atau supplier), dikelompokkan umur 0-30, 31-60, >60 hari.
/// `{pihak}` = tabel dan kolom nama; `{sumber}` = filter transaksi (penjualan berutang atau pembelian berutang).
macro_rules! sisa_tagihan {
    ($tabel:literal, $sumber:literal) => {
        concat!(
            "WITH bayar AS (SELECT p.kantor_id, p.data->>'transaction_id' AS tid, sum(COALESCE(angka(p.data->>'amount'), 0)) AS dibayar
                            FROM data_sinkron p JOIN kantor k ON k.id = p.kantor_id
                            WHERE k.tenant_id = ANY($1::uuid[]) AND p.tabel = 'payments' AND NOT p.dihapus GROUP BY 1, 2),
             t AS (SELECT d.kantor_id, d.row_id, tanggal(left(d.data->>'created_at', 10)) AS tgl, ",
            $sumber,
            " AS pihak, angka(d.data->>'amount') AS jumlah
                   FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                   WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
                     AND COALESCE(d.data->>'voided_at', '') = '' AND COALESCE(d.data->>'paid', '1') IN ('0', 'false')
                     AND angka(d.data->>'amount') IS NOT NULL),
             sisa AS (SELECT t.kantor_id, t.pihak, t.tgl, t.jumlah - COALESCE(b.dibayar, 0) AS sisa
                      FROM t LEFT JOIN bayar b ON b.kantor_id = t.kantor_id AND b.tid = t.row_id WHERE t.pihak IS NOT NULL),
             agg AS (SELECT kantor_id, pihak, sum(sisa) AS total, count(*) AS jumlah, min(tgl) AS tertua,
                            sum(sisa) FILTER (WHERE current_date - tgl <= 30) AS umur_0_30,
                            sum(sisa) FILTER (WHERE current_date - tgl > 30 AND current_date - tgl <= 60) AS umur_31_60,
                            sum(sisa) FILTER (WHERE current_date - tgl > 60) AS umur_60_lebih
                     FROM sisa WHERE sisa > 0 GROUP BY 1, 2)
             SELECT COALESCE(json_agg(json_build_object('kantor_id', a.kantor_id, 'pihak_id', a.pihak,
                      'nama', COALESCE(n.data->>'name', 'Tanpa nama'), 'telepon', COALESCE(n.data->>'phone', ''),
                      'total', a.total, 'jumlah', a.jumlah, 'tertua', a.tertua::text,
                      'umur_0_30', COALESCE(a.umur_0_30, 0), 'umur_31_60', COALESCE(a.umur_31_60, 0),
                      'umur_60_lebih', COALESCE(a.umur_60_lebih, 0)) ORDER BY a.total DESC, a.pihak), '[]'::json)
             FROM agg a LEFT JOIN data_sinkron n ON n.kantor_id = a.kantor_id AND n.tabel = '",
            $tabel,
            "' AND n.row_id = a.pihak"
        )
    };
}

const SQL_PIUTANG: &str = sisa_tagihan!(
    "customers",
    "NULLIF(d.data->>'customer_id', '')"
);
const SQL_UTANG_SUPPLIER: &str = sisa_tagihan!(
    "suppliers",
    "(SELECT COALESCE(NULLIF(pb.data->>'supplier_id', ''), 'tanpa') FROM data_sinkron pb WHERE pb.kantor_id = d.kantor_id AND pb.tabel = 'purchases' AND pb.data->>'transaction_id' = d.row_id LIMIT 1)"
);

// Ringkasan modul selain kasir. Kamar dan status kos adalah posisi saat ini; laundry, tagihan sewa, dan booking menurut rentang tanggal.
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

#[derive(Deserialize)]
struct Param {
    dari: String,
    sampai: String,
    kantor_id: Option<Uuid>,
    kelompok: Option<String>,
    per: Option<String>,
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
async fn pastikan_kantor(db: &PgPool, tenant: &[Uuid], kantor: Option<Uuid>) -> Result<(), ApiError> {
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
        "barang" => SQL_PENJUALAN_BARANG,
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

async fn jenis_usaha(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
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
    let k = Konteks { tenant: tenant.clone(), kantor: None, dari, sampai, kelompok: "bulan".into(), per: "hari".into() };
    let hasil = jalankan(&s.db, SQL_RINGKASAN, &k).await?;
    Ok(ok(json!({ "dari": k.dari, "sampai": k.sampai, "total": hasil["total"], "data_per": data_per(&s.db, &tenant, None).await? })))
}

async fn laba_rugi(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, &tenant, q).await?;
    let h = jalankan4(&s.db, SQL_LABA_RUGI, &k).await?;
    let angka = |nama: &str| h[nama].as_i64().unwrap_or(0);
    let biaya_total: i64 = h["biaya"].as_array().map_or(0, |b| b.iter().filter_map(|x| x["jumlah"].as_i64()).sum());
    let laba_kotor = angka("penjualan") - angka("retur") - angka("hpp");
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai,
        "data_per": data_per(&s.db, &tenant, k.kantor).await?,
        "penjualan": angka("penjualan"), "retur": angka("retur"), "penjualan_bersih": angka("penjualan") - angka("retur"),
        "hpp": angka("hpp"), "laba_kotor": laba_kotor, "pendapatan_lain": angka("pendapatan_lain"),
        "biaya": h["biaya"], "biaya_total": biaya_total, "pembelian": angka("pembelian"),
        "laba_bersih": laba_kotor + angka("pendapatan_lain") - biaya_total,
    })))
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

async fn transaksi(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    daftar_tanggal(s, t, q, SQL_TRANSAKSI, "baris").await
}

async fn pembelian(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    daftar_tanggal(s, t, q, SQL_PEMBELIAN, "baris").await
}

async fn tagihan(s: AppState, tenant: Vec<Uuid>, q: Result<Query<ParamKantor>, QueryRejection>, sql: &'static str) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, &tenant, p.kantor_id).await?;
    let baris: Value = sqlx::query_scalar(sql).bind(&tenant).bind(p.kantor_id).fetch_one(&s.db).await?;
    Ok(ok(json!({ "kantor_id": p.kantor_id, "data_per": data_per(&s.db, &tenant, p.kantor_id).await?, "baris": baris })))
}

async fn piutang(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<ParamKantor>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    tagihan(s, t, q, SQL_PIUTANG).await
}

async fn utang_supplier(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<ParamKantor>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    tagihan(s, t, q, SQL_UTANG_SUPPLIER).await
}

// ---- Laporan lanjutan (P43): padanan laporan desktop yang belum ada di web. ----

/// Arus kas menurut tanggal uang diterima/dibayar; bayar pakai saldo bukan uang masuk baru.
const SQL_ARUS_KAS: &str = concat!(
    "WITH ", tx_cte!(), ",
     u AS (SELECT tx.jenis, tx.modul, tx.kategori, COALESCE(p.data->>'method', '') AS metode,
                  COALESCE(p.data->>'account', '') AS rekening, COALESCE(angka(p.data->>'amount'), 0) AS jumlah
           FROM data_sinkron p JOIN tx ON tx.kantor_id = p.kantor_id AND tx.row_id = p.data->>'transaction_id'
           WHERE p.tabel = 'payments' AND NOT p.dihapus
             AND tanggal(left(p.data->>'created_at', 10)) ", rentang!(), "),
     f AS (SELECT * FROM tx WHERE tgl ", rentang!(), ")
     SELECT json_build_object(
       'masuk', (SELECT COALESCE(sum(jumlah), 0) FROM u WHERE jenis = 'masuk' AND metode <> 'saldo'),
       'keluar', (SELECT COALESCE(sum(jumlah), 0) FROM u WHERE jenis = 'keluar' AND metode <> 'saldo'),
       'per_metode', COALESCE((SELECT json_agg(json_build_object('nama', m, 'jumlah', j) ORDER BY j DESC, m) FROM (
                  SELECT CASE WHEN metode = '' THEN 'Lainnya' ELSE metode END AS m, sum(jumlah) AS j
                  FROM u WHERE jenis = 'masuk' AND metode <> 'saldo' GROUP BY 1) a), '[]'::json),
       'per_rekening', COALESCE((SELECT json_agg(json_build_object('nama', r, 'jumlah', j) ORDER BY j DESC, r) FROM (
                  SELECT rekening AS r, sum(jumlah) AS j FROM u WHERE jenis = 'masuk' AND rekening <> '' GROUP BY 1) a), '[]'::json),
       'modal_masuk', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'umum' AND jenis = 'masuk'
                       AND kategori IN ('Modal', 'Pinjaman', 'Saldo awal kas')),
       'prive_keluar', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'umum' AND jenis = 'keluar'
                        AND kategori IN ('Prive pemilik', 'Bayar pinjaman')),
       'pembelian', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'pembelian'),
       'refund', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'kasir' AND jenis = 'keluar'),
       'isi_saldo', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'saldo' AND jenis = 'masuk'),
       'bayar_saldo', (SELECT COALESCE(sum(jumlah), 0) FROM u WHERE jenis = 'masuk' AND metode = 'saldo'))"
);

/// Penjualan dan pemasukan usaha (tanpa uang pemilik) per hari dan per jam untuk menentukan jam ramai.
const SQL_JAM_RAMAI: &str = concat!(
    "WITH ", tx_cte!(), ",
     f AS (SELECT * FROM tx WHERE jenis = 'masuk' AND modul <> 'saldo' AND kategori NOT IN ", non_usaha!(), " AND tgl ", rentang!(), ")
     SELECT json_build_object(
       'per_jam', (SELECT json_agg(json_build_object('jam', h, 'jumlah', COALESCE((SELECT sum(jumlah) FROM f WHERE jam = h), 0),
                   'transaksi', (SELECT count(*) FROM f WHERE jam = h)) ORDER BY h) FROM generate_series(0, 23) h),
       'per_hari', COALESCE((SELECT json_agg(json_build_object('tanggal', tgl::text, 'jumlah', j) ORDER BY tgl)
                   FROM (SELECT tgl, sum(jumlah) AS j FROM f GROUP BY tgl) x), '[]'::json))"
);

/// Penjualan kasir per kategori barang, retur dikurangkan (qty × faktor satuan, seperti laporan desktop).
const SQL_KATEGORI: &str = concat!(
    "WITH ", tx_cte!(), ",
     brs AS (
       SELECT i.kantor_id, i.data->>'product_id' AS pid,
              COALESCE(angka(i.data->>'qty'), 0) * COALESCE(NULLIF(angka(i.data->>'factor'), 0), 1) AS qty,
              COALESCE(angka(i.data->>'qty'), 0) * COALESCE(angka(i.data->>'price'), 0) - COALESCE(angka(i.data->>'discount'), 0) AS omzet,
              COALESCE(angka(i.data->>'qty'), 0) * COALESCE(angka(i.data->>'cost'), 0) AS modal
       FROM data_sinkron i JOIN tx ON tx.kantor_id = i.kantor_id AND tx.row_id = i.data->>'transaction_id'
       WHERE i.tabel = 'sale_items' AND NOT i.dihapus AND tx.tgl ", rentang!(), "
       UNION ALL
       SELECT r.kantor_id, r.data->>'product_id',
              -COALESCE(angka(r.data->>'qty'), 0) * COALESCE(NULLIF(angka(si.data->>'factor'), 0), 1),
              -COALESCE(angka(r.data->>'amount'), 0),
              -COALESCE(angka(r.data->>'qty'), 0) * COALESCE(angka(si.data->>'cost'), 0)
       FROM data_sinkron r JOIN tx ON tx.kantor_id = r.kantor_id AND tx.row_id = r.data->>'transaction_id'
       JOIN data_sinkron si ON si.kantor_id = r.kantor_id AND si.tabel = 'sale_items' AND si.row_id = r.data->>'sale_item_id'
       WHERE r.tabel = 'return_items' AND NOT r.dihapus AND tx.tgl ", rentang!(), ")
     SELECT COALESCE(json_agg(json_build_object('kategori', kat, 'qty', q, 'omzet', o, 'modal', m, 'laba', o - m) ORDER BY o DESC, kat), '[]'::json)
     FROM (SELECT COALESCE(NULLIF(p.data->>'category', ''), 'Tanpa kategori') AS kat, sum(b.qty) AS q, sum(b.omzet) AS o, sum(b.modal) AS m
           FROM brs b LEFT JOIN data_sinkron p ON p.kantor_id = b.kantor_id AND p.tabel = 'products' AND p.row_id = b.pid
           GROUP BY 1) z"
);

/// Penjualan per kasir (nota batal dihitung terpisah) dan riwayat shift beserta selisih uang laci.
const SQL_KASIR: &str = concat!(
    "WITH t AS (
       SELECT d.kantor_id, d.row_id, d.data->>'user_id' AS uid, angka(d.data->>'amount') AS jumlah,
              COALESCE(d.data->>'voided_at', '') <> '' AS batal
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
         AND d.data->>'module' = 'kasir' AND d.data->>'kind' = 'masuk' AND angka(d.data->>'amount') IS NOT NULL
         AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "),
     nama AS (SELECT kantor_id, row_id, data->>'name' AS nm FROM data_sinkron WHERE tabel = 'users' AND NOT dihapus),
     metode AS (SELECT t.uid, COALESCE(p.data->>'method', '') AS m, sum(COALESCE(angka(p.data->>'amount'), 0)) AS j
                 FROM t JOIN data_sinkron p ON p.kantor_id = t.kantor_id AND p.tabel = 'payments' AND NOT p.dihapus
                      AND p.data->>'transaction_id' = t.row_id
                 WHERE NOT t.batal GROUP BY 1, 2)
     SELECT json_build_object(
       'kasir', COALESCE((SELECT json_agg(json_build_object('user_id', uid, 'nama', nm, 'transaksi', n, 'penjualan', j, 'batal', b,
                    'per_metode', COALESCE((SELECT json_agg(json_build_object('nama', m, 'jumlah', metode.j) ORDER BY metode.j DESC, m)
                                            FROM metode WHERE metode.uid IS NOT DISTINCT FROM g.uid), '[]'::json)) ORDER BY j DESC, nm)
                  FROM (SELECT t.uid, COALESCE(max(n.nm), '(tanpa login)') AS nm, count(*) FILTER (WHERE NOT t.batal) AS n,
                               COALESCE(sum(t.jumlah) FILTER (WHERE NOT t.batal), 0) AS j, count(*) FILTER (WHERE t.batal) AS b
                        FROM t LEFT JOIN nama n ON n.kantor_id = t.kantor_id AND n.row_id = t.uid GROUP BY t.uid) g), '[]'::json),
       'shift', COALESCE((SELECT json_agg(json_build_object('id', s.row_id, 'kantor', k.nama, 'kasir', COALESCE(n.nm, '(tanpa login)'),
                    'dibuka', s.data->>'opened_at', 'ditutup', NULLIF(s.data->>'closed_at', ''),
                    'modal_awal', angka(s.data->>'opening_cash'), 'seharusnya', angka(s.data->>'expected_cash'),
                    'dihitung', angka(s.data->>'counted_cash'),
                    'selisih', angka(s.data->>'counted_cash') - angka(s.data->>'expected_cash'),
                    'catatan', COALESCE(s.data->>'note', '')) ORDER BY s.data->>'opened_at' DESC)
                  FROM data_sinkron s JOIN kantor k ON k.id = s.kantor_id
                  LEFT JOIN nama n ON n.kantor_id = s.kantor_id AND n.row_id = s.data->>'user_id'
                  WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR s.kantor_id = $2) AND s.tabel = 'shifts' AND NOT s.dihapus
                    AND tanggal(left(s.data->>'opened_at', 10)) ", rentang!(), "), '[]'::json))"
);

/// PPN dan pembulatan penjualan kasir: per hari bila rentang paling lama 31 hari, selain itu per bulan.
const SQL_PAJAK: &str = concat!(
    "WITH ", tx_cte!(), ",
     p AS (SELECT tx.tgl, tx.jumlah, COALESCE(angka(d.data->>'tax'), 0) AS ppn, COALESCE(angka(d.data->>'rounding'), 0) AS bulat
           FROM tx JOIN data_sinkron d ON d.kantor_id = tx.kantor_id AND d.tabel = 'transactions' AND d.row_id = tx.row_id
           WHERE tx.modul = 'kasir' AND tx.jenis = 'masuk' AND tx.tgl ", rentang!(), ")
     SELECT COALESCE(json_agg(json_build_object('periode', per, 'penjualan', pj, 'ppn', ppn, 'pembulatan', bl, 'dpp', pj - ppn - bl) ORDER BY per), '[]'::json)
     FROM (SELECT CASE WHEN $4::text::date - $3::text::date <= 31 THEN to_char(tgl, 'YYYY-MM-DD') ELSE to_char(tgl, 'YYYY-MM') END AS per,
                  sum(jumlah) AS pj, sum(ppn) AS ppn, sum(bulat) AS bl FROM p GROUP BY 1) z"
);

/// Barang keluar (rusak/hilang/kedaluwarsa) dan selisih stok opname bernilai modal saat ini, serta riwayat opname.
const SQL_KERUGIAN: &str = concat!(
    "WITH m AS (
       SELECT d.kantor_id, d.row_id, COALESCE(p.data->>'name', '(barang dihapus)') AS produk, d.data->>'kind' AS jenis,
              COALESCE(d.data->>'note', '') AS catatan, COALESCE(angka(d.data->>'qty'), 0) AS qty,
              COALESCE(angka(d.data->>'qty'), 0) * COALESCE(angka(p.data->>'cost'), 0) AS nilai, d.data->>'created_at' AS waktu
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       LEFT JOIN data_sinkron p ON p.kantor_id = d.kantor_id AND p.tabel = 'products' AND p.row_id = d.data->>'product_id'
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'stock_moves' AND NOT d.dihapus
         AND d.data->>'kind' IN ('keluar', 'opname') AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "),
     o AS (
       SELECT d.row_id, k.nama AS kantor, d.data->>'created_at' AS waktu, COALESCE(u.data->>'name', '') AS pengguna,
              COALESCE(d.data->>'note', '') AS catatan, count(i.row_id) AS dicacah,
              count(i.row_id) FILTER (WHERE angka(i.data->>'counted_qty') IS DISTINCT FROM angka(i.data->>'system_qty')) AS berubah,
              COALESCE(sum(angka(i.data->>'counted_qty') - angka(i.data->>'system_qty')), 0) AS selisih_qty,
              COALESCE(sum((angka(i.data->>'counted_qty') - angka(i.data->>'system_qty')) * COALESCE(angka(p.data->>'cost'), 0)), 0) AS selisih_nilai
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       LEFT JOIN data_sinkron u ON u.kantor_id = d.kantor_id AND u.tabel = 'users' AND u.row_id = d.data->>'user_id'
       JOIN data_sinkron i ON i.kantor_id = d.kantor_id AND i.tabel = 'opname_items' AND NOT i.dihapus AND i.data->>'opname_id' = d.row_id
       LEFT JOIN data_sinkron p ON p.kantor_id = d.kantor_id AND p.tabel = 'products' AND p.row_id = i.data->>'product_id'
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'stock_opnames' AND NOT d.dihapus
         AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "
       GROUP BY d.kantor_id, d.row_id, k.nama, d.data, u.data)
     SELECT json_build_object(
       'rugi', COALESCE((SELECT -sum(nilai) FROM m WHERE nilai < 0), 0),
       'kelebihan', COALESCE((SELECT sum(nilai) FROM m WHERE nilai > 0), 0),
       'rincian', COALESCE((SELECT json_agg(json_build_object('produk', produk, 'jenis', jenis, 'catatan', catatan, 'qty', qty,
                    'nilai', nilai, 'waktu', waktu) ORDER BY waktu DESC, row_id) FROM (SELECT * FROM m ORDER BY waktu DESC, row_id LIMIT 200) l), '[]'::json),
       'opname', COALESCE((SELECT json_agg(json_build_object('id', row_id, 'kantor', kantor, 'waktu', waktu, 'pengguna', pengguna,
                    'catatan', catatan, 'dicacah', dicacah, 'berubah', berubah, 'selisih_qty', selisih_qty,
                    'selisih_nilai', selisih_nilai) ORDER BY waktu DESC, row_id) FROM o), '[]'::json))"
);

macro_rules! laporan_lanjutan {
    ($($nama:ident => ($sql:ident, $kunci:literal)),* $(,)?) => {
        $(async fn $nama(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
            daftar_tanggal(s, t, q, $sql, $kunci).await
        })*
    };
}
laporan_lanjutan! {
    arus_kas => (SQL_ARUS_KAS, "arus"),
    jam_ramai => (SQL_JAM_RAMAI, "jam"),
    per_kategori => (SQL_KATEGORI, "baris"),
    per_kasir => (SQL_KASIR, "kasir"),
    pajak => (SQL_PAJAK, "baris"),
    kerugian => (SQL_KERUGIAN, "kerugian"),
}


pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/kantor", get(daftar_kantor))
        .route("/laporan/ringkasan", get(ringkasan))
        .route("/laporan/penjualan", get(penjualan))
        .route("/laporan/kas", get(kas))
        .route("/laporan/stok", get(stok))
        .route("/admin/tenant/{id}/pratinjau", get(pratinjau))
        .route("/laporan/jenis-usaha", get(jenis_usaha))
        .route("/laporan/laba-rugi", get(laba_rugi))
        .route("/laporan/arus-kas", get(arus_kas))
        .route("/laporan/jam-ramai", get(jam_ramai))
        .route("/laporan/kategori", get(per_kategori))
        .route("/laporan/kasir", get(per_kasir))
        .route("/laporan/pajak", get(pajak))
        .route("/laporan/kerugian", get(kerugian))
        .route("/laporan/transaksi", get(transaksi))
        .route("/laporan/pembelian", get(pembelian))
        .route("/laporan/piutang", get(piutang))
        .route("/laporan/utang-supplier", get(utang_supplier))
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
    async fn penjualan_per_hari_barang_dan_kantor(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        isi_contoh(&db, k).await;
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
            json!([{ "metode": "qris", "masuk": 3000, "keluar": 0 }, { "metode": "tunai", "masuk": 110_000, "keluar": 3500 }])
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
        baris(&db, k, "customers", "c1", json!({ "name": "Bu Ani", "phone": "0811" })).await;
        bayar(&db, k, "y1", "t7", "tunai", 3_000, w).await;
        // Utang supplier: pembelian 7.000 belum lunas, dibayar 2.000.
        baris(&db, k, "transactions", "t8", json!({ "kind": "keluar", "module": "pembelian", "category": "", "amount": 7000, "paid": 0, "created_at": "2026-12-02 08:00:00", "voided_at": null })).await;
        baris(&db, k, "purchases", "pb1", json!({ "supplier_id": "s1", "total": 7000, "transaction_id": "t8", "created_at": "2026-12-02 08:00:00" })).await;
        baris(&db, k, "suppliers", "s1", json!({ "name": "CV Sumber", "phone": "0822" })).await;
        baris(&db, k, "purchase_items", "pi1", json!({ "purchase_id": "pb1", "product_id": "p", "qty": 1, "cost": 7000 })).await;
        bayar(&db, k, "y2", "t8", "tunai", 2_000, w).await;

        let ambil_data = |cookie: String, jalur: String| {
            let db = db.clone();
            async move { ambil(&db, Some(&cookie), &format!("/api/v1/laporan/{jalur}")).await }
        };
        let (status, lr) = ambil_data(cookie.clone(), format!("laba-rugi?{RENTANG}")).await;
        assert_eq!(status, StatusCode::OK, "{lr}");
        let d = &lr["data"];
        assert_eq!(
            (d["penjualan"].as_i64(), d["retur"].as_i64(), d["hpp"].as_i64(), d["laba_kotor"].as_i64()),
            (Some(18_000), Some(1_500), Some(6_000), Some(10_500))
        );
        assert_eq!((d["pendapatan_lain"].as_i64(), d["biaya_total"].as_i64(), d["pembelian"].as_i64()), (Some(4_000), Some(2_000), Some(10_000)));
        assert_eq!(d["laba_bersih"], 12_500);
        assert_eq!(d["biaya"], json!([{ "nama": "Listrik", "jumlah": 2000 }]));

        let (_, trx) = ambil_data(cookie.clone(), format!("transaksi?{RENTANG}")).await;
        assert_eq!(trx["data"]["baris"].as_array().unwrap().len(), 8);
        let (_, pem) = ambil_data(cookie.clone(), format!("pembelian?{RENTANG}")).await;
        assert_eq!(pem["data"]["baris"][0]["supplier"], "CV Sumber");
        assert_eq!(pem["data"]["baris"][0]["jumlah_barang"], 1);
        let (_, pi) = ambil_data(cookie.clone(), "piutang".into()).await;
        assert_eq!((pi["data"]["baris"][0]["nama"].as_str(), pi["data"]["baris"][0]["total"].as_i64()), (Some("Bu Ani"), Some(5_000)));
        let (_, ut) = ambil_data(cookie.clone(), "utang-supplier".into()).await;
        assert_eq!((ut["data"]["baris"][0]["nama"].as_str(), ut["data"]["baris"][0]["total"].as_i64()), (Some("CV Sumber"), Some(5_000)));
        // Tenant lain tidak melihat data ini; tanpa sesi ditolak.
        for jalur in [format!("laba-rugi?{RENTANG}"), format!("transaksi?{RENTANG}"), "piutang".into(), "utang-supplier".into()] {
            let (_, b) = ambil_data(cookie_b.clone(), jalur.clone()).await;
            assert!(b["data"]["baris"].as_array().is_none_or(|x| x.is_empty()) && b["data"]["penjualan"].as_i64().unwrap_or(0) == 0, "{jalur}: {b}");
            assert_eq!(ambil(&db, None, &format!("/api/v1/laporan/{jalur}")).await.0, StatusCode::UNAUTHORIZED);
        }
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn laporan_lanjutan_arus_kas_jam_kategori_kasir_pajak_dan_kerugian(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (kb, cookie_b) = tenant(&db, "b@x.id", "B").await;
        let w = "2026-12-14 09:30:00";
        baris(&db, k, "users", "u1", json!({ "name": "Sari" })).await;
        baris(&db, k, "products", "p1", json!({ "name": "Kopi", "category": "Minuman", "cost": 3000 })).await;
        baris(&db, k, "transactions", "t1", json!({ "kind": "masuk", "module": "kasir", "category": "", "amount": 10000, "tax": 1000, "rounding": 0, "user_id": "u1", "created_at": w, "voided_at": null })).await;
        baris(&db, k, "sale_items", "i1", json!({ "transaction_id": "t1", "product_id": "p1", "qty": 2, "price": 5000, "cost": 3000, "discount": 0, "factor": 1 })).await;
        bayar(&db, k, "y1", "t1", "tunai", 6_000, w).await;
        baris(&db, k, "payments", "y2", json!({ "transaction_id": "t1", "method": "qris", "amount": 4000, "account": "BCA", "created_at": w })).await;
        baris(&db, k, "transactions", "t1b", json!({ "kind": "masuk", "module": "kasir", "category": "", "amount": 700, "user_id": "u1", "created_at": w, "voided_at": "2026-12-14 10:00:00" })).await;
        tx(&db, k, "t2", ("keluar", "kasir", ""), 1_500, w).await;
        baris(&db, k, "return_items", "r1", json!({ "transaction_id": "t2", "sale_item_id": "i1", "product_id": "p1", "qty": 1, "amount": 1500 })).await;
        bayar(&db, k, "y3", "t2", "tunai", 1_500, w).await;
        tx(&db, k, "t3", ("masuk", "umum", "Modal"), 5_000, w).await;
        bayar(&db, k, "y4", "t3", "tunai", 5_000, w).await;
        tx(&db, k, "t4", ("keluar", "umum", "Prive pemilik"), 500, w).await;
        bayar(&db, k, "y5", "t4", "tunai", 500, w).await;
        baris(&db, k, "stock_moves", "m1", json!({ "product_id": "p1", "kind": "keluar", "qty": -2, "note": "rusak", "created_at": w })).await;
        baris(&db, k, "stock_opnames", "o1", json!({ "user_id": "u1", "note": "akhir bulan", "created_at": w })).await;
        baris(&db, k, "opname_items", "oi1", json!({ "opname_id": "o1", "product_id": "p1", "system_qty": 5, "counted_qty": 4 })).await;
        baris(&db, k, "shifts", "s1", json!({ "user_id": "u1", "opened_at": w, "closed_at": "2026-12-14 17:00:00", "opening_cash": 100000, "expected_cash": 150000, "counted_cash": 149000, "note": "" })).await;
        // Data tenant lain tidak boleh ikut.
        baris(&db, kb, "transactions", "x1", json!({ "kind": "masuk", "module": "kasir", "category": "", "amount": 99999, "created_at": w, "voided_at": null })).await;

        let ambil_data = |cookie: String, jalur: &str| {
            let db = db.clone();
            let jalur = format!("/api/v1/laporan/{jalur}?{RENTANG}");
            async move { ambil(&db, Some(&cookie), &jalur).await }
        };
        let (st, kas) = ambil_data(cookie.clone(), "arus-kas").await;
        assert_eq!(st, StatusCode::OK, "{kas}");
        let a = &kas["data"]["arus"];
        assert_eq!((a["masuk"].as_i64(), a["keluar"].as_i64()), (Some(15_000), Some(2_000)));
        assert_eq!((a["modal_masuk"].as_i64(), a["prive_keluar"].as_i64(), a["refund"].as_i64()), (Some(5_000), Some(500), Some(1_500)));
        assert_eq!(a["per_metode"], json!([{ "nama": "tunai", "jumlah": 11000 }, { "nama": "qris", "jumlah": 4000 }]));
        assert_eq!(a["per_rekening"], json!([{ "nama": "BCA", "jumlah": 4000 }]));

        let (_, jam) = ambil_data(cookie.clone(), "jam-ramai").await;
        assert_eq!(jam["data"]["jam"]["per_jam"].as_array().unwrap().len(), 24);
        assert_eq!(jam["data"]["jam"]["per_jam"][9]["jumlah"], 10_000);
        assert_eq!(jam["data"]["jam"]["per_hari"], json!([{ "tanggal": "2026-12-14", "jumlah": 10000 }]));

        let (_, kat) = ambil_data(cookie.clone(), "kategori").await;
        assert_eq!(kat["data"]["baris"], json!([{ "kategori": "Minuman", "qty": 1, "omzet": 8500, "modal": 3000, "laba": 5500 }]));

        let (_, ksr) = ambil_data(cookie.clone(), "kasir").await;
        let kasir = &ksr["data"]["kasir"]["kasir"][0];
        assert_eq!((kasir["nama"].as_str(), kasir["transaksi"].as_i64(), kasir["penjualan"].as_i64(), kasir["batal"].as_i64()), (Some("Sari"), Some(1), Some(10_000), Some(1)));
        assert_eq!(kasir["per_metode"], json!([{ "nama": "tunai", "jumlah": 6000 }, { "nama": "qris", "jumlah": 4000 }]));
        assert_eq!(ksr["data"]["kasir"]["shift"][0]["selisih"], -1_000);

        let (_, pjk) = ambil_data(cookie.clone(), "pajak").await;
        assert_eq!(pjk["data"]["baris"], json!([{ "periode": "2026-12-14", "penjualan": 10000, "ppn": 1000, "pembulatan": 0, "dpp": 9000 }]));

        let (_, rgi) = ambil_data(cookie.clone(), "kerugian").await;
        let r = &rgi["data"]["kerugian"];
        assert_eq!((r["rugi"].as_i64(), r["rincian"][0]["nilai"].as_i64()), (Some(6_000), Some(-6_000)));
        assert_eq!((r["opname"][0]["selisih_qty"].as_i64(), r["opname"][0]["selisih_nilai"].as_i64(), r["opname"][0]["pengguna"].as_str()), (Some(-1), Some(-3_000), Some("Sari")));

        for jalur in ["arus-kas", "jam-ramai", "kategori", "kasir", "pajak", "kerugian"] {
            let (_, b) = ambil_data(cookie_b.clone(), jalur).await;
            assert!(!b.to_string().contains("Sari") && !b.to_string().contains("Minuman") && !b.to_string().contains("BCA"), "{jalur}: {b}");
            assert_eq!(ambil(&db, None, &format!("/api/v1/laporan/{jalur}?{RENTANG}")).await.0, StatusCode::UNAUTHORIZED);
        }
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn jenis_usaha_ringkas_laundry_kos_dan_booking(db: PgPool) {
        let (k, cookie) = tenant(&db, "a@x.id", "A").await;
        let (_, cookie_b) = tenant(&db, "b@x.id", "B").await;
        baris(&db, k, "laundry_orders", "l1", json!({ "status": "selesai", "total": 14000, "created_at": "2026-12-05 08:00:00" })).await;
        baris(&db, k, "laundry_orders", "l2", json!({ "status": "diterima", "total": 7000, "created_at": "2026-12-06 08:00:00" })).await;
        baris(&db, k, "laundry_orders", "l3", json!({ "status": "selesai", "total": 9999, "created_at": "2026-11-06 08:00:00" })).await;
        baris(&db, k, "rooms", "r1", json!({ "number": "1", "tenant_id": "c1", "deleted": 0 })).await;
        baris(&db, k, "rooms", "r2", json!({ "number": "2", "tenant_id": null, "deleted": 0 })).await;
        baris(&db, k, "rooms", "r3", json!({ "number": "3", "tenant_id": "c2", "deleted": 1 })).await;
        baris(&db, k, "rent_bills", "b1", json!({ "amount": 500000, "created_at": "2026-12-01 08:00:00" })).await;
        baris(&db, k, "bookings", "k1", json!({ "status": "selesai", "price": 35000, "start_at": "2026-12-10 09:00" })).await;
        baris(&db, k, "bookings", "k2", json!({ "status": "batal", "price": 20000, "start_at": "2026-12-11 09:00" })).await;
        let (status, b) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/jenis-usaha?{RENTANG}")).await;
        assert_eq!(status, StatusCode::OK, "{b}");
        let r = &b["data"]["ringkasan"];
        assert_eq!((r["laundry"]["pesanan"].as_i64(), r["laundry"]["total"].as_i64()), (Some(2), Some(21_000)));
        assert_eq!((r["kos"]["kamar"].as_i64(), r["kos"]["terisi"].as_i64(), r["kos"]["total_tagihan"].as_i64()), (Some(2), Some(1), Some(500_000)));
        assert_eq!((r["booking"]["jumlah"].as_i64(), r["booking"]["pendapatan"].as_i64()), (Some(2), Some(35_000)));
        let (_, kosong) = ambil(&db, Some(&cookie_b), &format!("/api/v1/laporan/jenis-usaha?{RENTANG}")).await;
        assert_eq!(kosong["data"]["ringkasan"]["laundry"]["pesanan"], 0);
        assert_eq!(ambil(&db, None, &format!("/api/v1/laporan/jenis-usaha?{RENTANG}")).await.0, StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn pratinjau_superadmin_membaca_ringkasan_tenant(db: PgPool) {
        let (k, owner) = tenant(&db, "a@x.id", "A").await;
        let tid: Uuid = sqlx::query_scalar("SELECT tenant_id FROM kantor WHERE id = $1").bind(k).fetch_one(&db).await.unwrap();
        buat_user(&db, "adm@x.id", "superadmin").await;
        let admin = masuk(&db, "adm@x.id").await;
        let hari: String = sqlx::query_scalar("SELECT to_char(now() AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS')").fetch_one(&db).await.unwrap();
        tx(&db, k, "t1", ("masuk", "kasir", ""), 12_000, &hari).await;
        let jalur = format!("/api/v1/admin/tenant/{tid}/pratinjau");
        let (status, b) = ambil(&db, Some(&admin), &jalur).await;
        assert_eq!(status, StatusCode::OK, "{b}");
        assert_eq!(b["data"]["total"]["omzet"], 12_000);
        assert_eq!(ambil(&db, Some(&owner), &jalur).await.0, StatusCode::FORBIDDEN);
        assert_eq!(ambil(&db, Some(&admin), &format!("/api/v1/admin/tenant/{}/pratinjau", Uuid::nil())).await.0, StatusCode::NOT_FOUND);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn satu_akun_banyak_usaha_laporan_digabung_atau_dipilih(db: PgPool) {
        let (k1, cookie) = tenant(&db, "a@x.id", "A").await;
        let pemilik: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE email = 'a@x.id'").fetch_one(&db).await.unwrap();
        let t2 = buat_tenant(&db, "A2", pemilik).await;
        let k2: Uuid = sqlx::query_scalar("INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'Kantor A2') RETURNING id").bind(t2).fetch_one(&db).await.unwrap();
        let (k3, _) = tenant(&db, "c@x.id", "C").await; // usaha orang lain
        let t1: Uuid = sqlx::query_scalar("SELECT tenant_id FROM kantor WHERE id = $1").bind(k1).fetch_one(&db).await.unwrap();
        let t3: Uuid = sqlx::query_scalar("SELECT tenant_id FROM kantor WHERE id = $1").bind(k3).fetch_one(&db).await.unwrap();
        let w = "2026-12-14 09:00:00";
        tx(&db, k1, "a", ("masuk", "kasir", ""), 1_000, w).await;
        tx(&db, k2, "b", ("masuk", "kasir", ""), 20_000, w).await;
        tx(&db, k3, "c", ("masuk", "kasir", ""), 300_000, w).await;
        let omzet = |q: String| {
            let (db, cookie) = (db.clone(), cookie.clone());
            async move {
                let (st, b) = ambil(&db, Some(&cookie), &format!("/api/v1/laporan/ringkasan?{RENTANG}{q}")).await;
                (st, b["data"]["total"]["omzet"].as_i64())
            }
        };
        // Tanpa tenant_id: gabungan semua usaha milik akun, tidak termasuk usaha orang lain.
        assert_eq!(omzet(String::new()).await, (StatusCode::OK, Some(21_000)));
        assert_eq!(omzet(format!("&tenant_id={t1}")).await, (StatusCode::OK, Some(1_000)));
        assert_eq!(omzet(format!("&tenant_id={t2}")).await, (StatusCode::OK, Some(20_000)));
        // Bukan anggota (usaha orang lain atau tidak ada) 404; id rusak 422.
        assert_eq!(omzet(format!("&tenant_id={t3}")).await.0, StatusCode::NOT_FOUND);
        assert_eq!(omzet("&tenant_id=bukan-uuid".into()).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        // Kantor usaha lain tetap 404 walau akun punya banyak usaha; kantor sendiri dari usaha mana pun boleh.
        assert_eq!(omzet(format!("&kantor_id={k3}")).await.0, StatusCode::NOT_FOUND);
        assert_eq!(omzet(format!("&kantor_id={k2}")).await, (StatusCode::OK, Some(20_000)));
        // Daftar kantor memuat nama usaha agar tampilan gabungan bisa membedakan.
        let (_, kantor) = ambil(&db, Some(&cookie), "/api/v1/kantor").await;
        assert_eq!(kantor["data"].as_array().unwrap().len(), 2);
        assert!(kantor["data"][0]["tenant"].is_string());
        // Usaha dinonaktifkan: keluar dari gabungan.
        sqlx::query("UPDATE tenants SET aktif = false WHERE id = $1").bind(t2).execute(&db).await.unwrap();
        assert_eq!(omzet(String::new()).await, (StatusCode::OK, Some(1_000)));
        assert_eq!(omzet(format!("&tenant_id={t2}")).await.0, StatusCode::NOT_FOUND);
    }
}
