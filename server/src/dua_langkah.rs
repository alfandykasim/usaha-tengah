//! Verifikasi dua langkah (TOTP, RFC 6238) untuk login web. Kontrak: docs/api/auth.md.
//! Rahasia per akun dienkripsi dengan KUNCI_ENKRIPSI_SINKRON; login dengan 2FA aktif memberi tantangan 5 menit,
//! lalu sesi baru dibuat setelah kode benar.
use std::time::{SystemTime, UNIX_EPOCH};

use axum::{
    extract::{rejection::JsonRejection, State},
    http::StatusCode,
    response::Response,
    routing::post,
    Json, Router,
};
use ring::hmac;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{Postgres, Transaction};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::{
    api::{ok, ApiError, DILARANG, GALAT_SERVER, PERMINTAAN_SALAH},
    audit::catat,
    auth::{buka_sesi, sha256_hex, token_acak, Sesi, TERLALU_SERING},
    batas::{KlienIp, JENDELA, MAKS_LOGIN_PER_MENIT},
    kredensial::SinkronKey,
    AppState,
};

const KONTEKS: &[u8] = b"usahaku:totp:v1";
const LANGKAH_DETIK: u64 = 30;
const MASA_TANTANGAN_MENIT: i32 = 5;
const MAKS_PERCOBAAN: i32 = 5;
const JUMLAH_CADANGAN: usize = 10;

const KODE_SALAH: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "KODE_SALAH",
    "Kode verifikasi salah atau sudah dipakai. Masukkan kode terbaru dari aplikasi autentikator.",
);
const TANTANGAN_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNAUTHORIZED,
    "TANTANGAN_TIDAK_VALID",
    "Waktu verifikasi habis. Masuk lagi dengan email dan kata sandi.",
);
const SUDAH_AKTIF: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "DUA_LANGKAH_SUDAH_AKTIF",
    "Verifikasi dua langkah sudah aktif.",
);
const BELUM_DIMULAI: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "DUA_LANGKAH_BELUM_DIMULAI",
    "Mulai pengaturan verifikasi dua langkah dulu.",
);
const BELUM_AKTIF: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "DUA_LANGKAH_BELUM_AKTIF",
    "Verifikasi dua langkah belum aktif.",
);

fn kunci(s: &AppState) -> Result<&SinkronKey, ApiError> {
    s.sinkron_key.as_deref().ok_or(ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "ENKRIPSI_BELUM_AKTIF",
        "Atur KUNCI_ENKRIPSI_SINKRON di server sebelum memakai verifikasi dua langkah.",
    ))
}

/// Rahasia terikat ke akunnya: salinan dari baris akun lain tidak bisa dibuka.
fn konteks(user: Uuid) -> Vec<u8> {
    [KONTEKS, user.as_bytes()].concat()
}

fn buka(s: &AppState, user: Uuid, tersimpan: &[u8]) -> Result<Vec<u8>, ApiError> {
    kunci(s)?.decrypt(&konteks(user), tersimpan)
}

/// Kode 6 digit satu langkah waktu (HOTP, RFC 4226). SHA-1 karena hanya itu yang didukung semua aplikasi autentikator.
fn kode(rahasia: &[u8], langkah: u64) -> u32 {
    let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, rahasia);
    let tag = hmac::sign(&key, &langkah.to_be_bytes());
    let h = tag.as_ref();
    let o = usize::from(h[19] & 0x0f);
    (u32::from_be_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]) & 0x7fff_ffff) % 1_000_000
}

/// Langkah waktu yang cocok dengan kode; satu langkah sebelum/sesudah diterima untuk jam ponsel yang meleset.
fn cocok(rahasia: &[u8], masukan: &str, detik: u64) -> Option<u64> {
    let masukan: String = masukan.chars().filter(|c| !c.is_whitespace()).collect();
    if masukan.len() != 6 || !masukan.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u32 = masukan.parse().ok()?;
    let t = detik / LANGKAH_DETIK;
    [t.saturating_sub(1), t, t + 1]
        .into_iter()
        .find(|&l| bool::from(kode(rahasia, l).ct_eq(&n)))
}

fn sekarang() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Base32 (RFC 4648) tanpa padding, format kunci yang diketik ke aplikasi autentikator.
fn base32(data: &[u8]) -> String {
    const ABJAD: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let (mut hasil, mut buf, mut bit) = (String::new(), 0u32, 0);
    for &b in data {
        buf = (buf << 8) | u32::from(b);
        bit += 8;
        while bit >= 5 {
            bit -= 5;
            hasil.push(char::from(ABJAD[((buf >> bit) & 31) as usize]));
        }
    }
    if bit > 0 {
        hasil.push(char::from(ABJAD[((buf << (5 - bit)) & 31) as usize]));
    }
    hasil
}

fn enkode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// Memeriksa kode; 5 kali salah dalam 15 menit mengunci akun dari percobaan kode (penghitung yang sama dengan login).
fn periksa(s: &AppState, user: Uuid, rahasia: &[u8], masukan: &str) -> Result<u64, ApiError> {
    let k = format!("2fa:{user}");
    if s.pembatas.terkunci(&k) {
        return Err(TERLALU_SERING);
    }
    let langkah = cocok(rahasia, masukan, sekarang());
    match langkah {
        Some(_) => s.pembatas.berhasil(&k),
        None => s.pembatas.gagal(&k),
    }
    langkah.ok_or(KODE_SALAH)
}

/// 10 kode cadangan baru: 8 huruf base32 (40 bit) ditampilkan `ABCD-EFGH`. Hasil: (teks untuk pengguna, hash tersimpan).
fn buat_cadangan() -> Result<(Vec<String>, Vec<String>), ApiError> {
    let (mut teks, mut hash) = (Vec::new(), Vec::new());
    for _ in 0..JUMLAH_CADANGAN {
        let mut b = [0u8; 5];
        getrandom::fill(&mut b).map_err(|_| GALAT_SERVER)?;
        let k = base32(&b);
        hash.push(sha256_hex(&k));
        teks.push(format!("{}-{}", &k[..4], &k[4..]));
    }
    Ok((teks, hash))
}

/// Masukan berbentuk kode cadangan (bukan kode 6 digit) → hash-nya; tanda hubung, spasi, dan huruf kecil diabaikan.
fn hash_cadangan(masukan: &str) -> Option<String> {
    let k: String = masukan
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect::<String>()
        .to_ascii_uppercase();
    (k.len() == 8
        && k.bytes()
            .all(|b| b.is_ascii_uppercase() || (b'2'..=b'7').contains(&b)))
    .then(|| sha256_hex(&k))
}

/// Seperti `periksa`, untuk kode cadangan (penghitung salah yang sama). Kode baru dihapus saat sesi dibuat.
async fn periksa_cadangan(s: &AppState, user: Uuid, hash: &str) -> Result<(), ApiError> {
    let k = format!("2fa:{user}");
    if s.pembatas.terkunci(&k) {
        return Err(TERLALU_SERING);
    }
    let ada: bool = sqlx::query_scalar("SELECT $2 = ANY(kode_cadangan) FROM users WHERE id = $1")
        .bind(user)
        .bind(hash)
        .fetch_one(&s.db)
        .await?;
    if ada {
        s.pembatas.berhasil(&k);
        Ok(())
    } else {
        s.pembatas.gagal(&k);
        Err(KODE_SALAH)
    }
}

async fn muat(s: &AppState, user: Uuid) -> Result<(Option<Vec<u8>>, bool), ApiError> {
    Ok(
        sqlx::query_as("SELECT totp_rahasia, totp_aktif FROM users WHERE id = $1")
            .bind(user)
            .fetch_one(&s.db)
            .await?,
    )
}

/// Dipanggil login setelah kata sandi benar pada akun ber-2FA: token tantangan (yang tersimpan hanya hash-nya).
pub(crate) async fn buat_tantangan(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    hash_sandi: &str,
) -> Result<String, sqlx::Error> {
    sqlx::query("DELETE FROM tantangan_login WHERE kedaluwarsa < now()")
        .execute(&mut **tx)
        .await?;
    let token = token_acak();
    sqlx::query(
        "INSERT INTO tantangan_login (id_hash, user_id, hash_sandi, kedaluwarsa)
         VALUES ($1, $2, $3, now() + make_interval(mins => $4))",
    )
    .bind(sha256_hex(&token))
    .bind(user)
    .bind(hash_sandi)
    .bind(MASA_TANTANGAN_MENIT)
    .execute(&mut **tx)
    .await?;
    Ok(token)
}

#[derive(Deserialize)]
struct Kode {
    kode: String,
}

#[derive(Deserialize)]
struct Verifikasi {
    tantangan: String,
    kode: String,
}

/// Langkah kedua login: tantangan dari `/auth/login` + kode dari aplikasi autentikator → sesi.
async fn verifikasi(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    body: Result<Json<Verifikasi>, JsonRejection>,
) -> Result<Response, ApiError> {
    if !s
        .laju
        .izinkan(&format!("login:{ip}"), MAKS_LOGIN_PER_MENIT, JENDELA)
    {
        return Err(TERLALU_SERING);
    }
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let id_hash = sha256_hex(&b.tantangan);
    // Tantangan batal bila kedaluwarsa, terlalu banyak salah, akun dinonaktifkan, 2FA dimatikan, atau kata sandi berubah.
    let (user_id, email, role, tersimpan): (Uuid, String, String, Vec<u8>) = sqlx::query_as(
        "SELECT u.id, u.email, u.role, u.totp_rahasia FROM tantangan_login t JOIN users u ON u.id = t.user_id
         WHERE t.id_hash = $1 AND t.kedaluwarsa > now() AND t.percobaan < $2
           AND u.aktif AND u.totp_aktif AND u.password_hash = t.hash_sandi",
    )
    .bind(&id_hash)
    .bind(MAKS_PERCOBAAN)
    .fetch_optional(&s.db)
    .await?
    .ok_or(TANTANGAN_TIDAK_VALID)?;
    let cadangan = hash_cadangan(&b.kode);
    let hasil = match &cadangan {
        Some(h) => periksa_cadangan(&s, user_id, h).await.map(|()| 0),
        None => periksa(&s, user_id, &buka(&s, user_id, &tersimpan)?, &b.kode),
    };
    let langkah = match hasil {
        Ok(l) => l,
        Err(e) => {
            sqlx::query("UPDATE tantangan_login SET percobaan = percobaan + 1 WHERE id_hash = $1")
                .bind(&id_hash)
                .execute(&s.db)
                .await?;
            catat(
                &s.db,
                Some(user_id),
                "login.2fa_gagal",
                None,
                json!({}),
                &ip,
            )
            .await?;
            return Err(e);
        }
    };
    let mut tx = s.db.begin().await?;
    let dipakai = sqlx::query("DELETE FROM tantangan_login WHERE id_hash = $1")
        .bind(&id_hash)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if dipakai == 0 {
        return Err(TANTANGAN_TIDAK_VALID);
    }
    // Kode yang sudah dipakai (mis. diintip dari layar) tidak berlaku lagi; kode cadangan dihapus.
    let terpakai = match &cadangan {
        Some(h) => sqlx::query_scalar::<_, Uuid>(
            "UPDATE users SET kode_cadangan = array_remove(kode_cadangan, $2)
             WHERE id = $1 AND aktif AND totp_aktif AND $2 = ANY(kode_cadangan) RETURNING id",
        )
        .bind(user_id)
        .bind(h),
        None => sqlx::query_scalar::<_, Uuid>(
            "UPDATE users SET totp_langkah = $2 WHERE id = $1 AND aktif AND totp_aktif AND totp_langkah < $2 RETURNING id",
        )
        .bind(user_id)
        .bind(langkah as i64),
    };
    terpakai.fetch_optional(&mut *tx).await?.ok_or(KODE_SALAH)?;
    buka_sesi(
        &s,
        tx,
        user_id,
        email,
        role,
        &ip,
        json!({ "dua_langkah": true, "kode_cadangan": cadangan.is_some() }),
    )
    .await
}

/// Membuat rahasia baru (belum aktif sampai dikonfirmasi dengan kode) dan kode QR untuk dipindai.
async fn mulai(State(s): State<AppState>, sesi: Sesi) -> Result<Json<Value>, ApiError> {
    if sesi.impersonated_by.is_some() {
        return Err(DILARANG);
    }
    let mut rahasia = [0u8; 20];
    getrandom::fill(&mut rahasia).map_err(|_| GALAT_SERVER)?;
    let tersimpan = kunci(&s)?.seal(&konteks(sesi.user_id), rahasia.to_vec())?;
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE users SET totp_rahasia = $2 WHERE id = $1 AND NOT totp_aktif RETURNING id",
    )
    .bind(sesi.user_id)
    .bind(tersimpan)
    .fetch_optional(&s.db)
    .await?
    .ok_or(SUDAH_AKTIF)?;
    let nama: String = sqlx::query_scalar("SELECT nama FROM pengaturan_aplikasi")
        .fetch_one(&s.db)
        .await?;
    let teks = base32(&rahasia);
    let (penerbit, akun) = (enkode(&nama), enkode(&sesi.email));
    let uri = format!(
        "otpauth://totp/{penerbit}:{akun}?secret={teks}&issuer={penerbit}&algorithm=SHA1&digits=6&period=30"
    );
    let qr = qrcode::QrCode::new(uri.as_bytes())
        .map_err(|_| GALAT_SERVER)?
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(200, 200)
        .build();
    Ok(ok(json!({ "rahasia": teks, "uri": uri, "qr_svg": qr })))
}

async fn aktifkan(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    sesi: Sesi,
    body: Result<Json<Kode>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    if sesi.impersonated_by.is_some() {
        return Err(DILARANG);
    }
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let (tersimpan, aktif) = muat(&s, sesi.user_id).await?;
    if aktif {
        return Err(SUDAH_AKTIF);
    }
    let tersimpan = tersimpan.ok_or(BELUM_DIMULAI)?;
    let langkah = periksa(
        &s,
        sesi.user_id,
        &buka(&s, sesi.user_id, &tersimpan)?,
        &b.kode,
    )?;
    let (kode_cadangan, hash) = buat_cadangan()?;
    let mut tx = s.db.begin().await?;
    // Rahasia harus yang tadi diperiksa (bukan hasil "mulai" lain yang terjadi bersamaan).
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE users SET totp_aktif = true, totp_langkah = $3, kode_cadangan = $4
         WHERE id = $1 AND NOT totp_aktif AND totp_rahasia = $2 RETURNING id",
    )
    .bind(sesi.user_id)
    .bind(&tersimpan)
    .bind(langkah as i64)
    .bind(&hash)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(BELUM_DIMULAI)?;
    // Sesi lain (yang mungkin dipegang orang lain) diakhiri; sesi ini tetap.
    let dicabut = sqlx::query("DELETE FROM sesi WHERE user_id = $1 AND id_hash <> $2")
        .bind(sesi.user_id)
        .bind(&sesi.id_hash)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    catat(
        &mut *tx,
        Some(sesi.user_id),
        "dua_langkah.aktif",
        None,
        json!({ "sesi_dicabut": dicabut }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(
        json!({ "dua_langkah": true, "kode_cadangan": kode_cadangan }),
    ))
}

/// Mengganti semua kode cadangan (yang lama tidak berlaku); butuh kode dari aplikasi autentikator.
async fn cadangan_baru(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    sesi: Sesi,
    body: Result<Json<Kode>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    if sesi.impersonated_by.is_some() {
        return Err(DILARANG);
    }
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let (tersimpan, aktif) = muat(&s, sesi.user_id).await?;
    let tersimpan = tersimpan.filter(|_| aktif).ok_or(BELUM_AKTIF)?;
    let langkah = periksa(
        &s,
        sesi.user_id,
        &buka(&s, sesi.user_id, &tersimpan)?,
        &b.kode,
    )?;
    let (kode_cadangan, hash) = buat_cadangan()?;
    let mut tx = s.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE users SET kode_cadangan = $3, totp_langkah = $2
         WHERE id = $1 AND totp_aktif AND totp_langkah < $2 RETURNING id",
    )
    .bind(sesi.user_id)
    .bind(langkah as i64)
    .bind(&hash)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(KODE_SALAH)?;
    catat(
        &mut *tx,
        Some(sesi.user_id),
        "dua_langkah.kode_cadangan_baru",
        None,
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "kode_cadangan": kode_cadangan })))
}

async fn nonaktifkan(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    sesi: Sesi,
    body: Result<Json<Kode>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    if sesi.impersonated_by.is_some() {
        return Err(DILARANG);
    }
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let (tersimpan, aktif) = muat(&s, sesi.user_id).await?;
    let tersimpan = tersimpan.filter(|_| aktif).ok_or(BELUM_AKTIF)?;
    let langkah = periksa(
        &s,
        sesi.user_id,
        &buka(&s, sesi.user_id, &tersimpan)?,
        &b.kode,
    )?;
    let mut tx = s.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE users SET totp_aktif = false, totp_rahasia = NULL, totp_langkah = 0, kode_cadangan = '{}'
         WHERE id = $1 AND totp_aktif AND totp_langkah < $2 RETURNING id",
    )
    .bind(sesi.user_id)
    .bind(langkah as i64)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(KODE_SALAH)?;
    catat(
        &mut *tx,
        Some(sesi.user_id),
        "dua_langkah.nonaktif",
        None,
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "dua_langkah": false })))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/login/2fa", post(verifikasi))
        .route("/auth/2fa/mulai", post(mulai))
        .route("/auth/2fa/aktifkan", post(aktifkan))
        .route("/auth/2fa/nonaktifkan", post(nonaktifkan))
        .route("/auth/2fa/kode-cadangan", post(cadangan_baru))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::{http::header, Router};
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

    #[test]
    fn kode_dan_base32_sesuai_rfc() {
        // RFC 6238 lampiran B (SHA-1), 6 digit terakhir; RFC 4648 bagian 10.
        let rahasia = b"12345678901234567890";
        assert_eq!(kode(rahasia, 59 / 30), 287_082);
        assert_eq!(kode(rahasia, 1_111_111_109 / 30), 81_804);
        assert_eq!(kode(rahasia, 2_000_000_000 / 30), 279_037);
        assert_eq!(base32(rahasia), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        assert_eq!(base32(b"foobar"), "MZXW6YTBOI");
        // Toleransi satu langkah, kode harus 6 digit; spasi diabaikan.
        assert_eq!(cocok(rahasia, "287 082", 59 + 30), Some(1));
        assert_eq!(cocok(rahasia, "287082", 59 + 60), None);
        assert_eq!(cocok(rahasia, "28708", 59), None);
        assert_eq!(cocok(rahasia, "28708a", 59), None);
    }

    fn app_2fa(db: &PgPool) -> Router {
        let mut s = AppState::baru(db.clone(), false);
        s.sinkron_key = Some(Arc::new(SinkronKey::parse(&"ab".repeat(32)).unwrap()));
        crate::app(s, "/tidak-ada")
    }

    async fn rahasia(db: &PgPool, user: Uuid) -> Vec<u8> {
        let tersimpan: Vec<u8> = sqlx::query_scalar("SELECT totp_rahasia FROM users WHERE id = $1")
            .bind(user)
            .fetch_one(db)
            .await
            .unwrap();
        SinkronKey::parse(&"ab".repeat(32))
            .unwrap()
            .decrypt(&konteks(user), &tersimpan)
            .unwrap()
    }

    fn kode_ke(rahasia: &[u8], geser: u64) -> String {
        format!("{:06}", kode(rahasia, sekarang() / LANGKAH_DETIK + geser))
    }

    /// Kode 6 digit yang pasti tidak cocok dengan langkah mana pun di jendela sekarang.
    fn kode_salah(rahasia: &[u8]) -> String {
        let t = sekarang() / LANGKAH_DETIK;
        let jendela: Vec<u32> = (t - 1..=t + 2).map(|l| kode(rahasia, l)).collect();
        let n = (0..).find(|n| !jendela.contains(n)).unwrap();
        format!("{n:06}")
    }

    async fn login(app: &Router, email: &str) -> (StatusCode, bool, serde_json::Value) {
        let (status, h, body) = kirim_ke(
            app.clone(),
            "POST",
            "/api/v1/auth/login",
            json!({ "email": email, "kata_sandi": SANDI }),
            None,
        )
        .await;
        (status, h.contains_key(header::SET_COOKIE), body)
    }

    async fn langkah2(
        app: &Router,
        tantangan: &str,
        kode: &str,
    ) -> (StatusCode, bool, serde_json::Value) {
        let (status, h, body) = kirim_ke(
            app.clone(),
            "POST",
            "/api/v1/auth/login/2fa",
            json!({ "tantangan": tantangan, "kode": kode }),
            None,
        )
        .await;
        (status, h.contains_key(header::SET_COOKIE), body)
    }

    /// Menyalakan 2FA akun lewat API; mengembalikan rahasia dan kode yang dipakai untuk mengaktifkan.
    async fn nyalakan(app: &Router, db: &PgPool, user: Uuid, cookie: &str) -> (Vec<u8>, String) {
        let (status, _, body) = kirim_ke(
            app.clone(),
            "POST",
            "/api/v1/auth/2fa/mulai",
            json!({}),
            Some(cookie),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let uri = body["data"]["uri"].as_str().unwrap();
        assert!(
            uri.starts_with("otpauth://totp/UsahaKu:pemilik%40x.id?secret="),
            "{uri}"
        );
        assert!(body["data"]["qr_svg"].as_str().unwrap().contains("<svg"));
        let r = rahasia(db, user).await;
        assert_eq!(body["data"]["rahasia"], base32(&r));
        let dipakai = kode_ke(&r, 0);
        let (status, _, body) = kirim_ke(
            app.clone(),
            "POST",
            "/api/v1/auth/2fa/aktifkan",
            json!({ "kode": dipakai }),
            Some(cookie),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["data"]["kode_cadangan"].as_array().map(Vec::len),
            Some(JUMLAH_CADANGAN)
        );
        (r, dipakai)
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn login_dengan_2fa_butuh_kode_dan_kode_tidak_bisa_dipakai_ulang(db: PgPool) {
        let app = app_2fa(&db);
        let user = buat_user(&db, "pemilik@x.id", "owner").await;
        let cookie = masuk(&db, "pemilik@x.id").await;
        let lain = masuk(&db, "pemilik@x.id").await;
        let (r, dipakai) = nyalakan(&app, &db, user, &cookie).await;
        // Mengaktifkan 2FA mengakhiri sesi lain; sesi ini tetap dan profil menandai 2FA aktif.
        let (status, _, saya) = kirim_ke(
            app.clone(),
            "GET",
            "/api/v1/auth/saya",
            json!(null),
            Some(&cookie),
        )
        .await;
        assert_eq!(
            (status, saya["data"]["dua_langkah"].as_bool()),
            (StatusCode::OK, Some(true))
        );
        assert_eq!(
            kirim_ke(
                app.clone(),
                "GET",
                "/api/v1/auth/saya",
                json!(null),
                Some(&lain)
            )
            .await
            .0,
            StatusCode::UNAUTHORIZED
        );

        // Kata sandi benar saja tidak memberi sesi.
        let (status, ada_cookie, body) = login(&app, "pemilik@x.id").await;
        assert_eq!((status, ada_cookie), (StatusCode::OK, false), "{body}");
        assert_eq!(body["data"]["perlu_2fa"], true);
        let tantangan = body["data"]["tantangan"].as_str().unwrap().to_string();
        let tersimpan: String = sqlx::query_scalar("SELECT id_hash FROM tantangan_login")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(
            tersimpan,
            sha256_hex(&tantangan),
            "yang tersimpan hanya hash"
        );

        // Kode yang dipakai saat mengaktifkan tidak bisa dipakai lagi; kode salah ditolak.
        let (status, ada_cookie, body) = langkah2(&app, &tantangan, &dipakai).await;
        assert_eq!(
            (status, ada_cookie, body["error"]["kode"].as_str()),
            (StatusCode::UNPROCESSABLE_ENTITY, false, Some("KODE_SALAH"))
        );
        let (status, _, body) = langkah2(&app, &tantangan, &kode_salah(&r)).await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (StatusCode::UNPROCESSABLE_ENTITY, Some("KODE_SALAH"))
        );

        // Kode berikutnya membuka sesi; tantangan hanya sekali pakai.
        let (status, ada_cookie, body) = langkah2(&app, &tantangan, &kode_ke(&r, 1)).await;
        assert_eq!((status, ada_cookie), (StatusCode::OK, true), "{body}");
        assert_eq!(body["data"]["email"], "pemilik@x.id");
        let (status, _, body) = langkah2(&app, &tantangan, &kode_ke(&r, 1)).await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (StatusCode::UNAUTHORIZED, Some("TANTANGAN_TIDAK_VALID"))
        );
        let aksi: Vec<String> = sqlx::query_scalar("SELECT aksi FROM audit_log ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
        assert!(
            aksi.contains(&"dua_langkah.aktif".into()) && aksi.contains(&"login.2fa_gagal".into()),
            "{aksi:?}"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kode_cadangan_sekali_pakai_dan_bisa_diganti(db: PgPool) {
        let app = app_2fa(&db);
        let user = buat_user(&db, "pemilik@x.id", "owner").await;
        let cookie = masuk(&db, "pemilik@x.id").await;
        // Kode cadangan dikembalikan saat aktif; nyalakan() membuang respons, jadi minta set baru dengan kode TOTP.
        let (r, _) = nyalakan(&app, &db, user, &cookie).await;
        let baru = |kode: String| {
            let (app, cookie) = (app.clone(), cookie.clone());
            async move {
                kirim_ke(
                    app,
                    "POST",
                    "/api/v1/auth/2fa/kode-cadangan",
                    json!({ "kode": kode }),
                    Some(&cookie),
                )
                .await
            }
        };
        let (status, _, body) = baru(kode_ke(&r, 1)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let kode: Vec<String> =
            serde_json::from_value(body["data"]["kode_cadangan"].clone()).unwrap();
        assert_eq!(kode.len(), JUMLAH_CADANGAN);
        assert!(
            kode[0].len() == 9 && kode[0].as_bytes()[4] == b'-',
            "{kode:?}"
        );
        // Kode TOTP yang sama tidak bisa dipakai ulang untuk mengganti lagi.
        assert_eq!(
            baru(kode_ke(&r, 1)).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let tersimpan: Vec<String> = sqlx::query_scalar("SELECT unnest(kode_cadangan) FROM users")
            .fetch_all(&db)
            .await
            .unwrap();
        assert_eq!(tersimpan.len(), JUMLAH_CADANGAN);
        assert!(
            tersimpan.contains(&sha256_hex(&kode[0].replace('-', ""))),
            "yang tersimpan hanya hash"
        );

        let tantangan = |b: serde_json::Value| b["data"]["tantangan"].as_str().unwrap().to_string();
        // Huruf kecil dan tanpa tanda hubung tetap diterima; kode yang sama ditolak setelah dipakai.
        let masukan = kode[0].replace('-', " ").to_lowercase();
        let (status, ada_cookie, body) = langkah2(
            &app,
            &tantangan(login(&app, "pemilik@x.id").await.2),
            &masukan,
        )
        .await;
        assert_eq!((status, ada_cookie), (StatusCode::OK, true), "{body}");
        let (status, _, body) = langkah2(
            &app,
            &tantangan(login(&app, "pemilik@x.id").await.2),
            &kode[0],
        )
        .await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (StatusCode::UNPROCESSABLE_ENTITY, Some("KODE_SALAH"))
        );
        let (_, _, saya) = kirim_ke(
            app.clone(),
            "GET",
            "/api/v1/auth/saya",
            json!(null),
            Some(&cookie),
        )
        .await;
        assert_eq!(saya["data"]["kode_cadangan_sisa"], 9);

        // Setelah diganti, kode lama tidak berlaku.
        // Kode langkah berikutnya sudah dipakai di atas; anggap waktu sudah berjalan.
        sqlx::query("UPDATE users SET totp_langkah = 0")
            .execute(&db)
            .await
            .unwrap();
        let (status, _, _) = baru(kode_ke(&r, 0)).await;
        assert_eq!(status, StatusCode::OK);
        let (status, _, _) = langkah2(
            &app,
            &tantangan(login(&app, "pemilik@x.id").await.2),
            &kode[1],
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn tantangan_batal_bila_kedaluwarsa_sandi_berubah_atau_terlalu_banyak_salah(db: PgPool) {
        let app = app_2fa(&db);
        let user = buat_user(&db, "pemilik@x.id", "owner").await;
        let cookie = masuk(&db, "pemilik@x.id").await;
        let (r, _) = nyalakan(&app, &db, user, &cookie).await;
        let tantangan = |b: serde_json::Value| b["data"]["tantangan"].as_str().unwrap().to_string();

        let t = tantangan(login(&app, "pemilik@x.id").await.2);
        sqlx::query("UPDATE tantangan_login SET kedaluwarsa = now() - interval '1 second'")
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(
            langkah2(&app, &t, &kode_ke(&r, 1)).await.0,
            StatusCode::UNAUTHORIZED,
            "kedaluwarsa"
        );

        let t = tantangan(login(&app, "pemilik@x.id").await.2);
        sqlx::query("UPDATE users SET password_hash = 'diganti'")
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(
            langkah2(&app, &t, &kode_ke(&r, 1)).await.0,
            StatusCode::UNAUTHORIZED,
            "kata sandi berubah"
        );
        sqlx::query("UPDATE users SET password_hash = $1")
            .bind(crate::auth::hash_kata_sandi(SANDI))
            .execute(&db)
            .await
            .unwrap();

        // 5 kode salah: tantangan mati, dan akun terkunci dari percobaan kode walau lewat tantangan baru.
        let t = tantangan(login(&app, "pemilik@x.id").await.2);
        for _ in 0..MAKS_PERCOBAAN {
            assert_eq!(
                langkah2(&app, &t, &kode_salah(&r)).await.0,
                StatusCode::UNPROCESSABLE_ENTITY
            );
        }
        assert_eq!(
            langkah2(&app, &t, &kode_ke(&r, 1)).await.0,
            StatusCode::UNAUTHORIZED
        );
        let t = tantangan(login(&app, "pemilik@x.id").await.2);
        let (status, ada_cookie, _) = langkah2(&app, &t, &kode_ke(&r, 1)).await;
        assert_eq!((status, ada_cookie), (StatusCode::TOO_MANY_REQUESTS, false));
        // Tantangan acak tidak dikenal.
        assert_eq!(
            langkah2(&app, "palsu", "123456").await.0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn mematikan_2fa_butuh_kode_dan_superadmin_bisa_mereset(db: PgPool) {
        let app = app_2fa(&db);
        let user = buat_user(&db, "pemilik@x.id", "owner").await;
        buat_tenant(&db, "Warung", user).await;
        let cookie = masuk(&db, "pemilik@x.id").await;
        let (r, _) = nyalakan(&app, &db, user, &cookie).await;
        let matikan = |kode: String| {
            let (app, cookie) = (app.clone(), cookie.clone());
            async move {
                kirim_ke(
                    app,
                    "POST",
                    "/api/v1/auth/2fa/nonaktifkan",
                    json!({ "kode": kode }),
                    Some(&cookie),
                )
                .await
                .0
            }
        };
        assert_eq!(
            matikan(kode_salah(&r)).await,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(matikan(kode_ke(&r, 1)).await, StatusCode::OK);
        let (status, ada_cookie, _) = login(&app, "pemilik@x.id").await;
        assert_eq!(
            (status, ada_cookie),
            (StatusCode::OK, true),
            "tanpa 2FA login langsung"
        );
        assert_eq!(
            matikan(kode_ke(&r, 1)).await,
            StatusCode::CONFLICT,
            "sudah mati"
        );

        // Superadmin mereset 2FA pemilik yang kehilangan ponsel; superadmin lain tidak bisa direset lewat web.
        nyalakan(&app, &db, user, &cookie).await;
        let admin = buat_user(&db, "admin@x.id", "superadmin").await;
        let c_admin = masuk(&db, "admin@x.id").await;
        let reset = |id: Uuid, c: String| {
            let app = app.clone();
            async move {
                kirim_ke(
                    app,
                    "DELETE",
                    &format!("/api/v1/admin/pengguna/{id}/2fa"),
                    json!(null),
                    Some(&c),
                )
                .await
                .0
            }
        };
        assert_eq!(
            reset(user, cookie.clone()).await,
            StatusCode::FORBIDDEN,
            "pemilik bukan superadmin"
        );
        assert_eq!(reset(admin, c_admin.clone()).await, StatusCode::NOT_FOUND);
        assert_eq!(reset(user, c_admin.clone()).await, StatusCode::OK);
        let (aktif, ada): (bool, bool) =
            sqlx::query_as("SELECT totp_aktif, totp_rahasia IS NOT NULL FROM users WHERE id = $1")
                .bind(user)
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!((aktif, ada), (false, false));
        let (_, _, daftar) = kirim_ke(
            app.clone(),
            "GET",
            "/api/v1/admin/pengguna",
            json!(null),
            Some(&c_admin),
        )
        .await;
        assert_eq!(daftar["data"][0]["dua_langkah"], false);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn impersonate_dan_server_tanpa_kunci_tidak_bisa_menyalakan_2fa(db: PgPool) {
        let admin = buat_user(&db, "admin@x.id", "superadmin").await;
        let pemilik = buat_user(&db, "pemilik@x.id", "owner").await;
        sqlx::query("INSERT INTO sesi (id_hash, user_id, kedaluwarsa, impersonated_by) VALUES ($1, $2, now() + interval '1 hour', $3)")
            .bind(sha256_hex("imp"))
            .bind(pemilik)
            .bind(admin)
            .execute(&db)
            .await
            .unwrap();
        for path in ["mulai", "aktifkan", "nonaktifkan"] {
            let (status, _, _) = kirim_ke(
                app_2fa(&db),
                "POST",
                &format!("/api/v1/auth/2fa/{path}"),
                json!({ "kode": "123456" }),
                Some("imp"),
            )
            .await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{path}");
        }
        let cookie = masuk(&db, "pemilik@x.id").await;
        let (status, _, body) = kirim(
            &db,
            "POST",
            "/api/v1/auth/2fa/mulai",
            json!({}),
            Some(&cookie),
        )
        .await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Some("ENKRIPSI_BELUM_AKTIF")
            )
        );
        // Tanpa sesi ditolak; aktifkan tanpa mulai ditolak.
        assert_eq!(
            kirim(&db, "POST", "/api/v1/auth/2fa/mulai", json!({}), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let (status, _, _) = kirim_ke(
            app_2fa(&db),
            "POST",
            "/api/v1/auth/2fa/aktifkan",
            json!({ "kode": "123456" }),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }
}
