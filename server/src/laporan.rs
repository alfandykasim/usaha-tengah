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

/// Tenant dari sesi: akun owner, atau sesi impersonate (P9). Superadmin tanpa impersonate tidak punya tenant.
pub struct TenantSesi(Uuid);

impl FromRequestParts<AppState> for TenantSesi {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let sesi = Sesi::from_request_parts(parts, state).await?;
        // shortcut: satu akun satu tenant (cara P4 membuatnya); pilih terkecil bila ada beberapa.
        let tenant: Option<Uuid> = sqlx::query_scalar(
            "SELECT a.tenant_id FROM tenant_anggota a JOIN tenants t ON t.id = a.tenant_id
             WHERE a.user_id = $1 AND t.aktif ORDER BY a.tenant_id LIMIT 1",
        )
        .bind(sesi.user_id)
        .fetch_optional(&state.db)
        .await?;
        tenant.map(Self).ok_or(DILARANG)
    }
}

// Potongan SQL bersama. Tiap query hanya membaca baris kantor milik $1 (tenant dari sesi).
// $2 = kantor (boleh null), $3/$4 = rentang tanggal (teks YYYY-MM-DD yang sudah divalidasi), $5 = kelompok.
macro_rules! tx_cte {
    () => {
        "tx AS (
           SELECT d.kantor_id, d.row_id, tanggal(left(d.data->>'created_at', 10)) AS tgl,
                  d.data->>'kind' AS jenis, d.data->>'module' AS modul,
                  COALESCE(d.data->>'category', '') AS kategori, angka(d.data->>'amount') AS jumlah
           FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
           WHERE k.tenant_id = $1 AND ($2::uuid IS NULL OR d.kantor_id = $2)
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
         'kantor_id', k.id, 'nama', k.nama,
         'terakhir_sinkron', to_char(s.terakhir_sinkron AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
       ) ORDER BY k.nama, k.id), '[]'::json)
     FROM kantor k LEFT JOIN status_sinkron s ON s.kantor_id = k.id
     WHERE k.tenant_id = $1 AND ($2::uuid IS NULL OR k.id = $2)";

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
     WHERE k.tenant_id = $1 AND ($2::uuid IS NULL OR k.id = $2)"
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
       WHERE k.tenant_id = $1 AND ($2::uuid IS NULL OR d.kantor_id = $2) AND d.tabel = 'products' AND NOT d.dihapus
         AND COALESCE(d.data->>'deleted', '0') NOT IN ('1', 'true') AND COALESCE(d.data->>'track_stock', '1') NOT IN ('0', 'false')),
     stok AS (
       SELECT m.kantor_id, m.data->>'product_id' AS produk_id, COALESCE(sum(angka(m.data->>'qty')), 0) AS stok
       FROM data_sinkron m JOIN kantor k ON k.id = m.kantor_id
       WHERE k.tenant_id = $1 AND ($2::uuid IS NULL OR m.kantor_id = $2) AND m.tabel = 'stock_moves' AND NOT m.dihapus
       GROUP BY 1, 2),
     hasil AS (
       SELECT p.kantor_id, p.produk_id, p.nama, p.kategori, COALESCE(s.stok, 0) AS stok, p.min_stok,
              COALESCE(s.stok, 0) <= p.min_stok AS menipis
       FROM produk p LEFT JOIN stok s ON s.kantor_id = p.kantor_id AND s.produk_id = p.produk_id
       ORDER BY 7 DESC, p.nama, p.produk_id LIMIT 500)
     SELECT COALESCE(json_agg(json_build_object('kantor_id', kantor_id, 'produk_id', produk_id, 'nama', nama,
              'kategori', kategori, 'stok', stok, 'min_stok', min_stok, 'menipis', menipis)), '[]'::json) FROM hasil";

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
    tenant: Uuid,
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
    tenant: Uuid,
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
        tenant,
        kantor: p.kantor_id,
        dari: dari.to_string(),
        sampai: sampai.to_string(),
        kelompok,
        per,
    })
}

/// Kantor milik tenant lain dan kantor yang tidak ada sama-sama 404, agar keberadaannya tidak bocor.
async fn pastikan_kantor(db: &PgPool, tenant: Uuid, kantor: Option<Uuid>) -> Result<(), ApiError> {
    let Some(kantor) = kantor else { return Ok(()) };
    let ada: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM kantor WHERE id = $1 AND tenant_id = $2")
            .bind(kantor)
            .bind(tenant)
            .fetch_optional(db)
            .await?;
    ada.map(|_| ()).ok_or(KANTOR_TIDAK_DITEMUKAN)
}

async fn data_per(db: &PgPool, tenant: Uuid, kantor: Option<Uuid>) -> Result<Value, ApiError> {
    Ok(sqlx::query_scalar(SQL_DATA_PER)
        .bind(tenant)
        .bind(kantor)
        .fetch_one(db)
        .await?)
}

/// Query laporan berparameter: $1 tenant, $2 kantor, $3 dari, $4 sampai, $5 kelompok.
async fn jalankan(db: &PgPool, sql: &'static str, k: &Konteks) -> Result<Value, ApiError> {
    Ok(sqlx::query_scalar(sql)
        .bind(k.tenant)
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
    Ok(ok(data_per(&s.db, tenant, None).await?))
}

async fn ringkasan(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, tenant, q).await?;
    let hasil = jalankan(&s.db, SQL_RINGKASAN, &k).await?;
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai, "kelompok": k.kelompok,
        "data_per": data_per(&s.db, tenant, k.kantor).await?, "total": hasil["total"], "periode": hasil["periode"],
    })))
}

async fn penjualan(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, tenant, q).await?;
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
            .bind(k.tenant)
            .bind(k.kantor)
            .bind(&k.dari)
            .bind(&k.sampai)
            .fetch_one(&s.db)
            .await?
    };
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai, "per": k.per, "kelompok": k.kelompok,
        "data_per": data_per(&s.db, tenant, k.kantor).await?, "baris": baris,
    })))
}

async fn kas(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<Param>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let k = konteks(&s.db, tenant, q).await?;
    let hasil = jalankan(&s.db, SQL_KAS, &k).await?;
    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai, "kelompok": k.kelompok,
        "data_per": data_per(&s.db, tenant, k.kantor).await?,
        "total": hasil["total"], "per_metode": hasil["per_metode"], "periode": hasil["periode"],
    })))
}

async fn stok(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    q: Result<Query<ParamKantor>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, tenant, p.kantor_id).await?;
    let produk: Value = sqlx::query_scalar(SQL_STOK)
        .bind(tenant)
        .bind(p.kantor_id)
        .fetch_one(&s.db)
        .await?;
    Ok(ok(
        json!({ "kantor_id": p.kantor_id, "data_per": data_per(&s.db, tenant, p.kantor_id).await?, "produk": produk }),
    ))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/kantor", get(daftar_kantor))
        .route("/laporan/ringkasan", get(ringkasan))
        .route("/laporan/penjualan", get(penjualan))
        .route("/laporan/kas", get(kas))
        .route("/laporan/stok", get(stok))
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
}
