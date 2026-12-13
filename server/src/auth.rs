//! Login web (P3): argon2, sesi di tabel `sesi` (disimpan sebagai hash), cookie HttpOnly.
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use axum::{
    extract::{rejection::JsonRejection, FromRequestParts, State},
    http::{header, request::Parts, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    api::{ok, ApiError},
    AppState,
};

const MASA_SESI_DETIK: i64 = 7 * 24 * 3600;
const MAKS_GAGAL: u32 = 5;
const JENDELA_GAGAL: Duration = Duration::from_secs(15 * 60);
const MAKS_PANJANG_KATA_SANDI: usize = 1024;

const KREDENSIAL_SALAH: ApiError = ApiError::new(
    StatusCode::UNAUTHORIZED,
    "KREDENSIAL_SALAH",
    "Email atau kata sandi salah.",
);
const SESI_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNAUTHORIZED,
    "SESI_TIDAK_VALID",
    "Silakan masuk lagi.",
);
const TERLALU_SERING: ApiError = ApiError::new(
    StatusCode::TOO_MANY_REQUESTS,
    "TERLALU_SERING",
    "Terlalu banyak percobaan. Coba lagi beberapa menit lagi.",
);
const PERMINTAAN_SALAH: ApiError = ApiError::new(
    StatusCode::BAD_REQUEST,
    "PERMINTAAN_SALAH",
    "Permintaan tidak dapat dibaca.",
);
const DATA_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "DATA_TIDAK_VALID",
    "Email atau kata sandi tidak valid.",
);

pub fn hash_kata_sandi(kata: &str) -> String {
    Argon2::default()
        .hash_password(kata.as_bytes())
        .expect("gagal membuat hash")
        .to_string()
}

fn cocok(kata: &str, hash: &str) -> bool {
    Argon2::default()
        .verify_password(kata.as_bytes(), hash)
        .is_ok()
}

pub fn sha256_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Batas percobaan gagal per email.
/// shortcut: di memori satu proses (hilang saat restart, tidak dibagi antar-instance), naikkan ke rate limit penuh di P11.
#[derive(Default)]
pub struct PembatasLogin(Mutex<HashMap<String, (u32, Instant)>>);

impl PembatasLogin {
    fn terkunci(&self, email: &str) -> bool {
        let m = self.0.lock().unwrap();
        matches!(m.get(email), Some((n, t)) if *n >= MAKS_GAGAL && t.elapsed() < JENDELA_GAGAL)
    }

    fn gagal(&self, email: &str) {
        let mut m = self.0.lock().unwrap();
        if m.len() > 10_000 {
            m.retain(|_, (_, t)| t.elapsed() < JENDELA_GAGAL);
        }
        let e = m.entry(email.to_string()).or_insert((0, Instant::now()));
        if e.1.elapsed() >= JENDELA_GAGAL {
            *e = (0, Instant::now());
        }
        e.0 += 1;
    }

    fn berhasil(&self, email: &str) {
        self.0.lock().unwrap().remove(email);
    }
}

fn cookie_sesi(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|p| p.trim().strip_prefix("sesi="))
        .filter(|t| !t.is_empty())
}

fn set_cookie(nilai: &str, detik: i64, secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    format!("sesi={nilai}; HttpOnly; SameSite=Strict; Path=/; Max-Age={detik}{secure}")
}

/// Sesi aktif dari cookie; menolak sesi kedaluwarsa atau akun nonaktif.
pub struct Sesi {
    id_hash: String,
    pub user_id: Uuid,
    pub email: String,
    pub role: String,
    pub impersonated_by: Option<Uuid>,
}

impl FromRequestParts<AppState> for Sesi {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let id_hash = sha256_hex(cookie_sesi(&parts.headers).ok_or(SESI_TIDAK_VALID)?);
        let (user_id, email, role, impersonated_by) = sqlx::query_as(
            "SELECT u.id, u.email, u.role, s.impersonated_by FROM sesi s JOIN users u ON u.id = s.user_id \
             WHERE s.id_hash = $1 AND s.kedaluwarsa > now() AND u.aktif",
        )
        .bind(&id_hash)
        .fetch_optional(&state.db)
        .await?
        .ok_or(SESI_TIDAK_VALID)?;
        Ok(Self {
            id_hash,
            user_id,
            email,
            role,
            impersonated_by,
        })
    }
}

#[derive(Deserialize)]
struct Login {
    email: String,
    kata_sandi: String,
}

async fn profil(state: &AppState, sesi: &Sesi) -> Result<Json<serde_json::Value>, ApiError> {
    let tenant: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT t.id, t.nama FROM tenant_anggota a JOIN tenants t ON t.id = a.tenant_id WHERE a.user_id = $1 LIMIT 1",
    )
    .bind(sesi.user_id)
    .fetch_optional(&state.db)
    .await?;
    Ok(ok(json!({
        "id": sesi.user_id,
        "email": sesi.email,
        "role": sesi.role,
        "tenant": tenant.map(|(id, nama)| json!({ "id": id, "nama": nama })),
        "impersonated_by": sesi.impersonated_by,
    })))
}

async fn login(
    State(state): State<AppState>,
    body: Result<Json<Login>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let email = b.email.trim().to_lowercase();
    if email.is_empty() || b.kata_sandi.is_empty() || b.kata_sandi.len() > MAKS_PANJANG_KATA_SANDI {
        return Err(DATA_TIDAK_VALID);
    }
    if state.pembatas.terkunci(&email) {
        return Err(TERLALU_SERING);
    }

    let user: Option<(Uuid, String, String, bool)> =
        sqlx::query_as("SELECT id, password_hash, role, aktif FROM users WHERE email = $1")
            .bind(&email)
            .fetch_optional(&state.db)
            .await?;
    // Email tak dikenal tetap memverifikasi hash palsu agar waktu responsnya sama.
    let hash = user
        .as_ref()
        .map_or_else(|| state.hash_palsu.to_string(), |u| u.1.clone());
    let kata = b.kata_sandi;
    let benar = tokio::task::spawn_blocking(move || cocok(&kata, &hash))
        .await
        .unwrap_or(false);

    let Some((user_id, _, role, true)) = user.filter(|_| benar) else {
        state.pembatas.gagal(&email);
        return Err(KREDENSIAL_SALAH);
    };
    state.pembatas.berhasil(&email);

    let mut mentah = [0u8; 32];
    getrandom::fill(&mut mentah).expect("sumber acak OS tidak tersedia");
    let token: String = mentah.iter().map(|b| format!("{b:02x}")).collect();
    sqlx::query("DELETE FROM sesi WHERE user_id = $1 AND kedaluwarsa < now()")
        .bind(user_id)
        .execute(&state.db)
        .await?;
    sqlx::query("INSERT INTO sesi (id_hash, user_id, kedaluwarsa) VALUES ($1, $2, now() + make_interval(secs => $3))")
        .bind(sha256_hex(&token))
        .bind(user_id)
        .bind(MASA_SESI_DETIK as f64)
        .execute(&state.db)
        .await?;

    let sesi = Sesi {
        id_hash: String::new(),
        user_id,
        email,
        role,
        impersonated_by: None,
    };
    let cookie = set_cookie(&token, MASA_SESI_DETIK, state.secure);
    Ok(([(header::SET_COOKIE, cookie)], profil(&state, &sesi).await?).into_response())
}

async fn logout(State(state): State<AppState>, sesi: Sesi) -> Result<Response, ApiError> {
    sqlx::query("DELETE FROM sesi WHERE id_hash = $1")
        .bind(&sesi.id_hash)
        .execute(&state.db)
        .await?;
    Ok((
        [(header::SET_COOKIE, set_cookie("", 0, state.secure))],
        ok(json!({})),
    )
        .into_response())
}

async fn saya(
    State(state): State<AppState>,
    sesi: Sesi,
) -> Result<Json<serde_json::Value>, ApiError> {
    profil(&state, &sesi).await
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/saya", get(saya))
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use sqlx::PgPool;
    use tower::ServiceExt;

    use super::*;

    const SANDI: &str = "rahasia-panjang-1";

    async fn buat_user(db: &PgPool, email: &str, role: &str) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO users (email, password_hash, role) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(email)
        .bind(hash_kata_sandi(SANDI))
        .bind(role)
        .fetch_one(db)
        .await
        .unwrap()
    }

    async fn buat_tenant(db: &PgPool, nama: &str, pemilik: Uuid) {
        let id: Uuid = sqlx::query_scalar("INSERT INTO tenants (nama) VALUES ($1) RETURNING id")
            .bind(nama)
            .fetch_one(db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO tenant_anggota (user_id, tenant_id) VALUES ($1, $2)")
            .bind(pemilik)
            .bind(id)
            .execute(db)
            .await
            .unwrap();
    }

    async fn kirim(
        db: &PgPool,
        metode: &str,
        path: &str,
        body: serde_json::Value,
        cookie: Option<&str>,
    ) -> (StatusCode, HeaderMap, serde_json::Value) {
        let app = crate::app(AppState::baru(db.clone(), false), "/tidak-ada");
        kirim_ke(app, metode, path, body, cookie).await
    }

    async fn kirim_ke(
        app: Router,
        metode: &str,
        path: &str,
        body: serde_json::Value,
        cookie: Option<&str>,
    ) -> (StatusCode, HeaderMap, serde_json::Value) {
        let mut req = Request::builder()
            .method(metode)
            .uri(path)
            .header("content-type", "application/json");
        if let Some(c) = cookie {
            req = req.header("cookie", format!("sesi={c}"));
        }
        let res = app
            .oneshot(req.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        let (status, headers) = (res.status(), res.headers().clone());
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            headers,
            serde_json::from_slice(&bytes).unwrap_or_default(),
        )
    }

    async fn masuk(db: &PgPool, email: &str) -> String {
        let (status, headers, _) = kirim(
            db,
            "POST",
            "/api/v1/auth/login",
            json!({ "email": email, "kata_sandi": SANDI }),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let c = headers[header::SET_COOKIE].to_str().unwrap();
        c.strip_prefix("sesi=")
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string()
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn login_benar_membuat_sesi_dengan_cookie_aman(db: PgPool) {
        buat_user(&db, "pemilik@x.id", "owner").await;
        let (status, headers, _) = kirim(
            &db,
            "POST",
            "/api/v1/auth/login",
            json!({ "email": " Pemilik@X.id ", "kata_sandi": SANDI }),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let cookie = headers[header::SET_COOKIE].to_str().unwrap();
        assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"));
        let token = cookie
            .strip_prefix("sesi=")
            .unwrap()
            .split(';')
            .next()
            .unwrap();
        // Yang tersimpan hanya hash token, bukan token-nya.
        let tersimpan: String = sqlx::query_scalar("SELECT id_hash FROM sesi")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(tersimpan, sha256_hex(token));
        let (status, _, body) =
            kirim(&db, "GET", "/api/v1/auth/saya", json!(null), Some(token)).await;
        assert_eq!(
            (status, body["data"]["email"].as_str()),
            (StatusCode::OK, Some("pemilik@x.id"))
        );
        let hash: String = sqlx::query_scalar("SELECT password_hash FROM users")
            .fetch_one(&db)
            .await
            .unwrap();
        assert!(hash.starts_with("$argon2id$") && !hash.contains(SANDI));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kata_sandi_salah_dan_email_tak_dikenal_galat_sama(db: PgPool) {
        buat_user(&db, "pemilik@x.id", "owner").await;
        let salah = kirim(
            &db,
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "pemilik@x.id", "kata_sandi": "salah" }),
            None,
        )
        .await;
        let asing = kirim(
            &db,
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "tidak@ada.id", "kata_sandi": SANDI }),
            None,
        )
        .await;
        assert_eq!(salah.0, StatusCode::UNAUTHORIZED);
        assert_eq!((salah.0, &salah.2), (asing.0, &asing.2));
        assert_eq!(salah.2["error"]["kode"], "KREDENSIAL_SALAH");
        assert!(!salah.1.contains_key(header::SET_COOKIE));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn akun_nonaktif_tidak_bisa_masuk_dan_sesinya_mati(db: PgPool) {
        buat_user(&db, "pemilik@x.id", "owner").await;
        let token = masuk(&db, "pemilik@x.id").await;
        sqlx::query("UPDATE users SET aktif = false")
            .execute(&db)
            .await
            .unwrap();
        let (status, _, _) =
            kirim(&db, "GET", "/api/v1/auth/saya", json!(null), Some(&token)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let (status, _, _) = kirim(
            &db,
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "pemilik@x.id", "kata_sandi": SANDI }),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn sesi_kedaluwarsa_ditolak(db: PgPool) {
        buat_user(&db, "pemilik@x.id", "owner").await;
        let token = masuk(&db, "pemilik@x.id").await;
        sqlx::query("UPDATE sesi SET kedaluwarsa = now() - interval '1 minute'")
            .execute(&db)
            .await
            .unwrap();
        let (status, _, body) =
            kirim(&db, "GET", "/api/v1/auth/saya", json!(null), Some(&token)).await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (StatusCode::UNAUTHORIZED, Some("SESI_TIDAK_VALID"))
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn tanpa_cookie_atau_cookie_palsu_ditolak(db: PgPool) {
        assert_eq!(
            kirim(&db, "GET", "/api/v1/auth/saya", json!(null), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            kirim(&db, "GET", "/api/v1/auth/saya", json!(null), Some("palsu"))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn logout_mencabut_sesi(db: PgPool) {
        buat_user(&db, "pemilik@x.id", "owner").await;
        let token = masuk(&db, "pemilik@x.id").await;
        let (status, _, _) =
            kirim(&db, "POST", "/api/v1/auth/logout", json!({}), Some(&token)).await;
        assert_eq!(status, StatusCode::OK);
        let (status, _, _) =
            kirim(&db, "GET", "/api/v1/auth/saya", json!(null), Some(&token)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn batas_percobaan_login(db: PgPool) {
        buat_user(&db, "pemilik@x.id", "owner").await;
        // Satu app untuk semua permintaan: penghitung percobaan ada di state-nya.
        let app = crate::app(AppState::baru(db.clone(), false), "/tidak-ada");
        for _ in 0..MAKS_GAGAL {
            let (status, _, _) = kirim_ke(
                app.clone(),
                "POST",
                "/api/v1/auth/login",
                json!({ "email": "pemilik@x.id", "kata_sandi": "salah" }),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
        // Setelah terkunci, kata sandi yang benar pun ditolak.
        let (status, _, body) = kirim_ke(
            app,
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "pemilik@x.id", "kata_sandi": SANDI }),
            None,
        )
        .await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (StatusCode::TOO_MANY_REQUESTS, Some("TERLALU_SERING"))
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn input_tidak_valid_ditolak(db: PgPool) {
        let (status, _, _) = kirim(
            &db,
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "a@x.id" }),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, _, _) = kirim(
            &db,
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "a@x.id", "kata_sandi": "x".repeat(MAKS_PANJANG_KATA_SANDI + 1) }),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn tiap_pemilik_hanya_melihat_tenantnya_dan_impersonate_tampil(db: PgPool) {
        let a = buat_user(&db, "a@x.id", "owner").await;
        let b = buat_user(&db, "b@x.id", "owner").await;
        let admin = buat_user(&db, "admin@x.id", "superadmin").await;
        buat_tenant(&db, "Tenant A", a).await;
        buat_tenant(&db, "Tenant B", b).await;

        let (_, _, saya_a) = kirim(
            &db,
            "GET",
            "/api/v1/auth/saya",
            json!(null),
            Some(&masuk(&db, "a@x.id").await),
        )
        .await;
        assert_eq!(saya_a["data"]["tenant"]["nama"], "Tenant A");
        assert_eq!(saya_a["data"]["impersonated_by"], json!(null));

        // Sesi impersonate (dibuat P9): berjalan sebagai pemilik B, bertanda superadmin.
        sqlx::query("INSERT INTO sesi (id_hash, user_id, kedaluwarsa, impersonated_by) VALUES ($1, $2, now() + interval '1 hour', $3)")
            .bind(sha256_hex("imp"))
            .bind(b)
            .bind(admin)
            .execute(&db)
            .await
            .unwrap();
        let (_, _, saya_b) = kirim(&db, "GET", "/api/v1/auth/saya", json!(null), Some("imp")).await;
        assert_eq!(saya_b["data"]["tenant"]["nama"], "Tenant B");
        assert_eq!(saya_b["data"]["impersonated_by"], json!(admin));

        let (_, _, saya_admin) = kirim(
            &db,
            "GET",
            "/api/v1/auth/saya",
            json!(null),
            Some(&masuk(&db, "admin@x.id").await),
        )
        .await;
        assert_eq!(saya_admin["data"]["tenant"], json!(null));
    }
}
