mod admin;
mod admin_pengguna;
mod api;
mod aplikasi;
mod audit;
mod auth;
mod batas;
mod devlogin;
mod dua_langkah;
mod ekspor_usaha;
mod email;
mod impersonate;
mod kredensial;
mod landing;
mod laporan;
mod lisensi;
mod media;
mod metrik;
mod otomatis;
mod pasang;
mod paket;
mod pantau;
mod pembaruan;
mod pengaturan;
mod pengguna;
mod ringkasan;
mod seed;
mod sinkron;
mod sistem;
mod system_settings;
#[cfg(test)]
mod tes_util;

use std::sync::Arc;

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde_json::json;
use sqlx::PgPool;
use tower_http::services::{ServeDir, ServeFile};

use api::{ok, TIDAK_DITEMUKAN};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    /// Cookie sesi diberi `Secure` bila PUBLIC_URL memakai https.
    pub secure: bool,
    /// Kunci publik pemeriksa serial.
    /// shortcut: satu kunci; jadi daftar kunci bila penerbitan di web (opsi B) dipilih.
    pub kunci_serial: [u8; 32],
    /// Kunci privat penerbit serial (opsional); tombol "Buat serial" di web mati bila kosong.
    pub kunci_penerbit: Option<[u8; 32]>,
    /// Rentang `X-Skema-Versi` (versi skema database lokal UsahaKu) yang diterima sinkron.
    pub rentang_skema: (i64, i64),
    pembatas: Arc<auth::PembatasLogin>,
    laju: Arc<batas::PembatasLaju>,
    /// Percayai `X-Forwarded-For` (entri paling kanan) untuk alamat klien; hanya bila ada reverse proxy.
    pub proxy_terpercaya: bool,
    /// Login dev tanpa kata sandi (P20); hanya bisa menyala lewat `devlogin::aktif`.
    pub dev_login: bool,
    hash_palsu: Arc<String>,
    sinkron_key: Option<Arc<kredensial::SinkronKey>>,
}

impl AppState {
    pub fn baru(db: PgPool, secure: bool) -> Self {
        Self {
            db,
            secure,
            kunci_serial: usahaku_protocol::serial::PUBLIC_KEY,
            kunci_penerbit: None,
            rentang_skema: (1, 1000),
            pembatas: Arc::default(),
            laju: Arc::default(),
            proxy_terpercaya: false,
            dev_login: false,
            sinkron_key: None,
            hash_palsu: Arc::new(auth::hash_kata_sandi("hash-palsu")),
        }
    }
}

async fn health(State(state): State<AppState>) -> (StatusCode, Json<serde_json::Value>) {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => (StatusCode::OK, ok(json!({ "status": "ok", "db": "ok" }))),
        Err(e) => {
            tracing::error!("health: database tidak terjangkau: {e}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                ok(json!({ "status": "error", "db": "error" })),
            )
        }
    }
}

/// Rute API plus berkas statis web; rute web tak dikenal jatuh ke index.html (SPA), rute `/api` tak dikenal 404 JSON.
fn app(state: AppState, web_dir: &str) -> Router {
    let spa = ServeDir::new(web_dir).fallback(ServeFile::new(format!("{web_dir}/index.html")));
    let api = auth::routes()
        .merge(devlogin::routes())
        .merge(dua_langkah::routes())
        .merge(admin::routes())
        .merge(paket::routes())
        .merge(system_settings::routes())
        .merge(email::routes())
        .merge(aplikasi::routes())
        .merge(pembaruan::routes())
        .merge(sistem::routes())
        .merge(admin_pengguna::routes())
        .merge(pantau::routes())
        .merge(audit::routes())
        .merge(impersonate::routes())
        .merge(lisensi::routes())
        .merge(sinkron::routes())
        .merge(laporan::routes())
        .merge(media::routes())
        .merge(ekspor_usaha::routes())
        .merge(pengguna::routes())
        .merge(pengaturan::routes())
        .merge(kredensial::routes())
        .merge(landing::routes())
        .fallback(|| async { TIDAK_DITEMUKAN });
    Router::new()
        .route("/health", get(health))
        .nest(usahaku_protocol::api::API_PREFIX, api)
        .nest(
            "/api/v2",
            sinkron::routes_v2().merge(media::routes_v2()).fallback(|| async { TIDAK_DITEMUKAN }),
        )
        .fallback_service(spa)
        .with_state(state)
}

/// Satu baris dari stdin. Di terminal interaktif kata sandi diminta dua kali tanpa tampil di layar (via `stty`, hanya Unix)
/// supaya salah ketik tidak mengunci akun; lewat pipe cukup satu baris.
fn baca_kata_sandi() -> String {
    use std::io::{IsTerminal, Write};
    let baca = || {
        let mut k = String::new();
        std::io::stdin().read_line(&mut k).expect("gagal membaca kata sandi");
        k.trim_end_matches(['\r', '\n']).to_string()
    };
    if !std::io::stdin().is_terminal() {
        return baca();
    }
    let stty = |arg: &str| {
        let _ = std::process::Command::new("stty").arg(arg).status();
    };
    let tanya = |label: &str| {
        print!("{label}: ");
        let _ = std::io::stdout().flush();
        stty("-echo");
        let k = baca();
        stty("echo");
        println!();
        k
    };
    let pertama = tanya("Kata sandi");
    if tanya("Ulangi kata sandi") != pertama {
        eprintln!("kata sandi dan ulangannya tidak sama");
        std::process::exit(1);
    }
    pertama
}

/// `usaha-pusat buat-superadmin <email>`: kata sandi dibaca dari baris pertama stdin.
async fn buat_superadmin(db: &PgPool, email: &str) {
    let kata = baca_kata_sandi();
    let kata = kata.as_str();
    assert!(kata.len() >= 8, "kata sandi minimal 8 karakter");
    let hasil =
        sqlx::query("INSERT INTO users (email, password_hash, role) VALUES ($1, $2, 'superadmin')")
            .bind(email.trim().to_lowercase())
            .bind(auth::hash_kata_sandi(kata))
            .execute(db)
            .await;
    match hasil {
        Ok(_) => println!("superadmin dibuat: {email}"),
        Err(e) => {
            eprintln!("gagal membuat superadmin: {e}");
            std::process::exit(1);
        }
    }
}

/// `usaha-pusat reset-sandi <email>`: mengganti kata sandi akun mana pun (mis. superadmin yang lupa dan SMTP belum aktif)
/// dan mengakhiri semua sesinya. Kata sandi diminta seperti `buat-superadmin`.
async fn reset_sandi(db: &PgPool, email: &str) {
    let kata = baca_kata_sandi();
    if !(8..=1024).contains(&kata.len()) {
        eprintln!("kata sandi minimal 8 karakter");
        std::process::exit(1);
    }
    let id: Option<uuid::Uuid> = sqlx::query_scalar("UPDATE users SET password_hash = $2 WHERE email = $1 RETURNING id")
        .bind(email.trim().to_lowercase())
        .bind(auth::hash_kata_sandi(&kata))
        .fetch_optional(db)
        .await
        .expect("gagal mengganti kata sandi");
    let Some(id) = id else {
        eprintln!("akun tidak ditemukan: {email}");
        std::process::exit(1);
    };
    sqlx::query("DELETE FROM sesi WHERE user_id = $1").bind(id).execute(db).await.expect("gagal mengakhiri sesi");
    audit::catat(db, None, "pengguna.sandi_reset", Some(id.to_string()), json!({ "lewat": "cli" }), "cli")
        .await
        .expect("gagal mencatat audit");
    println!("kata sandi diganti, semua sesi diakhiri: {email}");
}

/// `usaha-pusat reset-2fa <email>`: mematikan verifikasi dua langkah akun yang kehilangan aplikasi autentikatornya
/// (termasuk superadmin, yang tidak bisa direset dari web).
async fn reset_dua_langkah(db: &PgPool, email: &str) {
    let id: Option<uuid::Uuid> = sqlx::query_scalar(
        "UPDATE users SET totp_aktif = false, totp_rahasia = NULL, totp_langkah = 0, kode_cadangan = '{}' WHERE email = $1 RETURNING id",
    )
    .bind(email.trim().to_lowercase())
    .fetch_optional(db)
    .await
    .expect("gagal mereset verifikasi dua langkah");
    let Some(id) = id else {
        eprintln!("akun tidak ditemukan: {email}");
        std::process::exit(1);
    };
    audit::catat(
        db,
        None,
        "pengguna.2fa_reset",
        Some(id.to_string()),
        json!({ "lewat": "cli" }),
        "cli",
    )
    .await
    .expect("gagal mencatat audit");
    println!("verifikasi dua langkah dimatikan: {email}");
}

#[tokio::main]
async fn main() {
    // `.env` opsional untuk pengembangan lokal; variabel yang sudah ada di lingkungan tidak ditimpa.
    let _ = dotenvy::dotenv();
    // stdout mengikuti RUST_LOG; salinan INFO ke atas untuk menu Sistem & log (WARN/ERROR juga ke database).
    let log_rx = sistem::saluran();
    {
        use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, Layer};
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::fmt::layer()
                    .with_filter(tracing_subscriber::EnvFilter::from_default_env()),
            )
            .with(sistem::LapisanLog)
            .init();
    }
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    // Urutan: DATABASE_URL, lalu konfigurasi dari pemasang, lalu mode pemasang (hanya tanpa perintah CLI).
    let database_url = match std::env::var("DATABASE_URL").ok().filter(|u| !u.is_empty()).or_else(pasang::baca_url) {
        Some(u) => u,
        None if std::env::args().len() > 1 => panic!("DATABASE_URL belum diisi"),
        None => pasang::jalankan(&port).await,
    };
    let pool = sqlx::PgPool::connect(&database_url)
        .await
        .expect("gagal terhubung ke database");
    sqlx::migrate!("../migrations")
        .run(&pool)
        .await
        .expect("migrasi gagal");

    let args: Vec<String> = std::env::args().collect();
    if let [_, perintah, email] = args.as_slice() {
        if perintah == "buat-superadmin" {
            return buat_superadmin(&pool, email).await;
        }
        if perintah == "reset-sandi" {
            return reset_sandi(&pool, email).await;
        }
        if perintah == "reset-2fa" {
            return reset_dua_langkah(&pool, email).await;
        }
    }
    if args.get(1).is_some_and(|a| a == "seed-dev") {
        assert!(
            !std::env::var("PUBLIC_URL").is_ok_and(|u| u.starts_with("https://")),
            "seed-dev hanya untuk pengembangan (PUBLIC_URL https terdeteksi)"
        );
        let baru = seed::seed_dev(&pool).await.expect("seed gagal");
        println!(
            "{}\nsuperadmin: {} / {}\npemilik: {} / {}",
            if baru {
                "data contoh dibuat"
            } else {
                "data contoh sudah ada"
            },
            seed::SUPERADMIN.0,
            seed::SUPERADMIN.1,
            seed::PEMILIK.0,
            seed::PEMILIK.1
        );
        return;
    }

    let web_dir = std::env::var("WEB_DIR").unwrap_or_else(|_| "web/dist".into());
    let secure = std::env::var("PUBLIC_URL").is_ok_and(|u| u.starts_with("https://"));
    let mut state = AppState::baru(pool, secure);
    if let Ok(value) = std::env::var("KUNCI_ENKRIPSI_SINKRON") {
        if !value.is_empty() {
            let key =
                kredensial::SinkronKey::parse(&value).unwrap_or_else(|message| panic!("{message}"));
            assert!(
                kredensial::backfill(&state.db, &key).await.is_ok(),
                "gagal mengisi Secret Key usaha"
            );
            state.sinkron_key = Some(Arc::new(key));
        }
    }
    if let Ok(value) = std::env::var("KUNCI_PENERBIT_SERIAL") {
        if !value.is_empty() {
            let seed = kredensial::hex32(&value).unwrap_or_else(|| {
                panic!("KUNCI_PENERBIT_SERIAL harus berisi 64 karakter heksadesimal.")
            });
            assert!(
                ed25519_dalek::SigningKey::from_bytes(&seed).verifying_key().to_bytes() == state.kunci_serial,
                "KUNCI_PENERBIT_SERIAL tidak cocok dengan kunci publik aplikasi; serial yang dibuat akan ditolak."
            );
            state.kunci_penerbit = Some(seed);
        }
    }
    let dev = std::env::var("DEV_LOGIN").ok();
    state.dev_login = devlogin::aktif(dev.as_deref(), secure);
    if dev.as_deref() == Some("1") && !state.dev_login {
        tracing::warn!("DEV_LOGIN=1 diabaikan karena PUBLIC_URL memakai https");
    }
    state.proxy_terpercaya = std::env::var("PROXY_TERPERCAYA").is_ok_and(|v| v == "true");
    let dari_env = |nama: &str, bawaan: i64| {
        std::env::var(nama)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(bawaan)
    };
    state.rentang_skema = (
        dari_env("SKEMA_VERSI_MIN", 1),
        dari_env("SKEMA_VERSI_MAKS", 1000),
    );
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("gagal membuka port");
    tracing::info!("mendengarkan di port {port}");
    tokio::spawn(ringkasan::jalankan(state.clone()));
    tokio::spawn(sistem::simpan_log(state.db.clone(), log_rx));
    tokio::spawn(metrik::jalankan(state.db.clone()));
    tokio::spawn(otomatis::jalankan(state.clone()));
    tracing::info!("UsahaCentrall {} berjalan", env!("CARGO_PKG_VERSION"));
    axum::serve(
        listener,
        app(state, &web_dir).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .expect("server berhenti");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn get_path(db: PgPool, path: &str) -> (StatusCode, String) {
        let dir = std::env::temp_dir().join("usaha-pusat-tes");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), "<html>web</html>").unwrap();
        let res = app(AppState::baru(db, false), dir.to_str().unwrap())
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn health_ok(db: PgPool) {
        let (status, body) = get_path(db, "/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, r#"{"data":{"db":"ok","status":"ok"}}"#);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn health_503_bila_database_mati(db: PgPool) {
        db.close().await;
        assert_eq!(
            get_path(db, "/health").await.0,
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn rute_web_tak_dikenal_menyajikan_index(db: PgPool) {
        let (status, body) = get_path(db, "/laporan/ringkasan").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("web"));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn rute_api_tak_dikenal_404_json(db: PgPool) {
        let (status, body) = get_path(db, "/api/v1/tidak-ada").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body.contains("TIDAK_DITEMUKAN"));
    }
}

#[cfg(test)]
mod tes_skema {
    use sqlx::PgPool;

    #[sqlx::test(migrations = "../migrations")]
    async fn batasan_skema(pool: PgPool) {
        let salah = sqlx::query(
            "INSERT INTO users (email, password_hash, role) VALUES ('a@x', 'h', 'admin')",
        )
        .execute(&pool)
        .await;
        assert!(
            salah.is_err(),
            "peran di luar owner/superadmin harus ditolak"
        );

        let (tenant,): (uuid::Uuid,) =
            sqlx::query_as("INSERT INTO tenants (nama) VALUES ('T') RETURNING id")
                .fetch_one(&pool)
                .await
                .unwrap();
        let serial = "INSERT INTO serial_terdaftar (tenant_id, hash_serial, nama_di_serial) VALUES ($1, 'h1', 'T')";
        sqlx::query(serial)
            .bind(tenant)
            .execute(&pool)
            .await
            .unwrap();
        assert!(
            sqlx::query(serial)
                .bind(tenant)
                .execute(&pool)
                .await
                .is_err(),
            "hash serial harus unik"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kunci_baris_sinkron(pool: PgPool) {
        let (tenant,): (uuid::Uuid,) =
            sqlx::query_as("INSERT INTO tenants (nama) VALUES ('T') RETURNING id")
                .fetch_one(&pool)
                .await
                .unwrap();
        let (kantor,): (uuid::Uuid,) =
            sqlx::query_as("INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'K') RETURNING id")
                .bind(tenant)
                .fetch_one(&pool)
                .await
                .unwrap();
        let baris = "INSERT INTO data_sinkron (kantor_id, tabel, row_id, updated_at, data) VALUES ($1, 'produk', '1', now(), '{}')";
        sqlx::query(baris)
            .bind(kantor)
            .execute(&pool)
            .await
            .unwrap();
        assert!(
            sqlx::query(baris)
                .bind(kantor)
                .execute(&pool)
                .await
                .is_err(),
            "kunci (kantor, tabel, row_id) harus unik"
        );
    }
}
