//! Laporan keuangan yang angkanya harus sama dengan laporan desktop UsahaKu (crates/core/src/report.rs,
//! books.rs, shift.rs, inventory.rs). Tiap SQL di sini menerjemahkan SQL aplikasi ke Postgres di atas
//! `data_sinkron`; tes golden (`tests/golden/paritas.json`) membandingkan hasilnya dengan kode aplikasi.
use axum::{
    extract::{rejection::QueryRejection, Query, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::{
    daftar_tanggal, data_per, jalankan4, konteks, pastikan_kantor, tanggal as baca_tanggal, Param,
    TenantSesi,
};
use crate::{
    api::{ok, ApiError, PERMINTAAN_SALAH},
    AppState,
};

// Baris berjenis (modul → nama pos) untuk "pendapatan lain" menurut urutan laporan aplikasi.
const SQL_LABA_RUGI: &str = concat!(
    "WITH ", tx_cte!(), ",
     f AS (SELECT * FROM tx WHERE tgl ", rentang!(), "),
     item AS (SELECT COALESCE(angka(i.data->>'qty'), 0) * COALESCE(angka(i.data->>'cost'), 0) AS modal
              FROM data_sinkron i JOIN f ON f.kantor_id = i.kantor_id AND f.row_id = i.data->>'transaction_id'
              WHERE i.tabel = 'sale_items' AND NOT i.dihapus),
     retur AS (SELECT COALESCE(angka(r.data->>'qty'), 0) * COALESCE(angka(si.data->>'cost'), 0) AS modal
               FROM data_sinkron r JOIN f ON f.kantor_id = r.kantor_id AND f.row_id = r.data->>'transaction_id'
               JOIN data_sinkron si ON si.kantor_id = r.kantor_id AND si.tabel = 'sale_items' AND si.row_id = r.data->>'sale_item_id'
               WHERE r.tabel = 'return_items' AND NOT r.dihapus),
     lain AS (SELECT v.urut, v.nama, sum(f.jumlah) AS jumlah
              FROM (VALUES (1, 'paket', 'Paket & member'), (2, 'laundry', 'Laundry'), (3, 'kos', 'Sewa kos'),
                           (4, 'booking', 'Booking'), (5, 'umum', 'Pemasukan lain')) v(urut, modul, nama)
              JOIN f ON f.modul = v.modul AND f.jenis = 'masuk' AND f.kategori NOT IN ", non_usaha!(), "
              GROUP BY v.urut, v.nama HAVING sum(f.jumlah) <> 0),
     rugi AS (SELECT COALESCE(angka(m.data->>'qty'), 0) * COALESCE(angka(p.data->>'cost'), 0) AS nilai
              FROM data_sinkron m JOIN kantor k ON k.id = m.kantor_id
              JOIN data_sinkron p ON p.kantor_id = m.kantor_id AND p.tabel = 'products' AND p.row_id = m.data->>'product_id'
              WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR m.kantor_id = $2) AND m.tabel = 'stock_moves' AND NOT m.dihapus
                AND m.data->>'kind' IN ('keluar', 'opname') AND tanggal(left(m.data->>'created_at', 10)) ", rentang!(), "),
     aset AS (SELECT angka(a.data->>'cost') - COALESCE(angka(a.data->>'salvage'), 0) AS nilai,
                     tanggal(a.data->>'bought') AS beli, angka(a.data->>'life_months') AS bulan
              FROM data_sinkron a JOIN kantor k ON k.id = a.kantor_id
              WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR a.kantor_id = $2) AND a.tabel = 'assets' AND NOT a.dihapus
                AND COALESCE(a.data->>'deleted', '0') NOT IN ('1', 'true') AND angka(a.data->>'life_months') > 0
                AND tanggal(a.data->>'bought') IS NOT NULL),
     -- Akhir umur aset menurut aturan bulan SQLite (tanggal 31 + 1 bulan jatuh ke awal bulan berikutnya).
     aset2 AS (SELECT nilai, beli,
                      (date_trunc('month', beli) + (bulan || ' months')::interval)::date + (extract(day FROM beli)::int - 1) AS akhir
               FROM aset)
     SELECT json_build_object(
       'penjualan', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'kasir' AND jenis = 'masuk'),
       'retur', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'kasir' AND jenis = 'keluar'),
       'hpp', (SELECT COALESCE(sum(modal), 0) FROM item) - (SELECT COALESCE(sum(modal), 0) FROM retur),
       'pembelian', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'pembelian'),
       'pendapatan_lain_rinci', COALESCE((SELECT json_agg(json_build_object('nama', nama, 'jumlah', jumlah) ORDER BY urut) FROM lain), '[]'::json),
       'kembali_sewa', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'kos' AND jenis = 'keluar'),
       'biaya', COALESCE((SELECT json_agg(json_build_object('nama', n, 'jumlah', j) ORDER BY j DESC, n) FROM (
                  SELECT CASE WHEN kategori <> '' THEN kategori ELSE min(ket) END AS n, sum(jumlah) AS j
                  FROM (SELECT kategori, jumlah, COALESCE(d.data->>'description', '') AS ket,
                               CASE WHEN kategori <> '' THEN 'k:' || kategori ELSE 'd:' || lower(btrim(COALESCE(d.data->>'description', ''))) END AS kunci
                        FROM f JOIN data_sinkron d ON d.kantor_id = f.kantor_id AND d.tabel = 'transactions' AND d.row_id = f.row_id
                        WHERE f.modul = 'umum' AND f.jenis = 'keluar' AND f.kategori NOT IN ", non_usaha!(), ") b
                  GROUP BY kunci, kategori) g), '[]'::json),
       'kerugian_barang', (SELECT COALESCE(-sum(nilai) FILTER (WHERE nilai < 0), 0) FROM rugi),
       'kelebihan_barang', (SELECT COALESCE(sum(nilai) FILTER (WHERE nilai > 0), 0) FROM rugi),
       'penyusutan', (SELECT COALESCE(sum(trunc(nilai::float8 * GREATEST(0, LEAST($4::text::date + 1, akhir) - GREATEST($3::text::date, beli))::float8
                                                 / (akhir - beli)::float8)), 0)::bigint FROM aset2 WHERE akhir > beli))"
);

const SQL_ARUS_KAS: &str = concat!(
    "WITH ", tx_cte!(), ",
     u AS (SELECT tx.jenis, COALESCE(p.data->>'method', '') AS metode, COALESCE(p.data->>'account', '') AS rekening,
                  COALESCE(angka(p.data->>'amount'), 0) AS jumlah
           FROM data_sinkron p JOIN tx ON tx.kantor_id = p.kantor_id AND tx.row_id = p.data->>'transaction_id'
           WHERE p.tabel = 'payments' AND NOT p.dihapus AND tanggal(left(p.data->>'created_at', 10)) ", rentang!(), "),
     f AS (SELECT * FROM tx WHERE tgl ", rentang!(), ")
     SELECT json_build_object(
       'masuk', (SELECT COALESCE(sum(jumlah), 0) FROM u WHERE jenis = 'masuk' AND metode <> 'saldo'),
       'keluar', (SELECT COALESCE(sum(jumlah), 0) FROM u WHERE jenis = 'keluar' AND metode <> 'saldo'),
       'per_metode', COALESCE((SELECT json_agg(json_build_object('nama', m, 'jumlah', j) ORDER BY j DESC, m) FROM (
                  SELECT metode AS m, sum(jumlah) AS j FROM u WHERE jenis = 'masuk' AND metode <> 'saldo' GROUP BY 1) a), '[]'::json),
       'per_rekening', COALESCE((SELECT json_agg(json_build_object('nama', r, 'jumlah', j) ORDER BY j DESC, r) FROM (
                  SELECT rekening AS r, sum(jumlah) AS j FROM u WHERE jenis = 'masuk' AND rekening <> '' GROUP BY 1) a), '[]'::json),
       'modal_masuk', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'umum' AND jenis = 'masuk' AND kategori IN ", non_usaha!(), "),
       'prive_keluar', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'umum' AND jenis = 'keluar' AND kategori IN ", non_usaha!(), "),
       'pembelian', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'pembelian'),
       'refund', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'kasir' AND jenis = 'keluar'),
       'isi_saldo', (SELECT COALESCE(sum(jumlah), 0) FROM f WHERE modul = 'saldo' AND jenis = 'masuk'),
       'bayar_saldo', (SELECT COALESCE(sum(jumlah), 0) FROM u WHERE jenis = 'masuk' AND metode = 'saldo'),
       'saldo_member', (SELECT COALESCE(sum(angka(b.data->>'amount')), 0)
                        FROM data_sinkron b JOIN kantor k ON k.id = b.kantor_id
                        WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR b.kantor_id = $2) AND b.tabel = 'balance_moves'
                          AND NOT b.dihapus AND COALESCE(b.data->>'deleted', '0') NOT IN ('1', 'true')))"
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

/// Barang terjual per kantor dan barang: qty × faktor satuan, omzet = qty × harga − diskon, retur dikurangkan.
macro_rules! per_barang {
    ($akhir:literal) => {
        concat!(
            "WITH ", tx_cte!(), ",
         brs AS (
           SELECT i.kantor_id, i.data->>'product_id' AS pid,
                  COALESCE(angka(i.data->>'qty'), 0) * COALESCE(angka(i.data->>'factor'), 1) AS qty,
                  COALESCE(angka(i.data->>'qty'), 0) * COALESCE(angka(i.data->>'price'), 0) - COALESCE(angka(i.data->>'discount'), 0) AS omzet,
                  COALESCE(angka(i.data->>'qty'), 0) * COALESCE(angka(i.data->>'cost'), 0) AS modal
           FROM data_sinkron i JOIN tx ON tx.kantor_id = i.kantor_id AND tx.row_id = i.data->>'transaction_id'
           WHERE i.tabel = 'sale_items' AND NOT i.dihapus AND tx.tgl ", rentang!(), "
           UNION ALL
           SELECT r.kantor_id, r.data->>'product_id',
                  -COALESCE(angka(r.data->>'qty'), 0) * COALESCE(angka(si.data->>'factor'), 1),
                  -COALESCE(angka(r.data->>'amount'), 0),
                  -COALESCE(angka(r.data->>'qty'), 0) * COALESCE(angka(si.data->>'cost'), 0)
           FROM data_sinkron r JOIN tx ON tx.kantor_id = r.kantor_id AND tx.row_id = r.data->>'transaction_id'
           JOIN data_sinkron si ON si.kantor_id = r.kantor_id AND si.tabel = 'sale_items' AND si.row_id = r.data->>'sale_item_id'
           WHERE r.tabel = 'return_items' AND NOT r.dihapus AND tx.tgl ", rentang!(), "),
         agg AS (SELECT b.kantor_id, b.pid, p.data->>'name' AS nama, COALESCE(p.data->>'category', '') AS kategori,
                        sum(b.qty) AS qty, sum(b.omzet) AS omzet, sum(b.modal) AS modal
                 FROM brs b JOIN data_sinkron p ON p.kantor_id = b.kantor_id AND p.tabel = 'products' AND p.row_id = b.pid
                 GROUP BY b.kantor_id, b.pid, p.data->>'name', COALESCE(p.data->>'category', '')
                 HAVING sum(b.qty) <> 0 OR sum(b.omzet) <> 0)
         ", $akhir
        )
    };
}

pub(super) const SQL_PENJUALAN_BARANG: &str = per_barang!(
    "SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'produk_id', pid, 'nama', nama, 'kategori', kategori,
              'qty', qty, 'omzet', omzet, 'modal', modal, 'laba', omzet - modal) ORDER BY omzet DESC, lower(nama), pid), '[]'::json)
     FROM (SELECT * FROM agg ORDER BY omzet DESC, lower(nama), pid LIMIT 1000) z"
);

const SQL_KATEGORI: &str = per_barang!(
    "SELECT COALESCE(json_agg(json_build_object('kategori', kat, 'barang', n, 'qty', q, 'omzet', o, 'modal', m, 'laba', o - m)
              ORDER BY o DESC, kat), '[]'::json)
     FROM (SELECT COALESCE(NULLIF(kategori, ''), 'Tanpa kategori') AS kat, count(*) AS n, sum(qty) AS q, sum(omzet) AS o, sum(modal) AS m
           FROM agg GROUP BY 1) z"
);

/// Penjualan per kasir (nota batal dihitung terpisah) dan riwayat shift beserta selisih uang laci.
pub(super) const SQL_KASIR: &str = concat!(
    "WITH t AS (
       SELECT d.kantor_id, d.row_id, d.data->>'user_id' AS uid, angka(d.data->>'amount') AS jumlah,
              COALESCE(d.data->>'voided_at', '') <> '' AS batal
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
         AND d.data->>'module' = 'kasir' AND d.data->>'kind' = 'masuk' AND angka(d.data->>'amount') IS NOT NULL
         AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "),
     tk AS (
       SELECT d.kantor_id, d.row_id, d.data->>'user_id' AS uid
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
         AND d.data->>'module' = 'kasir' AND d.data->>'kind' = 'masuk' AND COALESCE(d.data->>'voided_at', '') = ''),
     nama AS (SELECT kantor_id, row_id, data->>'name' AS nm FROM data_sinkron WHERE tabel = 'users'),
     metode AS (SELECT tk.kantor_id, tk.uid, COALESCE(p.data->>'method', '') AS m, sum(COALESCE(angka(p.data->>'amount'), 0)) AS j
                FROM tk JOIN data_sinkron p ON p.kantor_id = tk.kantor_id AND p.tabel = 'payments' AND NOT p.dihapus
                     AND p.data->>'transaction_id' = tk.row_id
                WHERE tanggal(left(p.data->>'created_at', 10)) ", rentang!(), "
                GROUP BY 1, 2, 3),
     g AS (SELECT t.kantor_id, t.uid, COALESCE(max(n.nm), '(tanpa login)') AS nm,
                  count(*) FILTER (WHERE NOT t.batal) AS n, COALESCE(sum(t.jumlah) FILTER (WHERE NOT t.batal), 0) AS j,
                  count(*) FILTER (WHERE t.batal) AS b
           FROM t LEFT JOIN nama n ON n.kantor_id = t.kantor_id AND n.row_id = t.uid GROUP BY t.kantor_id, t.uid),
     pay AS (SELECT p.kantor_id, p.row_id, p.data->>'transaction_id' AS tid, COALESCE(p.data->>'method', '') AS metode,
                    COALESCE(angka(p.data->>'amount'), 0) AS jumlah, p.data->>'created_at' AS waktu
             FROM data_sinkron p JOIN kantor k ON k.id = p.kantor_id
             WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR p.kantor_id = $2) AND p.tabel = 'payments' AND NOT p.dihapus),
     trx AS (SELECT d.kantor_id, d.row_id, COALESCE(d.data->>'number', '') AS nomor, d.data->>'kind' AS jenis, d.data->>'created_at' AS waktu
             FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
             WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
               AND COALESCE(d.data->>'voided_at', '') = ''),
     sh AS (SELECT s.kantor_id, s.row_id, k.nama AS kantor, s.data->>'device_code' AS kode, s.data->>'user_id' AS uid,
                   s.data->>'opened_at' AS dibuka, NULLIF(s.data->>'closed_at', '') AS ditutup,
                   COALESCE(angka(s.data->>'opening_cash'), 0) AS modal_awal, angka(s.data->>'expected_cash') AS tersimpan,
                   angka(s.data->>'counted_cash') AS dihitung, COALESCE(s.data->>'note', '') AS catatan
            FROM data_sinkron s JOIN kantor k ON k.id = s.kantor_id
            WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR s.kantor_id = $2) AND s.tabel = 'shifts' AND NOT s.dihapus
              AND tanggal(left(s.data->>'opened_at', 10)) ", rentang!(), "),
     -- Pembayaran selama shift: transaksi perangkat ini (nomor berawalan kode perangkat), tidak dibatalkan.
     sp AS (SELECT sh.row_id AS sid, sh.kantor_id, pay.metode, trx.jenis, pay.jumlah
            FROM sh JOIN trx ON trx.kantor_id = sh.kantor_id AND left(trx.nomor, length(sh.kode) + 1) = sh.kode || '-'
            JOIN pay ON pay.kantor_id = sh.kantor_id AND pay.tid = trx.row_id
                    AND pay.waktu >= sh.dibuka AND (sh.ditutup IS NULL OR pay.waktu <= sh.ditutup)),
     sx AS (SELECT sh.*, COALESCE(n.nm, NULL) AS kasir,
                   (SELECT COALESCE(sum(jumlah), 0) FROM sp WHERE sp.sid = sh.row_id AND sp.kantor_id = sh.kantor_id AND metode = 'tunai' AND jenis = 'masuk') AS kas_masuk,
                   (SELECT COALESCE(sum(jumlah), 0) FROM sp WHERE sp.sid = sh.row_id AND sp.kantor_id = sh.kantor_id AND metode = 'tunai' AND jenis = 'keluar') AS kas_keluar,
                   (SELECT count(*) FROM trx WHERE trx.kantor_id = sh.kantor_id AND left(trx.nomor, length(sh.kode) + 1) = sh.kode || '-'
                       AND trx.waktu >= sh.dibuka AND (sh.ditutup IS NULL OR trx.waktu <= sh.ditutup)) AS transaksi
            FROM sh LEFT JOIN nama n ON n.kantor_id = sh.kantor_id AND n.row_id = sh.uid)
     SELECT json_build_object(
       'kasir', COALESCE((SELECT json_agg(json_build_object('user_id', g.uid, 'nama', g.nm, 'transaksi', g.n, 'penjualan', g.j, 'batal', g.b,
                    'per_metode', COALESCE((SELECT json_agg(json_build_object('nama', m.m, 'jumlah', m.j) ORDER BY m.j DESC, m.m)
                                            FROM metode m WHERE m.kantor_id = g.kantor_id AND m.uid IS NOT DISTINCT FROM g.uid), '[]'::json))
                    ORDER BY g.j DESC, g.nm) FROM g), '[]'::json),
       'shift', COALESCE((SELECT json_agg(json_build_object('id', x.row_id, 'kantor_id', x.kantor_id, 'kantor', x.kantor, 'kasir', x.kasir, 'dibuka', x.dibuka,
                    'ditutup', x.ditutup, 'modal_awal', x.modal_awal, 'kas_masuk', x.kas_masuk, 'kas_keluar', x.kas_keluar,
                    'seharusnya', COALESCE(x.tersimpan, x.modal_awal + x.kas_masuk - x.kas_keluar), 'dihitung', x.dihitung,
                    'selisih', x.dihitung - COALESCE(x.tersimpan, x.modal_awal + x.kas_masuk - x.kas_keluar),
                    'transaksi', x.transaksi, 'catatan', x.catatan,
                    'per_metode', COALESCE((SELECT json_agg(json_build_object('nama', q.metode, 'jumlah', q.j) ORDER BY q.j DESC, q.metode)
                                            FROM (SELECT metode, sum(jumlah) AS j FROM sp WHERE sp.sid = x.row_id AND sp.kantor_id = x.kantor_id
                                                  AND jenis = 'masuk' GROUP BY metode) q), '[]'::json))
                    ORDER BY x.dibuka DESC, x.row_id) FROM sx x), '[]'::json))"
);

/// PPN dan pembulatan penjualan kasir; per hari bila awal dan akhir rentang sebulan yang sama, selain itu per bulan.
const SQL_PAJAK: &str = concat!(
    "WITH ", tx_cte!(), ",
     p AS (SELECT tx.tgl, tx.jumlah, COALESCE(angka(d.data->>'tax'), 0) AS ppn, COALESCE(angka(d.data->>'rounding'), 0) AS bulat,
                  COALESCE(angka(d.data->>'service'), 0) AS layanan, jumlah_biaya(d.data->>'fees') AS biaya
           FROM tx JOIN data_sinkron d ON d.kantor_id = tx.kantor_id AND d.tabel = 'transactions' AND d.row_id = tx.row_id
           WHERE tx.modul = 'kasir' AND tx.jenis = 'masuk' AND tx.tgl ", rentang!(), ")
     SELECT COALESCE(json_agg(json_build_object('periode', per, 'nota', n, 'penjualan', pj, 'dpp', dpp, 'layanan', ly, 'ppn', ppn, 'biaya_tambahan', bt)
              ORDER BY per), '[]'::json)
     FROM (SELECT CASE WHEN left($3, 7) = left($4, 7) THEN to_char(tgl, 'YYYY-MM-DD') ELSE to_char(tgl, 'YYYY-MM') END AS per,
                  count(*) AS n, sum(jumlah) AS pj, sum(jumlah - ppn - bulat - biaya) AS dpp, sum(layanan) AS ly, sum(ppn) AS ppn, sum(biaya) AS bt
           FROM p GROUP BY 1) z"
);

/// Barang keluar (rusak/hilang/kedaluwarsa) dan selisih stok opname bernilai harga modal saat ini, serta riwayat opname.
const SQL_KERUGIAN: &str = concat!(
    "WITH m AS (
       SELECT d.kantor_id, d.row_id, p.data->>'name' AS produk, d.data->>'kind' AS jenis,
              COALESCE(d.data->>'note', '') AS catatan, COALESCE(angka(d.data->>'qty'), 0) AS qty,
              COALESCE(angka(d.data->>'qty'), 0) * COALESCE(angka(p.data->>'cost'), 0) AS nilai, d.data->>'created_at' AS waktu
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       JOIN data_sinkron p ON p.kantor_id = d.kantor_id AND p.tabel = 'products' AND p.row_id = d.data->>'product_id'
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'stock_moves' AND NOT d.dihapus
         AND d.data->>'kind' IN ('keluar', 'opname') AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "),
     b AS (
       SELECT d.kantor_id, d.row_id AS oid, i.row_id AS iid, p.data->>'name' AS produk,
              COALESCE(angka(i.data->>'system_qty'), 0) AS sistem, COALESCE(angka(i.data->>'counted_qty'), 0) AS hitung,
              (COALESCE(angka(i.data->>'counted_qty'), 0) - COALESCE(angka(i.data->>'system_qty'), 0)) * COALESCE(angka(p.data->>'cost'), 0) AS nilai
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       JOIN data_sinkron i ON i.kantor_id = d.kantor_id AND i.tabel = 'opname_items' AND NOT i.dihapus AND i.data->>'opname_id' = d.row_id
       JOIN data_sinkron p ON p.kantor_id = d.kantor_id AND p.tabel = 'products' AND p.row_id = i.data->>'product_id'
       WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'stock_opnames' AND NOT d.dihapus
         AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "),
     o AS (
       SELECT d.kantor_id, d.row_id, k.nama AS kantor, d.data->>'created_at' AS waktu, u.data->>'name' AS pengguna,
              COALESCE(d.data->>'note', '') AS catatan
       FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
       LEFT JOIN data_sinkron u ON u.kantor_id = d.kantor_id AND u.tabel = 'users' AND u.row_id = d.data->>'user_id'
       WHERE d.tabel = 'stock_opnames' AND NOT d.dihapus AND k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2)
         AND tanggal(left(d.data->>'created_at', 10)) ", rentang!(), "
         AND EXISTS (SELECT 1 FROM b WHERE b.kantor_id = d.kantor_id AND b.oid = d.row_id))
     SELECT json_build_object(
       'rugi', COALESCE((SELECT -sum(nilai) FROM m WHERE nilai < 0), 0),
       'kelebihan', COALESCE((SELECT sum(nilai) FROM m WHERE nilai > 0), 0),
       'rincian', COALESCE((SELECT json_agg(json_build_object('produk', produk, 'jenis', jenis, 'catatan', catatan, 'qty', qty,
                    'nilai', nilai, 'waktu', waktu) ORDER BY waktu DESC, row_id) FROM (SELECT * FROM m ORDER BY waktu DESC, row_id LIMIT 1000) l), '[]'::json),
       'opname', COALESCE((SELECT json_agg(json_build_object('id', o.row_id, 'kantor', o.kantor, 'waktu', o.waktu, 'pengguna', o.pengguna,
                    'catatan', o.catatan,
                    'dicacah', (SELECT count(*) FROM b WHERE b.kantor_id = o.kantor_id AND b.oid = o.row_id),
                    'berubah', (SELECT count(*) FROM b WHERE b.kantor_id = o.kantor_id AND b.oid = o.row_id AND b.hitung <> b.sistem),
                    'selisih_qty', (SELECT COALESCE(sum(hitung - sistem), 0) FROM b WHERE b.kantor_id = o.kantor_id AND b.oid = o.row_id),
                    'selisih_nilai', (SELECT COALESCE(sum(nilai), 0) FROM b WHERE b.kantor_id = o.kantor_id AND b.oid = o.row_id),
                    'barang', COALESCE((SELECT json_agg(json_build_object('produk', b.produk, 'sistem', b.sistem, 'hitung', b.hitung,
                                'selisih', b.hitung - b.sistem, 'nilai', b.nilai) ORDER BY abs(b.hitung - b.sistem) DESC, b.produk)
                                FROM b WHERE b.kantor_id = o.kantor_id AND b.oid = o.row_id), '[]'::json))
                    ORDER BY o.waktu DESC, o.row_id) FROM o), '[]'::json))"
);

/// Sisa tagihan belum lunas per pihak, dikelompokkan umur (0–30, 31–60, > 60 hari) per tanggal `$3`.
/// Sisa = jumlah nota − semua pembayarannya, sama dengan laporan piutang dan utang supplier di aplikasi.
macro_rules! sisa_tagihan {
    ($transaksi:literal, $pihak:literal, $gabung:literal, $nama:literal, $kolom_ekstra:literal) => {
        concat!(
            "WITH bayar AS (SELECT p.kantor_id, p.data->>'transaction_id' AS tid, sum(COALESCE(angka(p.data->>'amount'), 0)) AS dibayar
                            FROM data_sinkron p JOIN kantor k ON k.id = p.kantor_id
                            WHERE k.tenant_id = ANY($1::uuid[]) AND p.tabel = 'payments' AND NOT p.dihapus GROUP BY 1, 2),
             t AS (SELECT d.kantor_id, d.row_id, tanggal(left(d.data->>'created_at', 10)) AS tgl, ",
            $pihak,
            " AS pihak, angka(d.data->>'amount') - COALESCE(b.dibayar, 0) AS sisa, COALESCE(d.data->>'due_date', '') AS jatuh_tempo
                   FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id ",
            $gabung,
            " LEFT JOIN bayar b ON b.kantor_id = d.kantor_id AND b.tid = d.row_id
                   WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
                     AND COALESCE(d.data->>'voided_at', '') = '' AND COALESCE(d.data->>'paid', '1') IN ('0', 'false')
                     AND angka(d.data->>'amount') IS NOT NULL ", $transaksi, "),
             agg AS (SELECT kantor_id, pihak, sum(sisa) AS total, count(*) AS jumlah, min(tgl) AS tertua,
                            sum(sisa) FILTER (WHERE $3::text::date - tgl <= 30) AS umur_0_30,
                            sum(sisa) FILTER (WHERE $3::text::date - tgl > 30 AND $3::text::date - tgl <= 60) AS umur_31_60,
                            sum(sisa) FILTER (WHERE $3::text::date - tgl > 60) AS umur_60_lebih,
                            COALESCE(min(NULLIF(jatuh_tempo, '')), '') AS jatuh_tempo_terdekat,
                            COALESCE(sum(sisa) FILTER (WHERE jatuh_tempo <> '' AND jatuh_tempo < $3::text), 0) AS lewat_tempo
                     FROM t WHERE sisa > 0 GROUP BY 1, 2)
             SELECT COALESCE(json_agg(json_build_object('kantor_id', a.kantor_id, 'pihak_id', NULLIF(a.pihak, 'tanpa'), 'nama', ",
            $nama,
            ", 'telepon', COALESCE(n.data->>'phone', ''), 'total', a.total, 'jumlah', a.jumlah, 'tertua', a.tertua::text,
                      'umur_0_30', COALESCE(a.umur_0_30, 0), 'umur_31_60', COALESCE(a.umur_31_60, 0),
                      'umur_60_lebih', COALESCE(a.umur_60_lebih, 0), 'jatuh_tempo', a.jatuh_tempo_terdekat,
                      'lewat_tempo', a.lewat_tempo, 'bank', COALESCE(n.data->>'bank', '')) ORDER BY a.total DESC, a.pihak), '[]'::json)
             FROM agg a ",
            $kolom_ekstra
        )
    };
}

// Piutang: nota masuk berutang yang punya pelanggan (pelanggan yang tidak ada tidak ikut, seperti aplikasi).
const SQL_PIUTANG: &str = sisa_tagihan!(
    "AND d.data->>'kind' = 'masuk' AND COALESCE(d.data->>'customer_id', '') <> ''",
    "d.data->>'customer_id'",
    "",
    "n.data->>'name'",
    "JOIN data_sinkron n ON n.kantor_id = a.kantor_id AND n.tabel = 'customers' AND n.row_id = a.pihak"
);
// Utang supplier: pembelian berutang (lewat tabel purchases); pembelian tanpa supplier jadi "Tanpa supplier".
const SQL_UTANG_SUPPLIER: &str = sisa_tagihan!(
    "",
    "COALESCE(NULLIF(pb.data->>'supplier_id', ''), 'tanpa')",
    "JOIN data_sinkron pb ON pb.kantor_id = d.kantor_id AND pb.tabel = 'purchases' AND pb.data->>'transaction_id' = d.row_id",
    "COALESCE(n.data->>'name', 'Tanpa supplier')",
    "LEFT JOIN data_sinkron n ON n.kantor_id = a.kantor_id AND n.tabel = 'suppliers' AND n.row_id = a.pihak"
);

/// Saldo tiap kas: tunai = "Kas laci (tunai)", non-tunai per rekening; tanpa saldo member dan utang.
/// Urutan mengikuti aplikasi: menurut nama (`ORDER BY 1 <> 'Kas laci (tunai)', 1` di SQLite mengurutkan nama).
const SQL_SALDO_KAS: &str = "WITH tx AS (SELECT d.kantor_id, d.row_id, d.data->>'kind' AS jenis
                 FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
                 WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'transactions' AND NOT d.dihapus
                   AND COALESCE(d.data->>'voided_at', '') = ''),
     s AS (SELECT CASE WHEN p.data->>'method' = 'tunai' THEN 'Kas laci (tunai)'
                       WHEN COALESCE(p.data->>'account', '') <> '' THEN p.data->>'account' ELSE 'Non-tunai tanpa rekening' END AS nama,
                  CASE WHEN tx.jenis = 'masuk' THEN 1 ELSE -1 END * COALESCE(angka(p.data->>'amount'), 0) AS jumlah
           FROM data_sinkron p JOIN tx ON tx.kantor_id = p.kantor_id AND tx.row_id = p.data->>'transaction_id'
           WHERE p.tabel = 'payments' AND NOT p.dihapus AND COALESCE(p.data->>'method', '') NOT IN ('saldo', 'utang')),
     daftar AS (SELECT btrim(l) AS nama FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id,
                       regexp_split_to_table(COALESCE(d.data->>'value', ''), E'\\n') l
                WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'shared_settings' AND d.row_id = 'pay_accounts'
                  AND btrim(l) <> ''),
     hasil AS (SELECT nama, sum(jumlah) AS jumlah FROM s GROUP BY nama
               UNION ALL SELECT DISTINCT nama, 0 FROM daftar WHERE nama NOT IN (SELECT nama FROM s))
     SELECT COALESCE(json_agg(json_build_object('nama', nama, 'jumlah', jumlah) ORDER BY nama COLLATE \"C\"), '[]'::json) FROM hasil";

#[derive(Deserialize)]
struct ParamTagihan {
    kantor_id: Option<Uuid>,
    /// Posisi per tanggal (YYYY-MM-DD); kosong = hari ini menurut server.
    per_tanggal: Option<String>,
}

async fn tagihan(
    s: AppState,
    tenant: Vec<Uuid>,
    q: Result<Query<ParamTagihan>, QueryRejection>,
    sql: &'static str,
) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, &tenant, p.kantor_id).await?;
    let per = match p.per_tanggal {
        Some(t) => baca_tanggal(&t)?,
        None => time::OffsetDateTime::now_utc()
            .to_offset(time::UtcOffset::from_hms(7, 0, 0).unwrap())
            .date(),
    };
    let baris: Value = sqlx::query_scalar(sql)
        .bind(&tenant)
        .bind(p.kantor_id)
        .bind(per.to_string())
        .fetch_one(&s.db)
        .await?;
    Ok(ok(
        json!({ "kantor_id": p.kantor_id, "per_tanggal": per.to_string(), "data_per": data_per(&s.db, &tenant, p.kantor_id).await?, "baris": baris }),
    ))
}

async fn piutang(
    State(s): State<AppState>,
    TenantSesi(t): TenantSesi,
    q: Result<Query<ParamTagihan>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    tagihan(s, t, q, SQL_PIUTANG).await
}

async fn utang_supplier(
    State(s): State<AppState>,
    TenantSesi(t): TenantSesi,
    q: Result<Query<ParamTagihan>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    tagihan(s, t, q, SQL_UTANG_SUPPLIER).await
}

async fn saldo_kas(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<ParamTagihan>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, &tenant, p.kantor_id).await?;
    let baris: Value = sqlx::query_scalar(SQL_SALDO_KAS)
        .bind(&tenant)
        .bind(p.kantor_id)
        .fetch_one(&s.db)
        .await?;
    Ok(ok(
        json!({ "kantor_id": p.kantor_id, "data_per": data_per(&s.db, &tenant, p.kantor_id).await?, "baris": baris }),
    ))
}

async fn laba_rugi(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, &tenant, q).await?;
    let h = jalankan4(&s.db, SQL_LABA_RUGI, &k).await?;
    let angka = |nama: &str| h[nama].as_i64().unwrap_or(0);
    let jumlah = |daftar: &Value| -> i64 {
        daftar
            .as_array()
            .map_or(0, |b| b.iter().filter_map(|x| x["jumlah"].as_i64()).sum())
    };
    let mut lain = h["pendapatan_lain_rinci"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if angka("kembali_sewa") != 0 {
        lain.push(json!({ "nama": "Pengembalian sisa sewa", "jumlah": -angka("kembali_sewa") }));
    }
    let pendapatan_lain: i64 = lain.iter().filter_map(|x| x["jumlah"].as_i64()).sum();
    let biaya_total = jumlah(&h["biaya"]);
    let penjualan_bersih = angka("penjualan") - angka("retur");
    let laba_kotor = penjualan_bersih - angka("hpp");
    let laba_bersih = laba_kotor + pendapatan_lain - biaya_total - angka("kerugian_barang")
        + angka("kelebihan_barang")
        - angka("penyusutan");
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai,
        "data_per": data_per(&s.db, &tenant, k.kantor).await?,
        "penjualan": angka("penjualan"), "retur": angka("retur"), "penjualan_bersih": penjualan_bersih,
        "hpp": angka("hpp"), "laba_kotor": laba_kotor,
        "pendapatan_lain_rinci": lain, "pendapatan_lain": pendapatan_lain,
        "biaya": h["biaya"], "biaya_total": biaya_total,
        "kerugian_barang": angka("kerugian_barang"), "kelebihan_barang": angka("kelebihan_barang"), "penyusutan": angka("penyusutan"),
        "pembelian": angka("pembelian"), "laba_bersih": laba_bersih,
    })))
}

macro_rules! laporan_tanggal {
    ($($nama:ident => ($sql:ident, $kunci:literal)),* $(,)?) => {
        $(async fn $nama(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
            daftar_tanggal(s, t, q, $sql, $kunci).await
        })*
    };
}
laporan_tanggal! {
    arus_kas => (SQL_ARUS_KAS, "arus"),
    jam_ramai => (SQL_JAM_RAMAI, "jam"),
    per_kategori => (SQL_KATEGORI, "baris"),
    per_kasir => (SQL_KASIR, "kasir"),
    pajak => (SQL_PAJAK, "baris"),
    kerugian => (SQL_KERUGIAN, "kerugian"),
}

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/laporan/laba-rugi", get(laba_rugi))
        .route("/laporan/arus-kas", get(arus_kas))
        .route("/laporan/jam-ramai", get(jam_ramai))
        .route("/laporan/kategori", get(per_kategori))
        .route("/laporan/kasir", get(per_kasir))
        .route("/laporan/pajak", get(pajak))
        .route("/laporan/kerugian", get(kerugian))
        .route("/laporan/saldo-kas", get(saldo_kas))
        .route("/laporan/piutang", get(piutang))
        .route("/laporan/utang-supplier", get(utang_supplier))
}
