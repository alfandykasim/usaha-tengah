//! Pemasang pertama kali. Bila `DATABASE_URL` tidak ada dan belum ada konfigurasi tersimpan, server berjalan dalam mode
//! pemasang: halaman instalasi meminta alamat database (Supabase atau PostgreSQL sendiri), menguji koneksi, menjalankan
//! migrasi, membuat superadmin pertama, menyimpan alamat ke `KONFIGURASI_DIR/konfigurasi.json`, lalu mode normal
//! dilanjutkan di proses yang sama. Semua endpoint dijaga token pemasangan (`TOKEN_PASANG`, atau acak dan dicetak di log).
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
    time::Duration,
};

use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use tokio::sync::{oneshot, Mutex};

const HALAMAN: &str = include_str!("pasang.html");
/// Salah token sebanyak ini mengunci pemasang sampai server dijalankan ulang.
const MAKS_SALAH: u32 = 10;

fn folder() -> PathBuf {
    std::env::var("KONFIGURASI_DIR").map_or_else(|_| PathBuf::from("data"), PathBuf::from)
}

/// Alamat database yang tersimpan oleh pemasang, bila ada.
pub fn baca_url() -> Option<String> {
    baca_url_di(&folder())
}

fn baca_url_di(dir: &Path) -> Option<String> {
    let teks = std::fs::read_to_string(dir.join("konfigurasi.json")).ok()?;
    let v: Value = serde_json::from_str(&teks).ok()?;
    v["database_url"].as_str().filter(|u| !u.is_empty()).map(String::from)
}

fn tulis_url_di(dir: &Path, url: &str) -> std::io::Result<()> {
    use std::io::Write;
    std::fs::create_dir_all(dir)?;
    let mut opsi = std::fs::OpenOptions::new();
    opsi.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opsi, 0o600);
    let mut f = opsi.open(dir.join("konfigurasi.json"))?;
    f.write_all(json!({ "database_url": url }).to_string().as_bytes())
}

/// Memeriksa dan melengkapi alamat database: harus `postgresql://`, Supabase tidak boleh lewat transaction pooler
/// (port 6543; SQLx memakai prepared statement), dan TLS diwajibkan untuk Supabase atau bila diminta.
fn siapkan_url(jenis: &str, url: &str, ssl: bool) -> Result<String, String> {
    let url = url.trim();
    if !(url.starts_with("postgresql://") || url.starts_with("postgres://")) {
        return Err("Alamat harus diawali postgresql://".into());
    }
    if url.contains("[YOUR-PASSWORD]") {
        return Err("Ganti [YOUR-PASSWORD] dengan kata sandi database Anda.".into());
    }
    let tanpa_kueri = url.split('?').next().unwrap_or(url);
    let host_port = tanpa_kueri.rsplit('@').next().unwrap_or(tanpa_kueri);
    if jenis == "supabase" && host_port.split('/').next().is_some_and(|h| h.ends_with(":6543")) {
        return Err("Pakai koneksi langsung atau Session pooler (port 5432), bukan Transaction pooler (port 6543).".into());
    }
    let mut url = url.to_string();
    if (jenis == "supabase" || ssl) && !url.contains("sslmode=") {
        url.push(if url.contains('?') { '&' } else { '?' });
        url.push_str("sslmode=require");
    }
    Ok(url)
}

async fn sambung(url: &str) -> Result<PgPool, String> {
    PgPoolOptions::new()
        .max_connections(2)
        .acquire_timeout(Duration::from_secs(10))
        .connect(url)
        .await
        // Pesan galat sqlx tidak memuat kata sandi; alamatnya tetap dibuang agar tidak bocor ke halaman.
        .map_err(|e| format!("Tidak bisa terhubung ke database: {}", e.to_string().replace(url, "(alamat)")))
}

async fn ada_superadmin(db: &PgPool) -> bool {
    let ada_tabel: bool = sqlx::query_scalar("SELECT to_regclass('public.users') IS NOT NULL").fetch_one(db).await.unwrap_or(false);
    ada_tabel && sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE role = 'superadmin')").fetch_one(db).await.unwrap_or(false)
}

struct Pemasang {
    token: String,
    salah: AtomicU32,
    selesai: Mutex<Option<oneshot::Sender<String>>>,
    folder: PathBuf,
}

#[derive(Deserialize)]
struct Minta {
    token: String,
    #[serde(default)]
    jenis: String,
    url: String,
    #[serde(default)]
    ssl: bool,
    #[serde(default)]
    email: String,
    #[serde(default)]
    sandi: String,
}

fn galat(status: StatusCode, kode: &str, pesan: &str) -> Response {
    (status, Json(json!({ "error": { "kode": kode, "pesan": pesan } }))).into_response()
}

fn sama(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

impl Pemasang {
    fn periksa_token(&self, token: &str) -> Result<(), Response> {
        if self.salah.load(Ordering::Relaxed) >= MAKS_SALAH {
            return Err(galat(StatusCode::TOO_MANY_REQUESTS, "TERKUNCI", "Terlalu banyak token salah. Jalankan ulang server untuk mencoba lagi."));
        }
        if !sama(token.trim(), &self.token) {
            self.salah.fetch_add(1, Ordering::Relaxed);
            return Err(galat(StatusCode::FORBIDDEN, "TOKEN_SALAH", "Token pemasangan salah. Lihat log server atau variabel TOKEN_PASANG."));
        }
        Ok(())
    }
}

async fn uji(State(p): State<Arc<Pemasang>>, Json(m): Json<Minta>) -> Response {
    if let Err(r) = p.periksa_token(&m.token) {
        return r;
    }
    let url = match siapkan_url(&m.jenis, &m.url, m.ssl) {
        Ok(u) => u,
        Err(e) => return galat(StatusCode::UNPROCESSABLE_ENTITY, "ALAMAT_TIDAK_VALID", &e),
    };
    match sambung(&url).await {
        Ok(db) => Json(json!({ "data": { "tersambung": true, "ada_superadmin": ada_superadmin(&db).await } })).into_response(),
        Err(e) => galat(StatusCode::UNPROCESSABLE_ENTITY, "KONEKSI_GAGAL", &e),
    }
}

async fn simpan(State(p): State<Arc<Pemasang>>, Json(m): Json<Minta>) -> Response {
    if let Err(r) = p.periksa_token(&m.token) {
        return r;
    }
    let url = match siapkan_url(&m.jenis, &m.url, m.ssl) {
        Ok(u) => u,
        Err(e) => return galat(StatusCode::UNPROCESSABLE_ENTITY, "ALAMAT_TIDAK_VALID", &e),
    };
    let db = match sambung(&url).await {
        Ok(db) => db,
        Err(e) => return galat(StatusCode::UNPROCESSABLE_ENTITY, "KONEKSI_GAGAL", &e),
    };
    // Database yang sudah punya superadmin dipakai apa adanya; selain itu superadmin pertama wajib dibuat.
    let butuh_akun = !ada_superadmin(&db).await;
    let email = m.email.trim().to_lowercase();
    if butuh_akun && (!email.contains('@') || m.sandi.len() < 8) {
        return galat(StatusCode::UNPROCESSABLE_ENTITY, "AKUN_TIDAK_VALID", "Isi email superadmin dan kata sandi minimal 8 karakter.");
    }
    if let Err(e) = sqlx::migrate!("../migrations").run(&db).await {
        tracing::error!("migrasi dari pemasang gagal: {e}");
        return galat(StatusCode::INTERNAL_SERVER_ERROR, "MIGRASI_GAGAL", "Migrasi database gagal. Pastikan database kosong atau milik aplikasi ini; lihat log server.");
    }
    if butuh_akun {
        let hasil = sqlx::query("INSERT INTO users (email, password_hash, role) VALUES ($1, $2, 'superadmin')")
            .bind(&email)
            .bind(crate::auth::hash_kata_sandi(&m.sandi))
            .execute(&db)
            .await;
        if let Err(e) = hasil {
            tracing::error!("membuat superadmin dari pemasang gagal: {e}");
            return galat(StatusCode::INTERNAL_SERVER_ERROR, "AKUN_GAGAL", "Gagal membuat superadmin. Lihat log server.");
        }
    }
    if let Err(e) = tulis_url_di(&p.folder, &url) {
        tracing::error!("menyimpan konfigurasi gagal: {e}");
        return galat(StatusCode::INTERNAL_SERVER_ERROR, "SIMPAN_GAGAL", "Gagal menyimpan konfigurasi. Pastikan KONFIGURASI_DIR bisa ditulis (pasang sebagai volume).");
    }
    if let Some(kirim) = p.selesai.lock().await.take() {
        let _ = kirim.send(url);
    }
    Json(json!({ "data": { "selesai": true } })).into_response()
}

/// Menjalankan pemasang di port yang akan dipakai server, lalu mengembalikan alamat database begitu pemasangan selesai.
pub async fn jalankan(port: &str) -> String {
    let token = std::env::var("TOKEN_PASANG")
        .ok()
        .filter(|t| t.len() >= 8)
        .unwrap_or_else(|| crate::auth::token_acak()[..32].to_string());
    eprintln!("\n=== MODE PEMASANG ===\nDATABASE_URL belum diisi. Buka http://<alamat-server>:{port}/ lalu masukkan token:\n{token}\n");
    tracing::warn!("mode pemasang aktif: buka halaman instalasi dan masukkan token yang dicetak di stderr");
    let (kirim, terima) = oneshot::channel();
    let pemasang = Arc::new(Pemasang { token, salah: AtomicU32::new(0), selesai: Mutex::new(Some(kirim)), folder: folder() });
    let app = Router::new()
        .route("/health", get(|| async { Json(json!({ "data": { "status": "pasang" } })) }))
        .route("/pasang/uji", post(uji))
        .route("/pasang/simpan", post(simpan))
        .fallback(|| async { Html(HALAMAN) })
        .with_state(pemasang);
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await.expect("gagal membuka port");
    let url = std::sync::Arc::new(std::sync::Mutex::new(None::<String>));
    let hasil = url.clone();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            if let Ok(u) = terima.await {
                *hasil.lock().unwrap() = Some(u);
            }
        })
        .await
        .expect("pemasang berhenti");
    let u = url.lock().unwrap().take().expect("pemasangan tidak selesai");
    u
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[test]
    fn siapkan_url_memeriksa_dan_melengkapi() {
        assert!(siapkan_url("postgres", "mysql://x", false).is_err());
        assert!(siapkan_url("supabase", "postgresql://postgres:[YOUR-PASSWORD]@db.x.supabase.co:5432/postgres", false).is_err());
        assert!(siapkan_url("supabase", "postgresql://u:p@aws-0.pooler.supabase.com:6543/postgres", false).is_err());
        assert_eq!(
            siapkan_url("supabase", "postgresql://u:p@db.x.supabase.co:5432/postgres", false).unwrap(),
            "postgresql://u:p@db.x.supabase.co:5432/postgres?sslmode=require"
        );
        assert_eq!(siapkan_url("postgres", "postgresql://u:p@h/d?x=1", true).unwrap(), "postgresql://u:p@h/d?x=1&sslmode=require");
        assert_eq!(siapkan_url("postgres", "postgresql://u:p@h/d?sslmode=disable", true).unwrap(), "postgresql://u:p@h/d?sslmode=disable");
        assert_eq!(siapkan_url("postgres", " postgresql://u:p@h:5432/d ", false).unwrap(), "postgresql://u:p@h:5432/d");
        // Kata sandi yang memuat ':6543' tidak boleh dianggap port.
        assert!(siapkan_url("supabase", "postgresql://u:a:6543@db.x.supabase.co:5432/postgres", false).is_ok());
    }

    #[test]
    fn konfigurasi_tersimpan_dan_terbaca() {
        let dir = std::env::temp_dir().join(format!("usaha-konfig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(baca_url_di(&dir), None);
        tulis_url_di(&dir, "postgresql://u:p@h/d").unwrap();
        assert_eq!(baca_url_di(&dir).as_deref(), Some("postgresql://u:p@h/d"));
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(dir.join("konfigurasi.json")).unwrap().permissions()) & 0o777, 0o600);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    async fn kirim(p: Arc<Pemasang>, jalur: &str, token: &str, url: &str) -> (StatusCode, String) {
        let app = Router::new().route("/pasang/uji", post(uji)).route("/pasang/simpan", post(simpan)).with_state(p);
        let badan = json!({ "token": token, "url": url, "jenis": "postgres" }).to_string();
        let res = app
            .oneshot(Request::post(jalur).header("content-type", "application/json").body(Body::from(badan)).unwrap())
            .await
            .unwrap();
        let s = res.status();
        (s, String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
    }

    #[tokio::test]
    async fn token_salah_ditolak_lalu_terkunci() {
        let (kirim_selesai, _terima) = oneshot::channel();
        let p = Arc::new(Pemasang { token: "rahasia-benar".into(), salah: AtomicU32::new(0), selesai: Mutex::new(Some(kirim_selesai)), folder: std::env::temp_dir() });
        for jalur in ["/pasang/uji", "/pasang/simpan"] {
            let (st, body) = kirim(p.clone(), jalur, "salah", "postgresql://u:p@h/d").await;
            assert_eq!(st, StatusCode::FORBIDDEN, "{body}");
        }
        // Token benar tetap diperiksa alamatnya.
        assert_eq!(kirim(p.clone(), "/pasang/uji", "rahasia-benar", "mysql://x").await.0, StatusCode::UNPROCESSABLE_ENTITY);
        for _ in 0..MAKS_SALAH {
            kirim(p.clone(), "/pasang/uji", "salah", "x").await;
        }
        assert_eq!(kirim(p.clone(), "/pasang/uji", "rahasia-benar", "postgresql://u:p@h/d").await.0, StatusCode::TOO_MANY_REQUESTS);
    }
}
