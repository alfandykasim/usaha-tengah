//! Pemantauan production untuk superadmin tanpa terminal: status server, log, dan unduh cadangan database.
//! Peringatan/galat disimpan di tabel `log_sistem` (bertahan saat restart, dihapus otomatis setelah 30 hari);
//! log terbaru (INFO ke atas) disimpan di memori. Kontrak: docs/api/admin.md.
use std::{
    collections::VecDeque,
    sync::{LazyLock, Mutex, OnceLock},
    time::Instant,
};

use axum::{
    body::Body,
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tracing::{field::Field, Event, Level, Subscriber};
use tracing_subscriber::{layer::Context, Layer};

use crate::{
    admin::Superadmin,
    api::{ok, ApiError},
    audit::catat,
    batas::KlienIp,
    AppState,
};

const MAKS_TERBARU: usize = 500;
static TERBARU: LazyLock<Mutex<VecDeque<Value>>> = LazyLock::new(Mutex::default);
type Log = (String, String, String, Value);
static KIRIM: OnceLock<UnboundedSender<Log>> = OnceLock::new();
static MULAI: LazyLock<(Instant, String)> = LazyLock::new(|| (Instant::now(), waktu_kini()));

pub(crate) fn waktu_kini() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

/// Pesan dan field tracing dipisah: field (termasuk `jejak` panic) masuk konteks untuk tampilan detail.
#[derive(Default)]
struct Isi(String, serde_json::Map<String, Value>);
impl tracing::field::Visit for Isi {
    fn record_debug(&mut self, f: &Field, v: &dyn std::fmt::Debug) {
        if f.name() == "message" {
            self.0 = format!("{v:?}");
        } else {
            self.1.insert(f.name().into(), json!(format!("{v:?}")));
        }
    }
    fn record_str(&mut self, f: &Field, v: &str) {
        if f.name() == "message" {
            self.0 = v.into();
        } else {
            self.1.insert(f.name().into(), json!(v));
        }
    }
    fn record_i64(&mut self, f: &Field, v: i64) {
        self.1.insert(f.name().into(), json!(v));
    }
    fn record_u64(&mut self, f: &Field, v: u64) {
        self.1.insert(f.name().into(), json!(v));
    }
    fn record_bool(&mut self, f: &Field, v: bool) {
        self.1.insert(f.name().into(), json!(v));
    }
}

/// Lapisan tracing: INFO ke atas masuk daftar terbaru di memori; WARN/ERROR juga dikirim ke penulis database.
pub struct LapisanLog;

impl<S: Subscriber> Layer<S> for LapisanLog {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let m = event.metadata();
        if *m.level() > Level::INFO || m.target().starts_with("sqlx::query") {
            return;
        }
        let mut isi = Isi::default();
        event.record(&mut isi);
        if let (Some(f), Some(l)) = (m.file(), m.line()) {
            isi.1.insert("lokasi".into(), json!(format!("{f}:{l}")));
        }
        let (tingkat, sumber, konteks) = (
            m.level().to_string(),
            m.target().to_string(),
            Value::Object(isi.1),
        );
        if let Ok(mut d) = TERBARU.lock() {
            if d.len() >= MAKS_TERBARU {
                d.pop_front();
            }
            d.push_back(json!({ "waktu": waktu_kini(), "tingkat": tingkat, "sumber": sumber, "pesan": isi.0, "konteks": konteks }));
        }
        if *m.level() <= Level::WARN {
            if let Some(k) = KIRIM.get() {
                let _ = k.send((tingkat, sumber, isi.0, konteks));
            }
        }
    }
}

/// Dipanggil sekali saat start, sebelum tracing dipasang; penerimanya diberikan ke `simpan_log`.
pub fn saluran() -> UnboundedReceiver<Log> {
    LazyLock::force(&MULAI);
    let (tx, rx) = unbounded_channel();
    let _ = KIRIM.set(tx);
    // Panic juga tercatat, bukan hanya di stdout.
    let bawaan = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let jejak = std::backtrace::Backtrace::force_capture().to_string();
        tracing::error!(target: "panic", jejak, "{info}");
        bawaan(info);
    }));
    rx
}

/// Penulis latar belakang. Galatnya hanya ke stderr (bukan tracing) supaya tidak berputar.
pub async fn simpan_log(db: sqlx::PgPool, mut rx: UnboundedReceiver<Log>) {
    let mut n = 0u32;
    while let Some((tingkat, sumber, pesan, konteks)) = rx.recv().await {
        let pesan: String = pesan.chars().take(4000).collect();
        if let Err(e) = sqlx::query(
            "INSERT INTO log_sistem (tingkat, sumber, pesan, konteks) VALUES ($1, $2, $3, $4)",
        )
        .bind(&tingkat)
        .bind(&sumber)
        .bind(&pesan)
        .bind(&konteks)
        .execute(&db)
        .await
        {
            eprintln!("gagal menyimpan log: {e}");
        }
        n += 1;
        if n % 500 == 1 {
            let _ = sqlx::query("DELETE FROM log_sistem WHERE waktu < now() - interval '30 days'")
                .execute(&db)
                .await;
        }
    }
}

pub(crate) fn memori_mb() -> Option<f64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let kb: f64 = s
        .lines()
        .find(|l| l.starts_with("VmRSS:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()?;
    Some((kb / 1024.0 * 10.0).round() / 10.0)
}

async fn status(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let db: Value = sqlx::query_scalar(
        "SELECT json_build_object(
           'versi', split_part(version(), ' ', 2),
           'ukuran', pg_size_pretty(pg_database_size(current_database())),
           'ukuran_byte', pg_database_size(current_database()),
           'koneksi', (SELECT count(*) FROM pg_stat_activity WHERE datname = current_database()),
           'migrasi', (SELECT max(version) FROM _sqlx_migrations),
           'baris', json_build_object(
             'pengguna', (SELECT count(*) FROM users), 'tenant', (SELECT count(*) FROM tenants),
             'kantor', (SELECT count(*) FROM kantor), 'data_sinkron', (SELECT count(*) FROM data_sinkron),
             'audit_log', (SELECT count(*) FROM audit_log)),
           'galat_24_jam', (SELECT count(*) FROM log_sistem WHERE tingkat = 'ERROR' AND waktu > now() - interval '24 hours'),
           'peringatan_24_jam', (SELECT count(*) FROM log_sistem WHERE tingkat = 'WARN' AND waktu > now() - interval '24 hours'),
           'koneksi_maks', current_setting('max_connections')::int,
           'kueri_lama', (SELECT count(*) FROM pg_stat_activity WHERE datname = current_database() AND state = 'active' AND now() - query_start > interval '5 seconds'),
           'cache_hit', (SELECT round(100.0 * sum(blks_hit) / nullif(sum(blks_hit) + sum(blks_read), 0), 1) FROM pg_stat_database WHERE datname = current_database()),
           'tabel_terbesar', (SELECT COALESCE(json_agg(t), '[]'::json) FROM (
             SELECT relname AS nama, pg_size_pretty(pg_total_relation_size(relid)) AS ukuran, n_live_tup AS baris
             FROM pg_stat_user_tables ORDER BY pg_total_relation_size(relid) DESC LIMIT 8) t))",
    )
    .fetch_one(&s.db)
    .await?;
    Ok(ok(json!({
        "versi": env!("CARGO_PKG_VERSION"),
        "mulai": MULAI.1,
        "uptime_detik": MULAI.0.elapsed().as_secs(),
        "memori_mb": memori_mb(),
        "database": db,
    })))
}

#[derive(Deserialize)]
struct ParamLog {
    tingkat: Option<String>,
    cari: Option<String>,
}

async fn log(
    State(s): State<AppState>,
    _: Superadmin,
    Query(p): Query<ParamLog>,
) -> Result<Json<Value>, ApiError> {
    let tingkat = p.tingkat.filter(|t| !t.is_empty());
    let cari = p
        .cari
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty());
    let tersimpan: Value = sqlx::query_scalar(
        "SELECT COALESCE(json_agg(json_build_object('id', id, 'waktu', to_char(waktu AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                  'tingkat', tingkat, 'sumber', sumber, 'pesan', pesan, 'konteks', konteks - 'jejak', 'ada_jejak', konteks ? 'jejak') ORDER BY id DESC), '[]'::json)
         FROM (SELECT * FROM log_sistem WHERE ($1::text IS NULL OR tingkat = $1)
               AND ($2::text IS NULL OR pesan ILIKE '%' || $2 || '%' OR sumber ILIKE '%' || $2 || '%' OR konteks::text ILIKE '%' || $2 || '%')
               ORDER BY id DESC LIMIT 300) x",
    )
    .bind(&tingkat)
    .bind(&cari)
    .fetch_one(&s.db)
    .await?;
    let terbaru: Vec<Value> = TERBARU
        .lock()
        .map(|d| d.iter().rev().cloned().collect())
        .unwrap_or_default();
    Ok(ok(json!({ "tersimpan": tersimpan, "terbaru": terbaru })))
}

const SQL_ENTRI: &str = "SELECT json_build_object('id', id, 'waktu', to_char(waktu AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
    'tingkat', tingkat, 'sumber', sumber, 'pesan', pesan, 'konteks', konteks)
    FROM log_sistem WHERE $1::bigint IS NULL OR id = $1 ORDER BY id";

/// Satu entri log lengkap, termasuk jejak panic.
async fn detail_log(
    State(s): State<AppState>,
    _: Superadmin,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Result<Json<Value>, ApiError> {
    let v: Option<Value> = sqlx::query_scalar(SQL_ENTRI)
        .bind(Some(id))
        .fetch_optional(&s.db)
        .await?;
    v.map(ok).ok_or(ApiError::new(
        StatusCode::NOT_FOUND,
        "TIDAK_DITEMUKAN",
        "Log tidak ditemukan.",
    ))
}

/// Satu baris log gaya Laravel: `[Y-m-d H:i:s] production.TINGKAT: pesan {konteks}` lalu jejak (bila ada).
fn baris_laravel(e: &Value) -> String {
    let waktu = e["waktu"]
        .as_str()
        .unwrap_or_default()
        .replace('T', " ")
        .replace('Z', "");
    let mut k = e["konteks"].as_object().cloned().unwrap_or_default();
    let jejak = k.remove("jejak");
    let mut s = format!(
        "[{waktu}] production.{}: {} {} {{\"sumber\":{}}}\n",
        e["tingkat"].as_str().unwrap_or_default(),
        e["pesan"].as_str().unwrap_or_default(),
        Value::Object(k),
        json!(e["sumber"]),
    );
    if let Some(j) = jejak.as_ref().and_then(Value::as_str) {
        s.push_str("[stacktrace]\n");
        s.push_str(j);
        s.push('\n');
    }
    s
}

/// Unduh log tersimpan (30 hari) sebagai file teks berformat Laravel, terbaru di bawah.
async fn berkas_log(State(s): State<AppState>, _: Superadmin) -> Result<Response, ApiError> {
    let isi: Vec<Value> = sqlx::query_scalar(SQL_ENTRI)
        .bind(None::<i64>)
        .fetch_all(&s.db)
        .await?;
    let teks: String = isi.iter().map(baris_laravel).collect();
    Ok((
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"usaha-pusat.log\"",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        teks,
    )
        .into_response())
}

async fn hapus_log(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
) -> Result<Json<Value>, ApiError> {
    let mut tx = s.db.begin().await?;
    let n = sqlx::query("DELETE FROM log_sistem")
        .execute(&mut *tx)
        .await?
        .rows_affected();
    catat(
        &mut *tx,
        Some(admin.user_id),
        "sistem.log_hapus",
        None,
        json!({ "jumlah": n }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "dihapus": n })))
}

/// Biner klien Postgres yang cocok dengan versi mayor database tersambung, dari `/usr/lib/postgresql/<versi>/bin`
/// (Debian/Ubuntu): versi sama bila ada, lalu versi terdekat yang lebih baru (pg_dump menolak server yang lebih baru
/// darinya), lalu versi tertinggi; tanpa direktori itu dari PATH.
async fn alat_pg(db: &sqlx::PgPool, nama: &str) -> std::path::PathBuf {
    let server: Option<i32> =
        sqlx::query_scalar("SELECT current_setting('server_version_num')::int / 10000")
            .fetch_one(db)
            .await
            .ok();
    let bin = pilih_alat(
        std::path::Path::new("/usr/lib/postgresql"),
        nama,
        server.map(|v| v as u32),
    );
    tracing::info!(server_pg = server, alat = %bin.display(), "klien Postgres dipilih");
    bin
}

fn pilih_alat(akar: &std::path::Path, nama: &str, server: Option<u32>) -> std::path::PathBuf {
    let ada: Vec<(u32, std::path::PathBuf)> = std::fs::read_dir(akar)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|d| {
            let versi: u32 = d.file_name().to_str()?.parse().ok()?;
            let bin = d.path().join("bin").join(nama);
            bin.is_file().then_some((versi, bin))
        })
        .collect();
    let s = server.unwrap_or(u32::MAX);
    ada.iter()
        .filter(|(v, _)| *v >= s)
        .min_by_key(|(v, _)| *v)
        .or_else(|| ada.iter().max_by_key(|(v, _)| *v))
        .map_or_else(|| nama.into(), |(_, b)| b.clone())
}

/// Cadangan penuh (`pg_dump` format custom) untuk diunduh; pulihkan dengan `pg_restore` (docs/operasi.md).
/// shortcut: isi dump ditampung di memori sebelum dikirim; ganti ke streaming bila database sudah ratusan MB.
/// Dump penuh database (`pg_dump` format custom), dipakai unduhan manual dan cadangan harian.
pub(crate) async fn buat_dump(db: &sqlx::PgPool) -> Result<Vec<u8>, ApiError> {
    const TIDAK_TERSEDIA: ApiError = ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "CADANGAN_GAGAL",
        "Cadangan database gagal dibuat. Lihat log sistem untuk rinciannya.",
    );
    let url = std::env::var("DATABASE_URL").map_err(|_| TIDAK_TERSEDIA)?;
    let hasil = tokio::process::Command::new(alat_pg(db, "pg_dump").await)
        .args([
            "--format=custom",
            "--no-owner",
            "--no-privileges",
            "--dbname",
            &url,
        ])
        .output()
        .await
        .map_err(|e| {
            tracing::error!("pg_dump tidak bisa dijalankan: {e}");
            TIDAK_TERSEDIA
        })?;
    if !hasil.status.success() {
        tracing::error!(
            "pg_dump gagal: {}",
            String::from_utf8_lossy(&hasil.stderr).trim()
        );
        return Err(TIDAK_TERSEDIA);
    }
    Ok(hasil.stdout)
}

async fn cadangan(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
) -> Result<Response, ApiError> {
    let isi = buat_dump(&s.db).await?;
    catat(
        &s.db,
        Some(admin.user_id),
        "sistem.cadangan",
        None,
        json!({ "byte": isi.len() }),
        &ip,
    )
    .await?;
    let angka: String = waktu_kini()
        .chars()
        .filter(char::is_ascii_digit)
        .take(14)
        .collect();
    let nama = format!("usaha-{angka}.dump");
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{nama}\""),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        isi,
    )
        .into_response())
}

const MAKS_PULIH: usize = 1024 * 1024 * 1024;
/// Mengosongkan database sebelum dump diputar ulang: skema lain milik pengguna ini, lalu tabel, urutan, dan fungsi
/// di `public` (bukan milik ekstensi). UNION dievaluasi dulu, jadi objek yang ikut terhapus CASCADE memakai IF EXISTS.
const KOSONGKAN: &str = "DO $$ DECLARE q text; BEGIN
  FOR q IN SELECT format('DROP SCHEMA IF EXISTS %I CASCADE', nspname) FROM pg_namespace
      WHERE nspowner = current_user::regrole AND nspname <> 'public' AND nspname <> 'information_schema' AND nspname NOT LIKE 'pg\\_%'
    UNION ALL SELECT format('DROP TABLE IF EXISTS public.%I CASCADE', tablename) FROM pg_tables WHERE schemaname = 'public'
    UNION ALL SELECT format('DROP SEQUENCE IF EXISTS public.%I CASCADE', sequencename) FROM pg_sequences WHERE schemaname = 'public'
    UNION ALL SELECT format('DROP FUNCTION IF EXISTS %s CASCADE', p.oid::regprocedure) FROM pg_proc p
      WHERE p.pronamespace = 'public'::regnamespace AND p.prokind = 'f'
        AND NOT EXISTS (SELECT 1 FROM pg_depend d WHERE d.objid = p.oid AND d.deptype = 'e')
  LOOP EXECUTE q; END LOOP; END $$";

/// Memulihkan cadangan `.dump` (pg_dump format custom) yang diunggah sebagai badan permintaan. Satu transaksi:
/// gagal di tengah → database tetap seperti semula. Lalu migrasi dijalankan agar cadangan lama mengikuti skema terbaru.
/// Badan dialirkan langsung ke `pg_restore` (tidak ditampung di memori).
async fn pulihkan(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<Value>, ApiError> {
    const GAGAL: ApiError = ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "PEMULIHAN_GAGAL",
        "Cadangan tidak bisa dipulihkan; database tidak berubah. Lihat log sistem untuk rinciannya.",
    );
    if headers.get("x-konfirmasi").and_then(|v| v.to_str().ok()) != Some("PULIHKAN") {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "KONFIRMASI_DIPERLUKAN",
            "Ketik PULIHKAN untuk mengonfirmasi bahwa seluruh data akan diganti isi cadangan.",
        ));
    }
    let bukan_dump = ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "BUKAN_CADANGAN",
        "File bukan cadangan database (.dump dari menu ini atau pg_dump --format=custom).",
    );
    let mut aliran = body.into_data_stream();
    let mut awal = Vec::new();
    while awal.len() < 5 {
        match aliran.next().await {
            Some(Ok(b)) => awal.extend_from_slice(&b),
            Some(Err(_)) => return Err(crate::api::PERMINTAAN_SALAH),
            None => break,
        }
    }
    if !awal.starts_with(b"PGDMP") {
        return Err(bukan_dump);
    }
    let url = std::env::var("DATABASE_URL").map_err(|_| GAGAL)?;
    let jalankan = |e: std::io::Error| {
        tracing::error!("pg_restore/psql tidak bisa dijalankan: {e}");
        GAGAL
    };
    // pg_restore mengubah dump menjadi SQL; psql menjalankannya dalam satu transaksi setelah skema `public`
    // dikosongkan, sehingga tabel dari versi lebih baru tidak tertinggal dan migrasi bisa jalan ulang.
    // COMMIT hanya dikirim bila pg_restore selesai tanpa galat: dump terpotong/rusak → psql dihentikan → rollback.
    let mut baca = tokio::process::Command::new(alat_pg(&s.db, "pg_restore").await)
        .args(["--no-owner", "--no-privileges", "--file=-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(jalankan)?;
    let mut tulis = tokio::process::Command::new(alat_pg(&s.db, "psql").await)
        .args([
            "--no-psqlrc",
            "--quiet",
            "--set=ON_ERROR_STOP=1",
            "--dbname",
            &url,
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(jalankan)?;
    let (mut sql, mut ke_psql) = (
        baca.stdout.take().ok_or(GAGAL)?,
        tulis.stdin.take().ok_or(GAGAL)?,
    );
    let salur = tokio::spawn(async move {
        ke_psql
            .write_all(format!("BEGIN;\n{KOSONGKAN};\n").as_bytes())
            .await?;
        tokio::io::copy(&mut sql, &mut ke_psql).await?;
        Ok::<_, std::io::Error>(ke_psql)
    });
    let mut masuk = baca.stdin.take().ok_or(GAGAL)?;
    let mut byte = awal.len();
    // Gagal menulis = pg_restore sudah berhenti; alasannya dibaca dari stderr di bawah.
    let mut tulis_ok = masuk.write_all(&awal).await.is_ok();
    while tulis_ok {
        match aliran.next().await {
            Some(Ok(b)) => {
                byte += b.len();
                if byte > MAKS_PULIH {
                    // kill_on_drop: psql terputus sebelum COMMIT, database tidak berubah.
                    return Err(ApiError::new(
                        StatusCode::PAYLOAD_TOO_LARGE,
                        "CADANGAN_TERLALU_BESAR",
                        "Cadangan lebih dari 1 GB; pulihkan lewat terminal dengan pg_restore.",
                    ));
                }
                tulis_ok = masuk.write_all(&b).await.is_ok();
            }
            Some(Err(_)) => return Err(crate::api::PERMINTAAN_SALAH),
            None => break,
        }
    }
    drop(masuk);
    let hasil_baca = baca.wait_with_output().await.map_err(jalankan)?;
    let salur = salur.await.map_err(|_| GAGAL)?;
    let lengkap = tulis_ok && hasil_baca.status.success();
    if let (true, Ok(mut ke_psql)) = (lengkap, salur) {
        if ke_psql.write_all(b"COMMIT;\n").await.is_ok() {
            drop(ke_psql);
            let hasil_tulis = tulis.wait_with_output().await.map_err(jalankan)?;
            if !hasil_tulis.status.success() {
                tracing::error!(
                    "pemulihan gagal (psql): {}",
                    String::from_utf8_lossy(&hasil_tulis.stderr).trim()
                );
                return Err(GAGAL);
            }
        } else {
            let hasil_tulis = tulis.wait_with_output().await.map_err(jalankan)?;
            tracing::error!(
                "pemulihan gagal (psql): {}",
                String::from_utf8_lossy(&hasil_tulis.stderr).trim()
            );
            return Err(GAGAL);
        }
    } else {
        // Tanpa COMMIT: hentikan psql, transaksinya dibatalkan server.
        tulis.start_kill().ok();
        let psql = tulis.wait_with_output().await.map_err(jalankan)?;
        tracing::error!(
            "pemulihan gagal: {} {}",
            String::from_utf8_lossy(&hasil_baca.stderr).trim(),
            String::from_utf8_lossy(&psql.stderr).trim()
        );
        return Err(GAGAL);
    }
    if let Err(e) = sqlx::migrate!("../migrations").run(&s.db).await {
        tracing::error!("migrasi setelah pemulihan gagal: {e}");
        return Err(ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "PEMULIHAN_MIGRASI_GAGAL",
            "Data sudah dipulihkan, tetapi skema tidak bisa diperbarui. Lihat log sistem.",
        ));
    }
    tracing::warn!("database dipulihkan dari cadangan ({byte} byte)");
    // Sesi dan audit log ikut diganti isi cadangan; catatan ini masuk ke database yang baru.
    catat(
        &s.db,
        Some(admin.user_id),
        "sistem.pulihkan",
        None,
        json!({ "byte": byte }),
        &ip,
    )
    .await
    .ok();
    Ok(ok(json!({ "pulih": true, "byte": byte })))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/sistem/status", get(status))
        .route("/admin/sistem/log", get(log).delete(hapus_log))
        .route("/admin/sistem/log/berkas", get(berkas_log))
        .route("/admin/sistem/log/{id}", get(detail_log))
        .route("/admin/sistem/metrik", get(crate::metrik::metrik))
        .route("/admin/sistem/cadangan", get(cadangan))
        .route("/admin/sistem/pulihkan", post(pulihkan))
        .route(
            "/admin/sistem/cadangan/otomatis",
            get(crate::otomatis::daftar),
        )
        .route(
            "/admin/sistem/cadangan/otomatis/{id}",
            get(crate::otomatis::unduh),
        )
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

    #[sqlx::test(migrations = "../migrations")]
    async fn pulihkan_butuh_superadmin_konfirmasi_dan_file_dump(db: PgPool) {
        buat_user(&db, "a@x.id", "superadmin").await;
        let p = buat_user(&db, "p@x.id", "owner").await;
        buat_tenant(&db, "W", p).await;
        let (admin, pemilik) = (masuk(&db, "a@x.id").await, masuk(&db, "p@x.id").await);
        let kirim_pulih = |cookie: String, konfirmasi: Option<&'static str>, isi: &'static [u8]| {
            let db = db.clone();
            async move {
                let mut h = vec![("cookie".to_string(), format!("sesi={cookie}"))];
                if let Some(k) = konfirmasi {
                    h.push(("x-konfirmasi".into(), k.into()));
                }
                let app = crate::app(AppState::baru(db, false), "/tidak-ada");
                let (st, _, b) = kirim_mentah(
                    app,
                    "POST",
                    "/api/v1/admin/sistem/pulihkan",
                    isi.to_vec(),
                    h,
                )
                .await;
                (
                    st,
                    b["error"]["kode"].as_str().unwrap_or_default().to_string(),
                )
            }
        };
        assert_eq!(
            kirim_pulih(pemilik, Some("PULIHKAN"), b"PGDMP").await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            kirim_pulih(admin.clone(), None, b"PGDMP").await,
            (StatusCode::BAD_REQUEST, "KONFIRMASI_DIPERLUKAN".into())
        );
        assert_eq!(
            kirim_pulih(admin.clone(), Some("pulihkan"), b"PGDMP")
                .await
                .0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            kirim_pulih(admin, Some("PULIHKAN"), b"DROP TABLE users;").await,
            (StatusCode::UNPROCESSABLE_ENTITY, "BUKAN_CADANGAN".into())
        );
        let jumlah: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(jumlah, 2, "database tidak tersentuh");
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn hanya_superadmin_dan_log_tersimpan_bisa_dicari_lalu_dihapus(db: PgPool) {
        buat_user(&db, "a@x.id", "superadmin").await;
        let p = buat_user(&db, "p@x.id", "owner").await;
        buat_tenant(&db, "W", p).await;
        let (admin, pemilik) = (masuk(&db, "a@x.id").await, masuk(&db, "p@x.id").await);
        for path in ["status", "log", "cadangan"] {
            let url = format!("/api/v1/admin/sistem/{path}");
            assert_eq!(
                kirim(&db, "GET", &url, json!(null), Some(&pemilik)).await.0,
                StatusCode::FORBIDDEN,
                "{path}"
            );
            assert_eq!(
                kirim(&db, "GET", &url, json!(null), None).await.0,
                StatusCode::UNAUTHORIZED,
                "{path}"
            );
        }
        sqlx::query("INSERT INTO log_sistem (tingkat, sumber, pesan) VALUES ('ERROR', 'usaha_pusat::api', 'galat database: putus'), ('WARN', 'x', 'lambat')")
            .execute(&db)
            .await
            .unwrap();
        let (st, _, b) = kirim(
            &db,
            "GET",
            "/api/v1/admin/sistem/status",
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{b}");
        assert_eq!(b["data"]["versi"], env!("CARGO_PKG_VERSION"));
        assert_eq!(b["data"]["database"]["galat_24_jam"], 1);
        assert_eq!(b["data"]["database"]["baris"]["pengguna"], 2);
        assert!(b["data"]["database"]["tabel_terbesar"]
            .as_array()
            .is_some_and(|t| !t.is_empty()));
        let (_, _, b) = kirim(
            &db,
            "GET",
            "/api/v1/admin/sistem/log?tingkat=ERROR&cari=putus",
            json!(null),
            Some(&admin),
        )
        .await;
        let isi = b["data"]["tersimpan"].as_array().unwrap();
        assert_eq!(
            (isi.len(), isi[0]["sumber"].as_str()),
            (1, Some("usaha_pusat::api"))
        );
        let id = isi[0]["id"].as_i64().unwrap();
        sqlx::query(
            "UPDATE log_sistem SET konteks = '{\"jejak\":\"0: main\",\"kode\":7}' WHERE id = $1",
        )
        .bind(id)
        .execute(&db)
        .await
        .unwrap();
        let (_, _, b) = kirim(
            &db,
            "GET",
            "/api/v1/admin/sistem/log?tingkat=ERROR",
            json!(null),
            Some(&admin),
        )
        .await;
        let e = &b["data"]["tersimpan"][0];
        assert_eq!(
            (e["ada_jejak"].as_bool(), e["konteks"].get("jejak")),
            (Some(true), None),
            "jejak hanya di detail"
        );
        let (st, _, b) = kirim(
            &db,
            "GET",
            &format!("/api/v1/admin/sistem/log/{id}"),
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(
            (st, b["data"]["konteks"]["jejak"].as_str()),
            (StatusCode::OK, Some("0: main"))
        );
        let (st, _, _) = kirim(
            &db,
            "GET",
            "/api/v1/admin/sistem/log/999999",
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (st, _, b) = kirim(
            &db,
            "GET",
            "/api/v1/admin/sistem/metrik",
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(
            (st, b["data"]["interval_detik"].as_u64()),
            (StatusCode::OK, Some(5))
        );
        assert_eq!(b["data"]["seri"][0]["bahaya"], 85);
        for path in ["log/berkas", "metrik", &format!("log/{id}")] {
            let url = format!("/api/v1/admin/sistem/{path}");
            assert_eq!(
                kirim(&db, "GET", &url, json!(null), Some(&pemilik)).await.0,
                StatusCode::FORBIDDEN,
                "{path}"
            );
        }
        let (st, _, b) = kirim(
            &db,
            "DELETE",
            "/api/v1/admin/sistem/log",
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(
            (st, b["data"]["dihapus"].as_u64()),
            (StatusCode::OK, Some(2))
        );
    }

    #[test]
    fn alat_pg_mengikuti_versi_database() {
        let akar = std::env::temp_dir().join(format!("pg-alat-{}", std::process::id()));
        for v in ["9", "16", "17", "18", "abc"] {
            std::fs::create_dir_all(akar.join(v).join("bin")).unwrap();
        }
        for v in ["9", "16", "17", "18"] {
            std::fs::write(akar.join(v).join("bin/pg_dump"), "").unwrap();
        }
        let p = |v: &str| akar.join(v).join("bin/pg_dump");
        assert_eq!(
            pilih_alat(&akar, "pg_dump", Some(17)),
            p("17"),
            "versi sama"
        );
        std::fs::remove_file(p("17")).unwrap();
        assert_eq!(
            pilih_alat(&akar, "pg_dump", Some(17)),
            p("18"),
            "terdekat lebih baru"
        );
        assert_eq!(
            pilih_alat(&akar, "pg_dump", Some(19)),
            p("18"),
            "tidak ada yang cukup baru"
        );
        assert_eq!(pilih_alat(&akar, "pg_dump", None), p("18"));
        assert_eq!(
            pilih_alat(&akar, "psql", Some(17)),
            std::path::PathBuf::from("psql")
        );
        std::fs::remove_dir_all(&akar).unwrap();
    }

    #[test]
    fn baris_laravel_berisi_tingkat_konteks_dan_jejak() {
        let e = json!({"waktu": "2026-12-17T10:00:00Z", "tingkat": "ERROR", "sumber": "panic", "pesan": "boom",
                       "konteks": {"jejak": "0: main\n1: run", "lokasi": "a.rs:3"}});
        assert_eq!(
            baris_laravel(&e),
            "[2026-12-17 10:00:00] production.ERROR: boom {\"lokasi\":\"a.rs:3\"} {\"sumber\":\"panic\"}\n[stacktrace]\n0: main\n1: run\n"
        );
    }

    #[test]
    fn lapisan_menyimpan_info_ke_memori_dan_peringatan_ke_saluran() {
        use tracing_subscriber::layer::SubscriberExt;
        let mut rx = saluran();
        let langganan = tracing_subscriber::registry().with(LapisanLog);
        tracing::subscriber::with_default(langganan, || {
            tracing::info!(kode = 7, "server mulai");
            tracing::debug!("tidak dicatat");
            tracing::warn!("disk hampir penuh");
        });
        let terbaru = TERBARU.lock().unwrap();
        assert!(
            terbaru
                .iter()
                .any(|l| l["pesan"] == "server mulai" && l["konteks"]["kode"] == 7),
            "{terbaru:?}"
        );
        assert!(!terbaru.iter().any(|l| l["pesan"] == "tidak dicatat"));
        let (tingkat, _, pesan, _) = rx.try_recv().unwrap();
        assert_eq!(
            (tingkat.as_str(), pesan.as_str()),
            ("WARN", "disk hampir penuh")
        );
    }
}
