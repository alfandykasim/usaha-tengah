//! Pemantauan production untuk superadmin tanpa terminal: status server, log, dan unduh cadangan database.
//! Peringatan/galat disimpan di tabel `log_sistem` (bertahan saat restart, dihapus otomatis setelah 30 hari);
//! log terbaru (INFO ke atas) disimpan di memori. Kontrak: docs/api/admin.md.
use std::{
    collections::VecDeque,
    sync::{LazyLock, Mutex, OnceLock},
    time::Instant,
};

use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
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
static KIRIM: OnceLock<UnboundedSender<(String, String, String)>> = OnceLock::new();
static MULAI: LazyLock<(Instant, String)> = LazyLock::new(|| (Instant::now(), waktu_kini()));

fn waktu_kini() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

struct Isi(String);
impl tracing::field::Visit for Isi {
    fn record_debug(&mut self, f: &Field, v: &dyn std::fmt::Debug) {
        if f.name() == "message" {
            self.0.insert_str(0, &format!("{v:?}"));
        } else {
            self.0.push_str(&format!(" {}={v:?}", f.name()));
        }
    }
    fn record_str(&mut self, f: &Field, v: &str) {
        if f.name() == "message" {
            self.0.insert_str(0, v);
        } else {
            self.0.push_str(&format!(" {}={v}", f.name()));
        }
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
        let mut isi = Isi(String::new());
        event.record(&mut isi);
        let (tingkat, sumber) = (m.level().to_string(), m.target().to_string());
        if let Ok(mut d) = TERBARU.lock() {
            if d.len() >= MAKS_TERBARU {
                d.pop_front();
            }
            d.push_back(json!({ "waktu": waktu_kini(), "tingkat": tingkat, "sumber": sumber, "pesan": isi.0 }));
        }
        if *m.level() <= Level::WARN {
            if let Some(k) = KIRIM.get() {
                let _ = k.send((tingkat, sumber, isi.0));
            }
        }
    }
}

/// Dipanggil sekali saat start, sebelum tracing dipasang; penerimanya diberikan ke `simpan_log`.
pub fn saluran() -> UnboundedReceiver<(String, String, String)> {
    LazyLock::force(&MULAI);
    let (tx, rx) = unbounded_channel();
    let _ = KIRIM.set(tx);
    // Panic juga tercatat, bukan hanya di stdout.
    let bawaan = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(target: "panic", "{info}");
        bawaan(info);
    }));
    rx
}

/// Penulis latar belakang. Galatnya hanya ke stderr (bukan tracing) supaya tidak berputar.
pub async fn simpan_log(db: sqlx::PgPool, mut rx: UnboundedReceiver<(String, String, String)>) {
    let mut n = 0u32;
    while let Some((tingkat, sumber, pesan)) = rx.recv().await {
        let pesan: String = pesan.chars().take(4000).collect();
        if let Err(e) =
            sqlx::query("INSERT INTO log_sistem (tingkat, sumber, pesan) VALUES ($1, $2, $3)")
                .bind(&tingkat)
                .bind(&sumber)
                .bind(&pesan)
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

fn memori_mb() -> Option<f64> {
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
           'peringatan_24_jam', (SELECT count(*) FROM log_sistem WHERE tingkat = 'WARN' AND waktu > now() - interval '24 hours'))",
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
                  'tingkat', tingkat, 'sumber', sumber, 'pesan', pesan) ORDER BY id DESC), '[]'::json)
         FROM (SELECT * FROM log_sistem WHERE ($1::text IS NULL OR tingkat = $1)
               AND ($2::text IS NULL OR pesan ILIKE '%' || $2 || '%' OR sumber ILIKE '%' || $2 || '%')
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

/// Cadangan penuh (`pg_dump` format custom) untuk diunduh; pulihkan dengan `pg_restore` (docs/operasi.md).
/// shortcut: isi dump ditampung di memori sebelum dikirim; ganti ke streaming bila database sudah ratusan MB.
async fn cadangan(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
) -> Result<Response, ApiError> {
    const TIDAK_TERSEDIA: ApiError = ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "CADANGAN_GAGAL",
        "Cadangan database gagal dibuat. Lihat log sistem untuk rinciannya.",
    );
    let url = std::env::var("DATABASE_URL").map_err(|_| TIDAK_TERSEDIA)?;
    let hasil = tokio::process::Command::new("pg_dump")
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
    catat(
        &s.db,
        Some(admin.user_id),
        "sistem.cadangan",
        None,
        json!({ "byte": hasil.stdout.len() }),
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
        hasil.stdout,
    )
        .into_response())
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/sistem/status", get(status))
        .route("/admin/sistem/log", get(log).delete(hapus_log))
        .route("/admin/sistem/cadangan", get(cadangan))
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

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
            terbaru.iter().any(|l| l["pesan"] == "server mulai kode=7"),
            "{terbaru:?}"
        );
        assert!(!terbaru.iter().any(|l| l["pesan"] == "tidak dicatat"));
        let (tingkat, _, pesan) = rx.try_recv().unwrap();
        assert_eq!(
            (tingkat.as_str(), pesan.as_str()),
            ("WARN", "disk hampir penuh")
        );
    }
}
