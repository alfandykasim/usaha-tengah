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
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    api::{ok, ApiError, DILARANG, GALAT_SERVER, PERMINTAAN_SALAH},
    audit::catat,
    batas::{KlienIp, JENDELA, MAKS_LOGIN_PER_MENIT},
    AppState,
};

pub const MASA_SESI_DETIK: i64 = 7 * 24 * 3600;
const MAKS_GAGAL: u32 = 5;
const JENDELA_GAGAL: Duration = Duration::from_secs(15 * 60);
const MAKS_PANJANG_KATA_SANDI: usize = 1024;

const KREDENSIAL_SALAH: ApiError = ApiError::new(
    StatusCode::UNAUTHORIZED,
    "KREDENSIAL_SALAH",
    "Email atau kata sandi salah.",
);
pub const SESI_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNAUTHORIZED,
    "SESI_TIDAK_VALID",
    "Silakan masuk lagi.",
);
pub(crate) const TERLALU_SERING: ApiError = ApiError::new(
    StatusCode::TOO_MANY_REQUESTS,
    "TERLALU_SERING",
    "Terlalu banyak percobaan. Coba lagi beberapa menit lagi.",
);
const SANDI_LAMA_SALAH: ApiError = ApiError::new(
    StatusCode::FORBIDDEN,
    "SANDI_LAMA_SALAH",
    "Kata sandi lama salah.",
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

/// 256 bit acak dari OS dalam heks; dipakai untuk token sesi dan token perangkat.
pub fn token_acak() -> String {
    let mut mentah = [0u8; 32];
    getrandom::fill(&mut mentah).expect("sumber acak OS tidak tersedia");
    mentah.iter().map(|b| format!("{b:02x}")).collect()
}

/// Membuat sesi baru dan mengembalikan token mentahnya (yang tersimpan hanya hash-nya).
pub async fn simpan_sesi<'e, E: sqlx::PgExecutor<'e>>(
    db: E,
    user_id: Uuid,
    impersonated_by: Option<Uuid>,
    detik: i64,
) -> Result<String, sqlx::Error> {
    let token = token_acak();
    sqlx::query("INSERT INTO sesi (id_hash, user_id, kedaluwarsa, impersonated_by) VALUES ($1, $2, now() + make_interval(secs => $3), $4)")
        .bind(sha256_hex(&token))
        .bind(user_id)
        .bind(detik as f64)
        .bind(impersonated_by)
        .execute(db)
        .await?;
    Ok(token)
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
    pub(crate) fn terkunci(&self, email: &str) -> bool {
        let m = self.0.lock().unwrap();
        matches!(m.get(email), Some((n, t)) if *n >= MAKS_GAGAL && t.elapsed() < JENDELA_GAGAL)
    }

    pub(crate) fn gagal(&self, email: &str) {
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

    pub(crate) fn berhasil(&self, email: &str) {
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

pub fn set_cookie(nilai: &str, detik: i64, secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    format!("sesi={nilai}; HttpOnly; SameSite=Strict; Path=/; Max-Age={detik}{secure}")
}

/// Sesi aktif dari cookie; menolak sesi kedaluwarsa atau akun nonaktif.
pub struct Sesi {
    pub id_hash: String,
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

pub async fn profil(state: &AppState, sesi: &Sesi) -> Result<Json<serde_json::Value>, ApiError> {
    let tenant: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT t.id, t.nama FROM tenant_anggota a JOIN tenants t ON t.id = a.tenant_id WHERE a.user_id = $1 LIMIT 1",
    )
    .bind(sesi.user_id)
    .fetch_optional(&state.db)
    .await?;
    // Satu akun bisa menjadi anggota beberapa usaha; web memakai daftar ini untuk memilih atau menggabungkan laporan.
    let usaha: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT t.id, t.nama FROM tenant_anggota a JOIN tenants t ON t.id = a.tenant_id
         WHERE a.user_id = $1 AND t.aktif ORDER BY t.nama, t.id",
    )
    .bind(sesi.user_id)
    .fetch_all(&state.db)
    .await?;
    let (dua_langkah, kode_cadangan): (bool, i32) =
        sqlx::query_as("SELECT totp_aktif, cardinality(kode_cadangan) FROM users WHERE id = $1")
            .bind(sesi.user_id)
            .fetch_one(&state.db)
            .await?;
    Ok(ok(json!({
        "id": sesi.user_id,
        "email": sesi.email,
        "role": sesi.role,
        "tenant": tenant.map(|(id, nama)| json!({ "id": id, "nama": nama })),
        "usaha": usaha.into_iter().map(|(id, nama)| json!({ "id": id, "nama": nama })).collect::<Vec<_>>(),
        "impersonated_by": sesi.impersonated_by,
        "dua_langkah": dua_langkah,
        "kode_cadangan_sisa": kode_cadangan,
    })))
}

/// Menutup login yang sudah terverifikasi (kata sandi, dan kode 2FA bila aktif): sesi baru, audit, cookie.
pub(crate) async fn buka_sesi(
    state: &AppState,
    mut tx: Transaction<'_, Postgres>,
    user_id: Uuid,
    email: String,
    role: String,
    ip: &str,
    detail: serde_json::Value,
) -> Result<Response, ApiError> {
    sqlx::query("DELETE FROM sesi WHERE user_id = $1 AND kedaluwarsa < now()")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    let token = simpan_sesi(&mut *tx, user_id, None, MASA_SESI_DETIK).await?;
    catat(&mut *tx, Some(user_id), "login.berhasil", None, detail, ip).await?;
    tx.commit().await?;
    let sesi = Sesi {
        id_hash: String::new(),
        user_id,
        email,
        role,
        impersonated_by: None,
    };
    let cookie = set_cookie(&token, MASA_SESI_DETIK, state.secure);
    Ok(([(header::SET_COOKIE, cookie)], profil(state, &sesi).await?).into_response())
}

async fn login(
    State(state): State<AppState>,
    KlienIp(ip): KlienIp,
    body: Result<Json<Login>, JsonRejection>,
) -> Result<Response, ApiError> {
    // Batas per IP mencegah satu alamat menebak kata sandi banyak akun (batas per email tidak menangkapnya).
    if !state
        .laju
        .izinkan(&format!("login:{ip}"), MAKS_LOGIN_PER_MENIT, JENDELA)
    {
        return Err(TERLALU_SERING);
    }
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

    let Some((user_id, verified_hash, _, true)) = user.filter(|_| benar) else {
        state.pembatas.gagal(&email);
        // Email yang diketik dicatat (dipotong); kata sandi tidak pernah.
        let diketik: String = email.chars().take(254).collect();
        catat(
            &state.db,
            None,
            "login.gagal",
            None,
            json!({ "email": diketik }),
            &ip,
        )
        .await?;
        return Err(KREDENSIAL_SALAH);
    };
    let mut tx = state.db.begin().await?;
    // Tolak login bila akun berubah saat kata sandi sedang diverifikasi.
    let (role, dua_langkah): (String, bool) = sqlx::query_as(
        "SELECT role, totp_aktif FROM users WHERE id = $1 AND aktif AND password_hash = $2 FOR NO KEY UPDATE",
    )
    .bind(user_id)
    .bind(&verified_hash)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(KREDENSIAL_SALAH)?;
    state.pembatas.berhasil(&email);
    // 2FA aktif: belum ada sesi, hanya tantangan yang ditukar dengan kode di /auth/login/2fa.
    if dua_langkah {
        let tantangan =
            crate::dua_langkah::buat_tantangan(&mut tx, user_id, &verified_hash).await?;
        tx.commit().await?;
        return Ok(ok(json!({ "perlu_2fa": true, "tantangan": tantangan })).into_response());
    }
    buka_sesi(&state, tx, user_id, email, role, &ip, json!({})).await
}

async fn logout(
    State(state): State<AppState>,
    KlienIp(ip): KlienIp,
    sesi: Sesi,
) -> Result<Response, ApiError> {
    let mut tx = state.db.begin().await?;
    sqlx::query("DELETE FROM sesi WHERE id_hash = $1")
        .bind(&sesi.id_hash)
        .execute(&mut *tx)
        .await?;
    let detail = json!({ "impersonated_by": sesi.impersonated_by });
    catat(&mut *tx, Some(sesi.user_id), "logout", None, detail, &ip).await?;
    tx.commit().await?;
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

#[derive(Deserialize)]
struct GantiSandi {
    kata_sandi_lama: String,
    kata_sandi_baru: String,
}

/// Mengganti kata sandi sendiri. Sesi impersonate ditolak: superadmin tidak boleh mengubah kredensial pemilik.
async fn ganti_kata_sandi(
    State(state): State<AppState>,
    KlienIp(ip): KlienIp,
    sesi: Sesi,
    body: Result<Json<GantiSandi>, JsonRejection>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if sesi.impersonated_by.is_some() {
        return Err(DILARANG);
    }
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let (lama, baru) = (b.kata_sandi_lama, b.kata_sandi_baru);
    if lama.is_empty()
        || lama.len() > MAKS_PANJANG_KATA_SANDI
        || !(8..=MAKS_PANJANG_KATA_SANDI).contains(&baru.len())
        || lama == baru
    {
        return Err(DATA_TIDAK_VALID);
    }
    // Batas percobaan per akun: sesi yang dicuri tidak bisa dipakai menebak kata sandi lama.
    let kunci = format!("sandi:{}", sesi.user_id);
    if state.pembatas.terkunci(&kunci) {
        return Err(TERLALU_SERING);
    }
    let hash_lama: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(sesi.user_id)
        .fetch_one(&state.db)
        .await?;
    let checked_hash = hash_lama.clone();
    let benar = tokio::task::spawn_blocking(move || cocok(&lama, &checked_hash))
        .await
        .unwrap_or(false);
    if !benar {
        state.pembatas.gagal(&kunci);
        return Err(SANDI_LAMA_SALAH);
    }
    state.pembatas.berhasil(&kunci);
    let hash_baru = tokio::task::spawn_blocking(move || hash_kata_sandi(&baru))
        .await
        .map_err(|_| GALAT_SERVER)?;

    // Sesi lain (perangkat lain, atau penyerang yang memegang sesi lama) dicabut; sesi ini tetap.
    let mut tx = state.db.begin().await?;
    let updated = sqlx::query(
        "UPDATE users SET password_hash = $2 WHERE id = $1 AND aktif AND password_hash = $3
         AND EXISTS (SELECT 1 FROM sesi WHERE id_hash = $4 AND kedaluwarsa > now())",
    )
    .bind(sesi.user_id)
    .bind(hash_baru)
    .bind(hash_lama)
    .bind(&sesi.id_hash)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(SANDI_LAMA_SALAH);
    }
    let dicabut = sqlx::query("DELETE FROM sesi WHERE user_id = $1 AND id_hash <> $2")
        .bind(sesi.user_id)
        .bind(&sesi.id_hash)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(sesi.user_id),
        "kata_sandi.ganti",
        None,
        json!({ "sesi_dicabut": dicabut.rows_affected() }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({})))
}

const SUDAH_DIATUR: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "SUDAH_DIATUR",
    "Superadmin sudah ada. Silakan masuk.",
);

/// Apakah server belum punya superadmin (web menampilkan form pengaturan awal).
async fn status_awal(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let ada: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE role = 'superadmin')")
            .fetch_one(&state.db)
            .await?;
    Ok(ok(json!({ "perlu": !ada })))
}

/// Membuat superadmin pertama lalu langsung masuk. Hanya berhasil selama belum ada superadmin sama sekali;
/// tabel dikunci supaya dua permintaan bersamaan tidak sama-sama berhasil.
async fn atur_awal(
    State(state): State<AppState>,
    KlienIp(ip): KlienIp,
    body: Result<Json<Login>, JsonRejection>,
) -> Result<Response, ApiError> {
    if !state
        .laju
        .izinkan(&format!("login:{ip}"), MAKS_LOGIN_PER_MENIT, JENDELA)
    {
        return Err(TERLALU_SERING);
    }
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let email = b.email.trim().to_lowercase();
    if !email.contains('@')
        || email.len() > 254
        || !(8..=MAKS_PANJANG_KATA_SANDI).contains(&b.kata_sandi.len())
    {
        return Err(DATA_TIDAK_VALID);
    }
    let kata = b.kata_sandi;
    let hash = tokio::task::spawn_blocking(move || hash_kata_sandi(&kata))
        .await
        .map_err(|_| GALAT_SERVER)?;
    let mut tx = state.db.begin().await?;
    sqlx::query("LOCK TABLE users IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *tx)
        .await?;
    let ada: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE role = 'superadmin')")
            .fetch_one(&mut *tx)
            .await?;
    if ada {
        return Err(SUDAH_DIATUR);
    }
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO users (email, password_hash, role) VALUES ($1, $2, 'superadmin')
         ON CONFLICT (email) DO NOTHING RETURNING id",
    )
    .bind(&email)
    .bind(hash)
    .fetch_optional(&mut *tx)
    .await?
    // Email milik akun pemilik yang sudah ada tidak diambil alih.
    .ok_or(ApiError::new(
        StatusCode::CONFLICT,
        "EMAIL_DIPAKAI",
        "Email ini sudah dipakai akun lain. Pakai email lain.",
    ))?;
    catat(
        &mut *tx,
        Some(user_id),
        "superadmin.awal",
        None,
        json!({}),
        &ip,
    )
    .await?;
    buka_sesi(
        &state,
        tx,
        user_id,
        email,
        "superadmin".into(),
        &ip,
        json!({ "awal": true }),
    )
    .await
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/awal", get(status_awal).post(atur_awal))
        .route("/auth/ganti-kata-sandi", post(ganti_kata_sandi))
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/saya", get(saya))
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

    async fn ganti(
        db: &PgPool,
        cookie: Option<&str>,
        lama: &str,
        baru: &str,
    ) -> (StatusCode, serde_json::Value) {
        let body = json!({ "kata_sandi_lama": lama, "kata_sandi_baru": baru });
        let (status, _, body) =
            kirim(db, "POST", "/api/v1/auth/ganti-kata-sandi", body, cookie).await;
        (status, body)
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn ganti_kata_sandi_mencabut_sesi_lain_dan_mengganti_hash(db: PgPool) {
        buat_user(&db, "a@x.id", "owner").await;
        let ini = masuk(&db, "a@x.id").await;
        let lain = masuk(&db, "a@x.id").await;
        let hash_awal: String = sqlx::query_scalar("SELECT password_hash FROM users")
            .fetch_one(&db)
            .await
            .unwrap();

        let (status, body) = ganti(&db, Some(&ini), SANDI, "kata-sandi-baru-9").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let hash_baru: String = sqlx::query_scalar("SELECT password_hash FROM users")
            .fetch_one(&db)
            .await
            .unwrap();
        assert!(hash_baru.starts_with("$argon2id$") && hash_baru != hash_awal);
        assert_eq!(
            kirim(&db, "GET", "/api/v1/auth/saya", json!(null), Some(&ini))
                .await
                .0,
            StatusCode::OK,
            "sesi ini tetap"
        );
        assert_eq!(
            kirim(&db, "GET", "/api/v1/auth/saya", json!(null), Some(&lain))
                .await
                .0,
            StatusCode::UNAUTHORIZED,
            "sesi lain dicabut"
        );

        let login = |kata: &'static str| {
            let db = db.clone();
            async move {
                kirim(
                    &db,
                    "POST",
                    "/api/v1/auth/login",
                    json!({ "email": "a@x.id", "kata_sandi": kata }),
                    None,
                )
                .await
                .0
            }
        };
        assert_eq!(
            login(SANDI).await,
            StatusCode::UNAUTHORIZED,
            "kata sandi lama tidak berlaku"
        );
        assert_eq!(login("kata-sandi-baru-9").await, StatusCode::OK);

        // Tercatat tanpa kata sandi.
        let audit: String = sqlx::query_scalar(
            "SELECT row_to_json(a)::text FROM audit_log a WHERE aksi = 'kata_sandi.ganti'",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert!(
            !audit.contains("kata-sandi-baru-9")
                && !audit.contains(SANDI)
                && audit.contains("\"sesi_dicabut\": 1"), // jsonb::text memberi spasi setelah titik dua
            "{audit}"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kata_sandi_lama_salah_ditolak_dan_dibatasi(db: PgPool) {
        buat_user(&db, "a@x.id", "owner").await;
        let cookie = masuk(&db, "a@x.id").await;
        let app = crate::app(AppState::baru(db.clone(), false), "/tidak-ada");
        let coba = |lama: &'static str| {
            let app = app.clone();
            let cookie = cookie.clone();
            async move {
                let body =
                    json!({ "kata_sandi_lama": lama, "kata_sandi_baru": "kata-sandi-baru-9" });
                let (status, _, body) = kirim_ke(
                    app,
                    "POST",
                    "/api/v1/auth/ganti-kata-sandi",
                    body,
                    Some(&cookie),
                )
                .await;
                (status, body["error"]["kode"].as_str().map(str::to_string))
            }
        };
        for _ in 0..MAKS_GAGAL {
            assert_eq!(
                coba("salah-total").await,
                (StatusCode::FORBIDDEN, Some("SANDI_LAMA_SALAH".into()))
            );
        }
        // Setelah terkunci, kata sandi lama yang benar pun ditolak; hash tidak berubah.
        assert_eq!(
            coba(SANDI).await,
            (StatusCode::TOO_MANY_REQUESTS, Some("TERLALU_SERING".into()))
        );
        let ok: bool = sqlx::query_scalar(
            "SELECT password_hash = (SELECT password_hash FROM users LIMIT 1) FROM users",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert!(ok);
        assert_eq!(
            kirim(
                &db,
                "POST",
                "/api/v1/auth/login",
                json!({ "email": "a@x.id", "kata_sandi": SANDI }),
                None
            )
            .await
            .0,
            StatusCode::OK,
            "kata sandi lama masih berlaku"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn sesi_impersonate_tidak_boleh_mengganti_kata_sandi(db: PgPool) {
        let admin = buat_user(&db, "admin@x.id", "superadmin").await;
        let pemilik = buat_user(&db, "a@x.id", "owner").await;
        buat_tenant(&db, "Warung", pemilik).await;
        let (_, h, _) = kirim(
            &db,
            "POST",
            "/api/v1/admin/impersonate",
            json!({ "user_id": pemilik }),
            Some(&masuk(&db, "admin@x.id").await),
        )
        .await;
        let imp = h[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .strip_prefix("sesi=")
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();
        let sebelum: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
            .bind(pemilik)
            .fetch_one(&db)
            .await
            .unwrap();

        // Walau kata sandi lama benar (superadmin tidak tahu, tapi pun bila tahu), impersonate ditolak.
        let (status, body) = ganti(&db, Some(&imp), SANDI, "diganti-admin-9").await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (StatusCode::FORBIDDEN, Some("DILARANG"))
        );
        let sesudah: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
            .bind(pemilik)
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(sebelum, sesudah);
        let _ = admin;
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn ganti_kata_sandi_validasi_dan_wajib_sesi(db: PgPool) {
        buat_user(&db, "a@x.id", "superadmin").await;
        let cookie = masuk(&db, "a@x.id").await;
        for (lama, baru) in [
            (SANDI, SANDI),
            (SANDI, "pendek"),
            ("", "kata-sandi-baru-9"),
            (SANDI, &"x".repeat(1025)[..]),
        ] {
            assert_eq!(
                ganti(&db, Some(&cookie), lama, baru).await.0,
                StatusCode::UNPROCESSABLE_ENTITY,
                "{lama:?} {}",
                baru.len()
            );
        }
        assert_eq!(
            ganti(&db, None, SANDI, "kata-sandi-baru-9").await.0,
            StatusCode::UNAUTHORIZED
        );
        let (status, _, _) = kirim(
            &db,
            "POST",
            "/api/v1/auth/ganti-kata-sandi",
            json!({ "kata_sandi_lama": SANDI }),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        // Superadmin juga boleh mengganti kata sandinya sendiri.
        assert_eq!(
            ganti(&db, Some(&cookie), SANDI, "kata-sandi-baru-9")
                .await
                .0,
            StatusCode::OK
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn pengaturan_awal_hanya_sekali_selama_belum_ada_superadmin(db: PgPool) {
        let (_, _, b) = kirim(&db, "GET", "/api/v1/auth/awal", json!(null), None).await;
        assert_eq!(b["data"]["perlu"], true);
        let isi = |email: &str, sandi: &str| json!({ "email": email, "kata_sandi": sandi });
        assert_eq!(
            kirim(
                &db,
                "POST",
                "/api/v1/auth/awal",
                isi("admin@x.id", "pendek"),
                None
            )
            .await
            .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let (status, h, b) = kirim(
            &db,
            "POST",
            "/api/v1/auth/awal",
            isi(" Admin@X.id ", SANDI),
            None,
        )
        .await;
        assert_eq!(
            (status, b["data"]["role"].as_str()),
            (StatusCode::OK, Some("superadmin")),
            "{b}"
        );
        assert!(h.contains_key(header::SET_COOKIE), "langsung masuk");
        // Setelah ada superadmin: tidak bisa lagi, walau email lain.
        let (status, _, b) = kirim(
            &db,
            "POST",
            "/api/v1/auth/awal",
            isi("penyusup@x.id", SANDI),
            None,
        )
        .await;
        assert_eq!(
            (status, b["error"]["kode"].as_str()),
            (StatusCode::CONFLICT, Some("SUDAH_DIATUR"))
        );
        let (_, _, b) = kirim(&db, "GET", "/api/v1/auth/awal", json!(null), None).await;
        assert_eq!(b["data"]["perlu"], false);
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(n, 1);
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
