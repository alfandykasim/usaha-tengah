//! SMTP (pengaturan superadmin) dan atur ulang kata sandi lewat email. Kontrak: docs/api/auth.md dan docs/api/admin.md.
use std::time::Duration;

use axum::{
    extract::{rejection::JsonRejection, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use lettre::{
    message::{header::ContentType, Mailbox},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    admin::Superadmin,
    api::{ok, ApiError, DATA_TIDAK_VALID, GALAT_SERVER, PERMINTAAN_SALAH},
    audit::catat,
    auth::{hash_kata_sandi, sha256_hex, token_acak},
    batas::KlienIp,
    kredensial::SinkronKey,
    AppState,
};

const CONTEXT: &[u8] = b"usahaku:smtp-password:v1";
const MASA_TOKEN_MENIT: i64 = 60;
const TERLALU_SERING: ApiError = ApiError::new(
    StatusCode::TOO_MANY_REQUESTS,
    "TERLALU_SERING",
    "Terlalu banyak percobaan. Coba lagi beberapa menit lagi.",
);
const TOKEN_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "TOKEN_TIDAK_VALID",
    "Tautan atur ulang tidak valid atau sudah kedaluwarsa. Minta tautan baru.",
);

pub(crate) struct Smtp {
    pub aktif: bool,
    pub notifikasi: bool,
    pub host: String,
    port: u16,
    mode: String,
    username: String,
    password: Option<String>,
    dari_email: String,
    dari_nama: String,
    pub url_publik: String,
}

fn kunci(s: &AppState) -> Result<&SinkronKey, ApiError> {
    s.sinkron_key.as_deref().ok_or(ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "ENKRIPSI_BELUM_AKTIF",
        "Atur KUNCI_ENKRIPSI_SINKRON di server sebelum menyimpan kata sandi SMTP.",
    ))
}

pub(crate) async fn muat(s: &AppState) -> Result<Smtp, ApiError> {
    type Baris = (
        bool,
        String,
        i32,
        String,
        String,
        Option<Vec<u8>>,
        String,
        String,
        String,
        bool,
    );
    let (aktif, host, port, mode, username, sandi, dari_email, dari_nama, url_publik, notifikasi): Baris =
        sqlx::query_as(
            "SELECT aktif, host, port, mode, username, password, dari_email, dari_nama, url_publik, notifikasi FROM pengaturan_smtp",
        )
        .fetch_one(&s.db)
        .await?;
    let password = match sandi {
        Some(b) => {
            Some(String::from_utf8(kunci(s)?.decrypt(CONTEXT, &b)?).map_err(|_| GALAT_SERVER)?)
        }
        None => None,
    };
    Ok(Smtp {
        aktif,
        notifikasi,
        host,
        port: port as u16,
        mode,
        username,
        password,
        dari_email,
        dari_nama,
        url_publik,
    })
}

fn alamat(email: &str) -> bool {
    let e = email.trim();
    e.len() <= 254
        && e.split_once('@').is_some_and(|(a, b)| {
            !a.is_empty() && b.contains('.') && !e.contains(char::is_whitespace)
        })
}

fn pengirim(c: &Smtp) -> Result<Mailbox, String> {
    format!(
        "{} <{}>",
        c.dari_nama.replace(['<', '>', '"'], ""),
        c.dari_email
    )
    .parse()
    .map_err(|e| format!("Alamat pengirim tidak valid: {e}"))
}

/// Mengirim satu email teks lewat SMTP tersimpan. Galat dikembalikan sebagai teks untuk ditampilkan ke superadmin.
pub(crate) async fn kirim(c: &Smtp, ke: &str, subjek: &str, isi: String) -> Result<(), String> {
    let pesan = Message::builder()
        .from(pengirim(c)?)
        .to(ke
            .parse()
            .map_err(|e| format!("Alamat tujuan tidak valid: {e}"))?)
        .subject(subjek)
        .header(ContentType::TEXT_PLAIN)
        .body(isi)
        .map_err(|e| e.to_string())?;
    let dasar = match c.mode.as_str() {
        "ssl" => AsyncSmtpTransport::<Tokio1Executor>::relay(&c.host),
        "none" => Ok(AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(
            &c.host,
        )),
        _ => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&c.host),
    }
    .map_err(|e| e.to_string())?;
    let mut dasar = dasar.port(c.port).timeout(Some(Duration::from_secs(15)));
    if !c.username.is_empty() {
        dasar = dasar.credentials(Credentials::new(
            c.username.clone(),
            c.password.clone().unwrap_or_default(),
        ));
    }
    dasar
        .build()
        .send(pesan)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

async fn baca(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let (aktif, host, port, mode, username, ada, dari_email, dari_nama, url_publik, notifikasi): (bool, String, i32, String, String, bool, String, String, String, bool) =
        sqlx::query_as("SELECT aktif, host, port, mode, username, password IS NOT NULL, dari_email, dari_nama, url_publik, notifikasi FROM pengaturan_smtp")
            .fetch_one(&s.db)
            .await?;
    Ok(ok(json!({
        "aktif": aktif, "host": host, "port": port, "mode": mode, "username": username, "ada_kata_sandi": ada,
        "dari_email": dari_email, "dari_nama": dari_nama, "url_publik": url_publik, "notifikasi": notifikasi, "enkripsi": s.sinkron_key.is_some(),
    })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Simpan {
    aktif: bool,
    #[serde(default)]
    notifikasi: bool,
    host: String,
    port: i32,
    mode: String,
    username: String,
    /// `None` = biarkan; `Some("")` = hapus; selain itu ganti.
    kata_sandi: Option<String>,
    dari_email: String,
    dari_nama: String,
    url_publik: String,
}

async fn simpan(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    body: Result<Json<Simpan>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let url = b.url_publik.trim().trim_end_matches('/').to_string();
    let host = b.host.trim().to_string();
    let valid = (1..=65535).contains(&b.port)
        && ["starttls", "ssl", "none"].contains(&b.mode.as_str())
        && host.len() <= 253
        && !host.contains(char::is_whitespace)
        && b.username.len() <= 254
        && b.dari_nama.len() <= 100
        && url.len() <= 300
        && (url.is_empty() || url.starts_with("http://") || url.starts_with("https://"))
        && (b.dari_email.trim().is_empty() || alamat(&b.dari_email))
        && b.kata_sandi.as_ref().is_none_or(|k| k.len() <= 1024)
        && (!b.aktif || (!host.is_empty() && alamat(&b.dari_email) && !url.is_empty()));
    if !valid {
        return Err(DATA_TIDAK_VALID);
    }
    let sandi: Option<Option<Vec<u8>>> = match b.kata_sandi.as_deref() {
        None => None,
        Some("") => Some(None),
        Some(k) => Some(Some(kunci(&s)?.seal(CONTEXT, k.as_bytes().to_vec())?)),
    };
    let mut tx = s.db.begin().await?;
    sqlx::query(
        "UPDATE pengaturan_smtp SET aktif=$1, host=$2, port=$3, mode=$4, username=$5, dari_email=$6, dari_nama=$7, url_publik=$8, notifikasi=$11,
         password = CASE WHEN $9 THEN $10 ELSE password END",
    )
    .bind(b.aktif)
    .bind(&host)
    .bind(b.port)
    .bind(&b.mode)
    .bind(b.username.trim())
    .bind(b.dari_email.trim())
    .bind(b.dari_nama.trim())
    .bind(&url)
    .bind(sandi.is_some())
    .bind(sandi.flatten())
    .bind(b.notifikasi && b.aktif)
    .execute(&mut *tx)
    .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "smtp.ubah",
        None,
        json!({ "aktif": b.aktif, "host": host }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "tersimpan": true })))
}

#[derive(Deserialize)]
struct Uji {
    ke: String,
}

async fn uji(
    State(s): State<AppState>,
    _: Superadmin,
    body: Result<Json<Uji>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    if !alamat(&b.ke) {
        return Err(DATA_TIDAK_VALID);
    }
    let c = muat(&s).await?;
    if c.host.is_empty() {
        return Ok(ok(
            json!({ "terkirim": false, "pesan": "Isi dan simpan host SMTP dulu." }),
        ));
    }
    Ok(ok(
        match kirim(
            &c,
            b.ke.trim(),
            "Email uji UsahaKu",
            "Email uji dari server UsahaCentrall. Pengaturan SMTP berfungsi.".into(),
        )
        .await
        {
            Ok(()) => json!({ "terkirim": true, "pesan": "Email uji terkirim." }),
            Err(e) => {
                tracing::warn!("email uji gagal: {e}");
                json!({ "terkirim": false, "pesan": format!("Gagal mengirim: {e}") })
            }
        },
    ))
}

#[derive(Deserialize)]
struct Lupa {
    email: String,
}

/// Jawaban selalu sama (akun ada atau tidak, SMTP aktif atau tidak) agar tidak bisa dipakai menebak akun.
async fn lupa_sandi(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    body: Result<Json<Lupa>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let email = b.email.trim().to_lowercase();
    if !alamat(&email) {
        return Err(DATA_TIDAK_VALID);
    }
    let jam = Duration::from_secs(3600);
    if !s.laju.izinkan(&format!("lupa-ip:{ip}"), 10, jam)
        || !s.laju.izinkan(&format!("lupa:{email}"), 3, jam)
    {
        return Err(TERLALU_SERING);
    }
    let jawab = || ok(json!({ "diproses": true }));
    let c = muat(&s).await?;
    if !c.aktif || c.host.is_empty() {
        return Ok(jawab());
    }
    let user: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM users WHERE lower(email) = $1 AND aktif")
            .bind(&email)
            .fetch_optional(&s.db)
            .await?;
    let Some(user_id) = user else {
        return Ok(jawab());
    };
    let token = token_acak();
    sqlx::query("DELETE FROM reset_sandi WHERE user_id = $1 OR berakhir < now()")
        .bind(user_id)
        .execute(&s.db)
        .await?;
    sqlx::query("INSERT INTO reset_sandi (token_hash, user_id, berakhir) VALUES ($1, $2, now() + make_interval(mins => $3))")
        .bind(sha256_hex(&token))
        .bind(user_id)
        .bind(MASA_TOKEN_MENIT as i32)
        .execute(&s.db)
        .await?;
    catat(
        &s.db,
        Some(user_id),
        "kata_sandi.lupa",
        None,
        json!({}),
        &ip,
    )
    .await?;
    let isi = format!(
        "Halo,\n\nKami menerima permintaan atur ulang kata sandi untuk akun UsahaKu Anda.\nBuka tautan berikut dalam {MASA_TOKEN_MENIT} menit untuk memilih kata sandi baru:\n\n{}/atur-ulang?token={token}\n\nBila bukan Anda yang meminta, abaikan email ini; kata sandi Anda tidak berubah.\n",
        c.url_publik
    );
    // Dikirim di latar belakang supaya waktu jawaban tidak membedakan akun yang ada dan tidak.
    tokio::spawn(async move {
        if let Err(e) = kirim(&c, &email, "Atur ulang kata sandi UsahaKu", isi).await {
            tracing::warn!("email atur ulang gagal: {e}");
        }
    });
    Ok(jawab())
}

#[derive(Deserialize)]
struct Atur {
    token: String,
    kata_sandi_baru: String,
}

async fn atur_ulang(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    body: Result<Json<Atur>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    if !(8..=1024).contains(&b.kata_sandi_baru.len()) || b.token.len() > 128 {
        return Err(DATA_TIDAK_VALID);
    }
    if !s
        .laju
        .izinkan(&format!("atur:{ip}"), 20, Duration::from_secs(900))
    {
        return Err(TERLALU_SERING);
    }
    let hash = tokio::task::spawn_blocking(move || hash_kata_sandi(&b.kata_sandi_baru))
        .await
        .map_err(|_| GALAT_SERVER)?;
    let mut tx = s.db.begin().await?;
    // Token dipakai sekali: DELETE ... RETURNING membuat dua permintaan serentak tidak sama-sama berhasil.
    let user: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM reset_sandi r USING users u WHERE r.token_hash = $1 AND r.berakhir > now() AND u.id = r.user_id AND u.aktif RETURNING r.user_id",
    )
    .bind(sha256_hex(&b.token))
    .fetch_optional(&mut *tx)
    .await?;
    let Some(user_id) = user else {
        return Err(TOKEN_TIDAK_VALID);
    };
    sqlx::query("UPDATE users SET password_hash = $2 WHERE id = $1")
        .bind(user_id)
        .bind(hash)
        .execute(&mut *tx)
        .await?;
    let dicabut = sqlx::query("DELETE FROM sesi WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM reset_sandi WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(user_id),
        "kata_sandi.reset",
        None,
        json!({ "sesi_dicabut": dicabut.rows_affected() }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({})))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/smtp", get(baca).put(simpan))
        .route("/admin/smtp/uji", post(uji))
        .route("/auth/lupa-sandi", post(lupa_sandi))
        .route("/auth/atur-ulang", post(atur_ulang))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::sha256_hex;
    use crate::tes_util::{buat_user, kirim as kirim_tes, kirim_ke, masuk, SANDI};
    use axum::http::StatusCode;
    use sqlx::PgPool;
    use std::sync::Arc;
    use tokio::{
        io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
        sync::mpsc,
    };
    use uuid::Uuid;

    /// SMTP palsu: menjawab seperlunya dan menyerahkan badan tiap email lewat saluran.
    async fn smtp_palsu() -> (u16, mpsc::UnboundedReceiver<String>) {
        let dengar = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = dengar.local_addr().unwrap().port();
        let (tx, rx) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            loop {
                let Ok((sock, _)) = dengar.accept().await else {
                    return;
                };
                let tx = tx.clone();
                tokio::spawn(async move {
                    let (r, mut w) = sock.into_split();
                    let mut r = BufReader::new(r);
                    w.write_all(b"220 palsu\r\n").await.unwrap();
                    let (mut data, mut badan) = (false, String::new());
                    let mut baris = String::new();
                    while r.read_line(&mut baris).await.unwrap_or(0) > 0 {
                        if data {
                            if baris == ".\r\n" {
                                data = false;
                                let _ = tx.send(std::mem::take(&mut badan));
                                w.write_all(b"250 ok\r\n").await.unwrap();
                            } else {
                                badan.push_str(&baris);
                            }
                        } else {
                            let u = baris.to_uppercase();
                            let jawab: &[u8] = if u.starts_with("DATA") {
                                data = true;
                                b"354 go\r\n"
                            } else if u.starts_with("QUIT") {
                                b"221 bye\r\n"
                            } else {
                                b"250 ok\r\n"
                            };
                            w.write_all(jawab).await.unwrap();
                        }
                        baris.clear();
                    }
                });
            }
        });
        (port, rx)
    }

    fn token_dari(badan: &str) -> String {
        let rapi = badan.replace("=\r\n", "").replace("=3D", "=");
        rapi.split("token=")
            .nth(1)
            .unwrap()
            .chars()
            .take(64)
            .collect()
    }

    async fn siapkan(db: &PgPool) -> (axum::Router, String, mpsc::UnboundedReceiver<String>) {
        buat_user(db, "admin@x.id", "superadmin").await;
        buat_user(db, "a@x.id", "owner").await;
        let admin = masuk(db, "admin@x.id").await;
        let mut s = AppState::baru(db.clone(), false);
        s.sinkron_key = Some(Arc::new(SinkronKey::parse(&"ab".repeat(32)).unwrap()));
        let app = crate::app(s, "/tidak-ada");
        let (port, rx) = smtp_palsu().await;
        let (st, _, b) = kirim_ke(
            app.clone(),
            "PUT",
            "/api/v1/admin/smtp",
            json!({ "aktif": true, "host": "127.0.0.1", "port": port, "mode": "none", "username": "", "kata_sandi": "rahasia-smtp",
                    "dari_email": "noreply@x.id", "dari_nama": "UsahaKu", "url_publik": "https://app.x.id/" }),
            Some(&admin),
        )
        .await;
        assert_eq!(st, 200, "{b}");
        (app, admin, rx)
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn pengaturan_smtp_hanya_superadmin_dan_kata_sandi_tidak_bocor(db: PgPool) {
        let (app, admin, _rx) = siapkan(&db).await;
        let pemilik = masuk(&db, "a@x.id").await;
        assert_eq!(
            kirim_ke(
                app.clone(),
                "GET",
                "/api/v1/admin/smtp",
                json!({}),
                Some(&pemilik)
            )
            .await
            .0,
            403
        );
        assert_eq!(
            kirim_ke(app.clone(), "GET", "/api/v1/admin/smtp", json!({}), None)
                .await
                .0,
            401
        );
        let (_, _, b) = kirim_ke(
            app.clone(),
            "GET",
            "/api/v1/admin/smtp",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(
            (
                b["data"]["ada_kata_sandi"].as_bool(),
                b["data"]["url_publik"].as_str()
            ),
            (Some(true), Some("https://app.x.id"))
        );
        assert!(!b.to_string().contains("rahasia-smtp"));
        let tersimpan: Vec<u8> = sqlx::query_scalar("SELECT password FROM pengaturan_smtp")
            .fetch_one(&db)
            .await
            .unwrap();
        assert!(!String::from_utf8_lossy(&tersimpan).contains("rahasia-smtp"));
        let logs: String = sqlx::query_scalar(
            "SELECT string_agg(row_to_json(a)::text, '') FROM audit_log a WHERE aksi = 'smtp.ubah'",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert!(!logs.contains("rahasia-smtp"));
        // Aktif tanpa host/pengirim/URL publik ditolak.
        let (st, _, _) = kirim_ke(
            app.clone(),
            "PUT",
            "/api/v1/admin/smtp",
            json!({ "aktif": true, "host": "", "port": 587, "mode": "starttls", "username": "", "dari_email": "", "dari_nama": "X", "url_publik": "" }),
            Some(&admin),
        )
        .await;
        assert_eq!(st, 422);
        // Kata sandi dibiarkan bila tidak dikirim.
        let (st, _, _) = kirim_ke(
            app.clone(),
            "PUT",
            "/api/v1/admin/smtp",
            json!({ "aktif": true, "host": "127.0.0.1", "port": 2525, "mode": "none", "username": "", "dari_email": "noreply@x.id", "dari_nama": "UsahaKu", "url_publik": "https://app.x.id" }),
            Some(&admin),
        )
        .await;
        assert_eq!(st, 200);
        let (_, _, b) = kirim_ke(app, "GET", "/api/v1/admin/smtp", json!({}), Some(&admin)).await;
        assert_eq!(b["data"]["ada_kata_sandi"], true);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn atur_ulang_kata_sandi_lewat_email_sekali_pakai(db: PgPool) {
        let (app, admin, mut rx) = siapkan(&db).await;
        let lama = masuk(&db, "a@x.id").await;
        let (st, _, b) = kirim_ke(
            app.clone(),
            "POST",
            "/api/v1/admin/smtp/uji",
            json!({ "ke": "admin@x.id" }),
            Some(&admin),
        )
        .await;
        assert_eq!(
            (st, b["data"]["terkirim"].as_bool()),
            (StatusCode::OK, Some(true)),
            "{b}"
        );
        assert!(rx.recv().await.unwrap().contains("Email uji"));

        let lupa = |email: &'static str| {
            kirim_ke(
                app.clone(),
                "POST",
                "/api/v1/auth/lupa-sandi",
                json!({ "email": email }),
                None,
            )
        };
        let (st1, _, b1) = lupa("a@x.id").await;
        let (st2, _, b2) = lupa("tidak@ada.id").await;
        assert_eq!(
            (st1, &b1),
            (st2, &b2),
            "jawaban sama untuk akun ada dan tidak ada"
        );
        let token = token_dari(&rx.recv().await.unwrap());
        assert!(
            rx.try_recv().is_err(),
            "akun tak dikenal tidak dikirimi email"
        );
        let tersimpan: String = sqlx::query_scalar("SELECT token_hash FROM reset_sandi")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(tersimpan, sha256_hex(&token));

        let atur = |token: &str, sandi: &str| {
            kirim_ke(
                app.clone(),
                "POST",
                "/api/v1/auth/atur-ulang",
                json!({ "token": token, "kata_sandi_baru": sandi }),
                None,
            )
        };
        assert_eq!(atur(&token, "pendek").await.0, 422);
        assert_eq!(atur("salah", "sandi-baru-123").await.0, 422);
        assert_eq!(atur(&token, "sandi-baru-123").await.0, 200);
        assert_eq!(
            atur(&token, "sandi-lain-456").await.0,
            422,
            "token hanya sekali pakai"
        );
        let login = |sandi: &str| {
            kirim_ke(
                app.clone(),
                "POST",
                "/api/v1/auth/login",
                json!({ "email": "a@x.id", "kata_sandi": sandi }),
                None,
            )
        };
        assert_eq!(login("sandi-baru-123").await.0, 200);
        assert_eq!(login(SANDI).await.0, 401);
        assert_eq!(
            kirim_ke(
                app.clone(),
                "GET",
                "/api/v1/auth/saya",
                json!({}),
                Some(&lama)
            )
            .await
            .0,
            401,
            "sesi lama dicabut"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn token_kedaluwarsa_ditolak_dan_permintaan_dibatasi(db: PgPool) {
        let (app, _, mut rx) = siapkan(&db).await;
        let lupa = || {
            kirim_ke(
                app.clone(),
                "POST",
                "/api/v1/auth/lupa-sandi",
                json!({ "email": "a@x.id" }),
                None,
            )
        };
        assert_eq!(lupa().await.0, 200);
        let token = token_dari(&rx.recv().await.unwrap());
        sqlx::query("UPDATE reset_sandi SET berakhir = now() - interval '1 minute'")
            .execute(&db)
            .await
            .unwrap();
        let (st, _, _) = kirim_ke(
            app.clone(),
            "POST",
            "/api/v1/auth/atur-ulang",
            json!({ "token": token, "kata_sandi_baru": "sandi-baru-123" }),
            None,
        )
        .await;
        assert_eq!(st, 422);
        assert_eq!(lupa().await.0, 200);
        assert_eq!(lupa().await.0, 200);
        assert_eq!(
            lupa().await.0,
            429,
            "maksimal 3 permintaan per email per jam"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn smtp_nonaktif_tidak_mengirim_tapi_menjawab_sama(db: PgPool) {
        buat_user(&db, "a@x.id", "owner").await;
        let (st, _, b) = kirim_tes(
            &db,
            "POST",
            "/api/v1/auth/lupa-sandi",
            json!({ "email": "a@x.id" }),
            None,
        )
        .await;
        assert_eq!(
            (st, b["data"]["diproses"].as_bool()),
            (StatusCode::OK, Some(true))
        );
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM reset_sandi")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(n, 0);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn ringkasan_harian_dikirim_sekali_sehari_hanya_bila_ada_isi(db: PgPool) {
        let (app, admin, mut rx) = siapkan(&db).await;
        let mut s = AppState::baru(db.clone(), false);
        s.sinkron_key = Some(Arc::new(SinkronKey::parse(&"ab".repeat(32)).unwrap()));
        // Belum diaktifkan: tidak ada email.
        assert_eq!(crate::ringkasan::kirim_ringkasan(&s, 0).await.unwrap(), 0);
        let (st, _, _) = kirim_ke(
            app.clone(),
            "PUT",
            "/api/v1/admin/smtp",
            json!({ "aktif": true, "notifikasi": true, "host": "127.0.0.1", "port": sqlx::query_scalar::<_, i32>("SELECT port FROM pengaturan_smtp").fetch_one(&db).await.unwrap(),
                    "mode": "none", "username": "", "dari_email": "noreply@x.id", "dari_nama": "UsahaKu", "url_publik": "https://app.x.id" }),
            Some(&admin),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        // Pemilik punya barang menipis dan kantor yang lama tidak sinkron; superadmin ikut diberi tahu soal kantor itu.
        let pemilik: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE email = 'a@x.id'")
            .fetch_one(&db)
            .await
            .unwrap();
        let tenant = crate::tes_util::buat_tenant(&db, "Warung", pemilik).await;
        let kantor: Uuid = sqlx::query_scalar(
            "INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'Pusat') RETURNING id",
        )
        .bind(tenant)
        .fetch_one(&db)
        .await
        .unwrap();
        sqlx::query("INSERT INTO data_sinkron (kantor_id, tabel, row_id, updated_at, data) VALUES ($1, 'products', 'p1', now(), '{\"name\":\"Kopi\",\"min_stock\":5,\"stock\":2}')")
            .bind(kantor)
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO status_sinkron (kantor_id, terakhir_sinkron) VALUES ($1, now() - interval '3 days') ON CONFLICT (kantor_id) DO UPDATE SET terakhir_sinkron = EXCLUDED.terakhir_sinkron")
            .bind(kantor)
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(crate::ringkasan::kirim_ringkasan(&s, 0).await.unwrap(), 2);
        let surat = [rx.recv().await.unwrap(), rx.recv().await.unwrap()].join("\n");
        assert!(
            surat.contains("Kopi") && surat.contains("24 jam"),
            "{surat}"
        );
        assert_eq!(
            crate::ringkasan::kirim_ringkasan(&s, 0).await.unwrap(),
            0,
            "sekali per hari"
        );
        assert!(rx.try_recv().is_err());
        // Jam belum tiba: tidak mengirim.
        sqlx::query("DELETE FROM notifikasi_terkirim")
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(crate::ringkasan::kirim_ringkasan(&s, 25).await.unwrap(), 0);
    }
}
