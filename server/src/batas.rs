//! Pembatas laju per alamat IP untuk rute publik (login, aktivasi).
use std::{
    collections::HashMap,
    convert::Infallible,
    net::SocketAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::request::Parts,
};

use crate::AppState;

/// Penghitung jendela tetap per kunci (mis. "login:1.2.3.4").
/// shortcut: di memori satu proses (hilang saat restart, tidak dibagi antar-instance) dan satu IPv6 = satu kunci;
/// pindah ke penyimpanan bersama bila server dijalankan lebih dari satu instance.
#[derive(Default)]
pub struct PembatasLaju(Mutex<HashMap<String, (u32, Instant)>>);

impl PembatasLaju {
    /// `true` bila permintaan ini masih dalam batas; tiap panggilan dihitung.
    pub fn izinkan(&self, kunci: &str, maks: u32, jendela: Duration) -> bool {
        let mut m = self.0.lock().unwrap();
        if m.len() > 10_000 {
            m.retain(|_, (_, t)| t.elapsed() < jendela);
        }
        let e = m.entry(kunci.to_string()).or_insert((0, Instant::now()));
        if e.1.elapsed() >= jendela {
            *e = (0, Instant::now());
        }
        e.0 += 1;
        e.0 <= maks
    }
}

/// Alamat klien: koneksi langsung, atau entri paling kanan `X-Forwarded-For` bila `PROXY_TERPERCAYA=true`
/// (satu proxy tepercaya menambahkan alamat yang ia lihat di kanan; entri kiri bisa dipalsukan klien).
pub struct KlienIp(pub String);

impl FromRequestParts<AppState> for KlienIp {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Infallible> {
        let dari_proxy = state
            .proxy_terpercaya
            .then(|| {
                parts
                    .headers
                    .get_all("x-forwarded-for")
                    .iter()
                    .filter_map(|v| v.to_str().ok())
                    .flat_map(|v| v.split(','))
                    .map(str::trim)
                    .rfind(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .flatten();
        let langsung = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0.ip().to_string());
        Ok(Self(
            dari_proxy
                .or(langsung)
                .unwrap_or_else(|| "tak-diketahui".into()),
        ))
    }
}

pub const JENDELA: Duration = Duration::from_secs(60);
pub const MAKS_LOGIN_PER_MENIT: u32 = 20;
pub const MAKS_AKTIVASI_PER_MENIT: u32 = 10;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batas_per_kunci_dan_jendela_baru() {
        let p = PembatasLaju::default();
        let j = Duration::from_millis(50);
        assert!((0..3).all(|_| p.izinkan("a", 3, j)));
        assert!(!p.izinkan("a", 3, j), "permintaan ke-4 ditolak");
        assert!(p.izinkan("b", 3, j), "kunci lain terpisah");
        std::thread::sleep(j);
        assert!(p.izinkan("a", 3, j), "jendela baru setelah waktunya lewat");
    }

    use axum::{http::StatusCode, Router};
    use serde_json::{json, Value};
    use sqlx::PgPool;

    use crate::tes_util::*;

    fn app_dengan(db: &PgPool, proxy: bool) -> Router {
        let mut state = AppState::baru(db.clone(), false);
        state.proxy_terpercaya = proxy;
        crate::app(state, "/tidak-ada")
    }

    async fn login_dari(app: &Router, xff: Option<&str>, email: &str, kata: &str) -> StatusCode {
        let body = json!({ "email": email, "kata_sandi": kata });
        let header = xff.map(|v| ("x-forwarded-for", v.to_string()));
        kirim_header(app.clone(), "POST", "/api/v1/auth/login", body, header)
            .await
            .0
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn login_dibatasi_per_ip_walau_email_berbeda(db: PgPool) {
        buat_user(&db, "a@x.id", "owner").await;
        let app = app_dengan(&db, false);
        for i in 0..MAKS_LOGIN_PER_MENIT {
            assert_eq!(
                login_dari(&app, None, &format!("orang{i}@x.id"), "salah").await,
                StatusCode::UNAUTHORIZED
            );
        }
        // Setelah melewati batas, kata sandi benar pun ditolak dari IP itu.
        assert_eq!(
            login_dari(&app, None, "a@x.id", SANDI).await,
            StatusCode::TOO_MANY_REQUESTS
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn header_palsu_tidak_menghindari_batas_bila_proxy_tidak_dipercaya(db: PgPool) {
        let app = app_dengan(&db, false);
        for i in 0..MAKS_LOGIN_PER_MENIT {
            login_dari(
                &app,
                Some(&format!("10.0.0.{i}")),
                &format!("o{i}@x.id"),
                "salah",
            )
            .await;
        }
        assert_eq!(
            login_dari(&app, Some("10.9.9.9"), "baru@x.id", "salah").await,
            StatusCode::TOO_MANY_REQUESTS
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn di_belakang_proxy_dihitung_per_klien_dari_entri_paling_kanan(db: PgPool) {
        let app = app_dengan(&db, true);
        // Klien 1.1.1.1 mengganti entri kiri (yang bisa dipalsukan) tetapi tetap dihitung satu.
        for i in 0..MAKS_LOGIN_PER_MENIT {
            login_dari(
                &app,
                Some(&format!("66.6.6.{i}, 1.1.1.1")),
                "a@x.id",
                "salah",
            )
            .await;
        }
        assert_eq!(
            login_dari(&app, Some("77.7.7.7, 1.1.1.1"), "baru@x.id", "salah").await,
            StatusCode::TOO_MANY_REQUESTS
        );
        // Klien lain di belakang proxy yang sama tidak terkena.
        assert_eq!(
            login_dari(&app, Some("1.1.1.1, 2.2.2.2"), "lain@x.id", "salah").await,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn aktivasi_dibatasi_per_ip(db: PgPool) {
        let app = app_dengan(&db, false);
        let kirim = |app: Router| async move {
            let body = json!({ "serial": "UK1.ngawur", "device_id": "d", "nama_perangkat": "n", "platform": "linux" });
            let (status, _, body): (StatusCode, _, Value) =
                kirim_header(app, "POST", "/api/v1/aktivasi", body, None).await;
            (status, body["error"]["kode"].as_str().map(str::to_string))
        };
        for _ in 0..MAKS_AKTIVASI_PER_MENIT {
            assert_eq!(
                kirim(app.clone()).await.1.as_deref(),
                Some("SERIAL_TIDAK_VALID")
            );
        }
        let (status, kode) = kirim(app).await;
        assert_eq!(
            (status, kode.as_deref()),
            (StatusCode::TOO_MANY_REQUESTS, Some("TERLALU_SERING"))
        );
    }
}
