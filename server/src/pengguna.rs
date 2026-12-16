//! Kelola pengguna tenant (P23): hanya pemilik asli. Kontrak: docs/api/pengguna.md.
use axum::{
    extract::{
        rejection::{JsonRejection, PathRejection},
        FromRequestParts, Path, State,
    },
    http::{request::Parts, StatusCode},
    routing::{get, patch},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    api::{
        ok, ApiError, DATA_TIDAK_VALID, DILARANG, GALAT_SERVER, PERMINTAAN_SALAH, TIDAK_DITEMUKAN,
    },
    audit::catat,
    auth::{hash_kata_sandi, Sesi},
    batas::KlienIp,
    AppState,
};

const EMAIL_SUDAH_ADA: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "EMAIL_SUDAH_ADA",
    "Email sudah dipakai akun lain.",
);
const UBAH_DIRI: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "TIDAK_BISA_UBAH_DIRI",
    "Anda tidak bisa mengubah peran, status, atau kata sandi akun sendiri di sini.",
);

const PERAN: [&str; 2] = ["owner", "manajer"];

/// Pemilik tenant yang login sendiri. Sesi impersonate (superadmin "Lihat sebagai") ditolak: hanya baca laporan.
pub(crate) struct Pengelola {
    pub(crate) user_id: Uuid,
    pub(crate) tenant_id: Uuid,
    session_hash: String,
}

impl FromRequestParts<AppState> for Pengelola {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let sesi = Sesi::from_request_parts(parts, state).await?;
        if sesi.role != "owner" || sesi.impersonated_by.is_some() {
            return Err(DILARANG);
        }
        // Akun yang memegang beberapa usaha memilih usahanya lewat `?usaha=<id>`; tanpa itu dipakai usaha pertama.
        // Usaha di luar keanggotaan akun ditolak (tidak pernah jatuh ke usaha lain).
        let pilihan = parts.uri.query().and_then(|q| {
            q.split('&')
                .find_map(|kv| kv.strip_prefix("usaha="))
                .map(|v| v.parse::<Uuid>())
        });
        let pilihan = match pilihan {
            Some(Ok(id)) => Some(id),
            Some(Err(_)) => return Err(DILARANG),
            None => None,
        };
        let tenant_id: Option<Uuid> = sqlx::query_scalar(
            "SELECT a.tenant_id FROM tenant_anggota a JOIN tenants t ON t.id = a.tenant_id
             WHERE a.user_id = $1 AND t.aktif AND ($2::uuid IS NULL OR a.tenant_id = $2) ORDER BY a.tenant_id LIMIT 1",
        )
        .bind(sesi.user_id)
        .bind(pilihan)
        .fetch_optional(&state.db)
        .await?;
        Ok(Self {
            user_id: sesi.user_id,
            tenant_id: tenant_id.ok_or(DILARANG)?,
            session_hash: sesi.id_hash,
        })
    }
}

impl Pengelola {
    pub(crate) async fn begin_change(
        &self,
        db: &sqlx::PgPool,
    ) -> Result<sqlx::Transaction<'static, sqlx::Postgres>, ApiError> {
        let mut tx = db.begin().await?;
        // Serialisasi perubahan dalam tenant agar dua pemilik tidak dapat saling menonaktifkan.
        sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM tenants WHERE id = $1 AND aktif FOR NO KEY UPDATE",
        )
        .bind(self.tenant_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(DILARANG)?;
        let allowed: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM sesi s JOIN users u ON u.id = s.user_id
             JOIN tenant_anggota a ON a.user_id = u.id
             WHERE s.id_hash = $1 AND s.kedaluwarsa > now() AND s.impersonated_by IS NULL
             AND u.id = $2 AND u.aktif AND u.role = 'owner' AND a.tenant_id = $3)",
        )
        .bind(&self.session_hash)
        .bind(self.user_id)
        .bind(self.tenant_id)
        .fetch_one(&mut *tx)
        .await?;
        if !allowed {
            return Err(DILARANG);
        }
        Ok(tx)
    }
}

async fn daftar(State(s): State<AppState>, p: Pengelola) -> Result<Json<Value>, ApiError> {
    let data = sqlx::query_scalar::<_, Value>(
        r#"SELECT COALESCE(json_agg(json_build_object('id', u.id, 'email', u.email, 'role', u.role, 'aktif', u.aktif,
                  'dibuat_pada', to_char(u.dibuat_pada AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')) ORDER BY u.role, u.email), '[]'::json)
           FROM users u JOIN tenant_anggota a ON a.user_id = u.id WHERE a.tenant_id = $1"#,
    )
    .bind(p.tenant_id)
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

#[derive(Deserialize)]
struct Baru {
    email: String,
    kata_sandi: String,
    role: String,
}

fn sandi_valid(k: &str) -> bool {
    (8..=1024).contains(&k.len())
}

async fn hash(k: String) -> Result<String, ApiError> {
    tokio::task::spawn_blocking(move || hash_kata_sandi(&k))
        .await
        .map_err(|_| GALAT_SERVER)
}

async fn buat(
    State(s): State<AppState>,
    p: Pengelola,
    KlienIp(ip): KlienIp,
    body: Result<Json<Baru>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let email = b.email.trim().to_lowercase();
    if !email.contains('@')
        || email.len() > 254
        || !sandi_valid(&b.kata_sandi)
        || !PERAN.contains(&b.role.as_str())
    {
        return Err(DATA_TIDAK_VALID);
    }
    let hash = hash(b.kata_sandi).await?;
    let mut tx = p.begin_change(&s.db).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO users (email, password_hash, role) VALUES ($1, $2, $3) ON CONFLICT (email) DO NOTHING RETURNING id",
    )
    .bind(&email)
    .bind(hash)
    .bind(&b.role)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(EMAIL_SUDAH_ADA)?;
    sqlx::query("INSERT INTO tenant_anggota (user_id, tenant_id) VALUES ($1, $2)")
        .bind(id)
        .bind(p.tenant_id)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(p.user_id),
        "pengguna.buat",
        Some(id.to_string()),
        json!({ "email": email, "role": b.role }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        ok(json!({ "id": id, "email": email, "role": b.role, "aktif": true })),
    ))
}

#[derive(Deserialize)]
struct Ubah {
    role: Option<String>,
    aktif: Option<bool>,
    kata_sandi: Option<String>,
}

async fn ubah(
    State(s): State<AppState>,
    p: Pengelola,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<Ubah>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(id) = id.map_err(|_| TIDAK_DITEMUKAN)?;
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    if b.role.is_none() && b.aktif.is_none() && b.kata_sandi.is_none() {
        return Err(DATA_TIDAK_VALID);
    }
    if b.role.as_deref().is_some_and(|r| !PERAN.contains(&r))
        || b.kata_sandi.as_deref().is_some_and(|k| !sandi_valid(k))
    {
        return Err(DATA_TIDAK_VALID);
    }
    // Tanpa mengubah diri sendiri, pemilik pelaku selalu tersisa: tenant tidak bisa kehilangan pemilik terakhirnya.
    if id == p.user_id {
        return Err(UBAH_DIRI);
    }
    let hash = match b.kata_sandi.clone() {
        Some(k) => Some(hash(k).await?),
        None => None,
    };
    let mut tx = p.begin_change(&s.db).await?;
    let diubah = sqlx::query(
        "UPDATE users u SET role = COALESCE($3, u.role), aktif = COALESCE($4, u.aktif), password_hash = COALESCE($5, u.password_hash)
         FROM tenant_anggota a WHERE u.id = $1 AND a.user_id = u.id AND a.tenant_id = $2
         AND u.role IN ('owner', 'manajer')
         AND NOT EXISTS (SELECT 1 FROM tenant_anggota other WHERE other.user_id = u.id AND other.tenant_id <> $2)",
    )
    .bind(id)
    .bind(p.tenant_id)
    .bind(&b.role)
    .bind(b.aktif)
    .bind(hash)
    .execute(&mut *tx)
    .await?;
    if diubah.rows_affected() == 0 {
        return Err(TIDAK_DITEMUKAN);
    }
    // Peran, status, atau kata sandi berubah → sesi lama tidak boleh tetap berlaku.
    sqlx::query("DELETE FROM sesi WHERE user_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(p.user_id),
        "pengguna.ubah",
        Some(id.to_string()),
        json!({ "role": b.role, "aktif": b.aktif, "kata_sandi_direset": b.kata_sandi.is_some() }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "id": id })))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/pengguna", get(daftar).post(buat))
        .route("/pengguna/{id}", patch(ubah))
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

    async fn panggil(
        db: &PgPool,
        m: &str,
        p: &str,
        b: Value,
        c: Option<&str>,
    ) -> (StatusCode, Value) {
        let (s, _, b) = kirim_ke(app_tes(db), m, p, b, c).await;
        (s, b)
    }

    /// Tenant dengan satu pemilik; kembalikan (cookie pemilik, id pemilik, id tenant).
    async fn tenant(db: &PgPool, email: &str) -> (String, Uuid, Uuid) {
        let u = buat_user(db, email, "owner").await;
        let t = buat_tenant(db, &format!("Usaha {email}"), u).await;
        (masuk(db, email).await, u, t)
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn pemilik_kelola_manajer(db: PgPool) {
        let (o, _, _) = tenant(&db, "o@x.id").await;
        let (st, b) = panggil(
            &db,
            "POST",
            "/api/v1/pengguna",
            json!({ "email": " Mgr@X.id ", "kata_sandi": "sementara-1", "role": "manajer" }),
            Some(&o),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "{b}");
        let mid = b["data"]["id"].as_str().unwrap().to_string();
        // email kembar dan peran di luar daftar ditolak
        let (st, _) = panggil(
            &db,
            "POST",
            "/api/v1/pengguna",
            json!({ "email": "mgr@x.id", "kata_sandi": "sementara-1", "role": "manajer" }),
            Some(&o),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT);
        let (st, _) = panggil(
            &db,
            "POST",
            "/api/v1/pengguna",
            json!({ "email": "s@x.id", "kata_sandi": "sementara-1", "role": "superadmin" }),
            Some(&o),
        )
        .await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
        let (_, b) = panggil(&db, "GET", "/api/v1/pengguna", json!(null), Some(&o)).await;
        assert_eq!(b["data"].as_array().unwrap().len(), 2);

        // Manajer bisa masuk dan membaca laporan tenantnya, tetapi tidak mengelola pengguna.
        let (st, h, _) = kirim_ke(
            app_tes(&db),
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "mgr@x.id", "kata_sandi": "sementara-1" }),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let m = h[axum::http::header::SET_COOKIE]
            .to_str()
            .unwrap()
            .strip_prefix("sesi=")
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();
        assert_eq!(
            panggil(&db, "GET", "/api/v1/kantor", json!(null), Some(&m))
                .await
                .0,
            StatusCode::OK
        );
        for (metode, path) in [
            ("GET", "/api/v1/pengguna".to_string()),
            ("POST", "/api/v1/pengguna".into()),
            ("PATCH", format!("/api/v1/pengguna/{mid}")),
        ] {
            assert_eq!(
                panggil(&db, metode, &path, json!({ "aktif": false }), Some(&m))
                    .await
                    .0,
                StatusCode::FORBIDDEN,
                "manajer {metode}"
            );
        }

        // Nonaktifkan: sesi manajer langsung mati dan login ditolak.
        let (st, _) = panggil(
            &db,
            "PATCH",
            &format!("/api/v1/pengguna/{mid}"),
            json!({ "aktif": false }),
            Some(&o),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            panggil(&db, "GET", "/api/v1/kantor", json!(null), Some(&m))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let (st, _, _) = kirim_ke(
            app_tes(&db),
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "mgr@x.id", "kata_sandi": "sementara-1" }),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);

        // Aktifkan lagi + reset kata sandi: kata sandi baru berlaku.
        panggil(
            &db,
            "PATCH",
            &format!("/api/v1/pengguna/{mid}"),
            json!({ "aktif": true, "kata_sandi": "baru-12345" }),
            Some(&o),
        )
        .await;
        let (st, _, _) = kirim_ke(
            app_tes(&db),
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "mgr@x.id", "kata_sandi": "baru-12345" }),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM audit_log WHERE aksi IN ('pengguna.buat','pengguna.ubah')",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!(n, 3);
        // Detail audit tidak memuat kata sandi.
        let detail: String =
            sqlx::query_scalar("SELECT string_agg(detail::text, ' ') FROM audit_log")
                .fetch_one(&db)
                .await
                .unwrap();
        assert!(!detail.contains("baru-12345") && !detail.contains("sementara-1"));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn dua_pemilik_tidak_bisa_saling_menonaktifkan(db: PgPool) {
        let (first, first_id, tenant_id) = tenant(&db, "first@x.id").await;
        let second_id = buat_user(&db, "second@x.id", "owner").await;
        sqlx::query("INSERT INTO tenant_anggota (user_id, tenant_id) VALUES ($1, $2)")
            .bind(second_id)
            .bind(tenant_id)
            .execute(&db)
            .await
            .unwrap();
        let second = masuk(&db, "second@x.id").await;
        let first_path = format!("/api/v1/pengguna/{first_id}");
        let second_path = format!("/api/v1/pengguna/{second_id}");
        let (a, b) = tokio::join!(
            panggil(
                &db,
                "PATCH",
                &second_path,
                json!({"aktif": false}),
                Some(&first)
            ),
            panggil(
                &db,
                "PATCH",
                &first_path,
                json!({"aktif": false}),
                Some(&second)
            ),
        );
        assert_ne!(a.0 == StatusCode::OK, b.0 == StatusCode::OK);
        let remaining: i64 =
            sqlx::query_scalar("SELECT count(*) FROM users WHERE aktif AND role = 'owner'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(remaining, 1);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn pemilik_banyak_usaha_memilih_usaha_dan_tidak_bisa_keluar_keanggotaan(db: PgPool) {
        let (a, a_id, tenant_a) = tenant(&db, "a@x.id").await;
        let (_, _, tenant_b) = tenant(&db, "b@x.id").await;
        let (_, _, tenant_c) = tenant(&db, "c@x.id").await;
        sqlx::query("INSERT INTO tenant_anggota (user_id, tenant_id) VALUES ($1, $2)")
            .bind(a_id)
            .bind(tenant_b)
            .execute(&db)
            .await
            .unwrap();
        let daftar = |q: String| {
            let (db, a) = (db.clone(), a.clone());
            async move {
                panggil(
                    &db,
                    "GET",
                    &format!("/api/v1/pengguna{q}"),
                    json!(null),
                    Some(&a),
                )
                .await
            }
        };
        let emails = |b: &Value| -> Vec<String> {
            b["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x["email"].as_str().unwrap().to_string())
                .collect()
        };
        // Tanpa pilihan: usaha pertama (urut id). Dengan pilihan: usaha itu.
        let pertama = tenant_a.min(tenant_b);
        let (_, b0) = daftar(String::new()).await;
        let (_, ba) = daftar(format!("?usaha={tenant_a}")).await;
        let (_, bb) = daftar(format!("?usaha={tenant_b}")).await;
        assert_eq!(
            emails(&b0),
            emails(&if pertama == tenant_a {
                ba.clone()
            } else {
                bb.clone()
            })
        );
        assert_eq!(emails(&ba), ["a@x.id"]);
        let mut email_b = emails(&bb);
        email_b.sort();
        assert_eq!(email_b, ["a@x.id", "b@x.id"]);
        // Usaha yang bukan keanggotaan akun, atau nilai tak valid, ditolak (tidak jatuh ke usaha lain).
        assert_eq!(
            daftar(format!("?usaha={tenant_c}")).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            daftar("?usaha=bukan-uuid".into()).await.0,
            StatusCode::FORBIDDEN
        );
        // Menambah pengguna masuk ke usaha yang dipilih saja.
        let (st, _) = panggil(
            &db,
            "POST",
            &format!("/api/v1/pengguna?usaha={tenant_b}"),
            json!({ "email": "baru@x.id", "kata_sandi": "sementara-1", "role": "manajer" }),
            Some(&a),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
        let di: Vec<Uuid> = sqlx::query_scalar("SELECT a.tenant_id FROM tenant_anggota a JOIN users u ON u.id = a.user_id WHERE u.email = 'baru@x.id'").fetch_all(&db).await.unwrap();
        assert_eq!(di, vec![tenant_b]);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn batas_keamanan(db: PgPool) {
        let (a, a_id, _) = tenant(&db, "a@x.id").await;
        let (_, b_id, _) = tenant(&db, "b@x.id").await;
        // tenant A tidak bisa mengubah pengguna tenant B, dan tidak bisa mengubah diri sendiri
        let (st, _) = panggil(
            &db,
            "PATCH",
            &format!("/api/v1/pengguna/{b_id}"),
            json!({ "aktif": false }),
            Some(&a),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let aktif_b: bool = sqlx::query_scalar("SELECT aktif FROM users WHERE id = $1")
            .bind(b_id)
            .fetch_one(&db)
            .await
            .unwrap();
        assert!(aktif_b);
        let (st, body) = panggil(
            &db,
            "PATCH",
            &format!("/api/v1/pengguna/{a_id}"),
            json!({ "role": "manajer" }),
            Some(&a),
        )
        .await;
        assert_eq!(
            (st, body["error"]["kode"].as_str()),
            (StatusCode::CONFLICT, Some("TIDAK_BISA_UBAH_DIRI"))
        );
        // daftar hanya memuat tenant sendiri; kosong/tak valid ditolak; tanpa sesi 401
        let (_, body) = panggil(&db, "GET", "/api/v1/pengguna", json!(null), Some(&a)).await;
        assert_eq!(body["data"].as_array().unwrap().len(), 1);
        let someone = buat_user(&db, "m@x.id", "manajer").await;
        sqlx::query("INSERT INTO tenant_anggota (user_id, tenant_id) SELECT $1, tenant_id FROM tenant_anggota WHERE user_id = $2").bind(someone).bind(a_id).execute(&db).await.unwrap();
        assert_eq!(
            panggil(
                &db,
                "PATCH",
                &format!("/api/v1/pengguna/{someone}"),
                json!({}),
                Some(&a)
            )
            .await
            .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            panggil(
                &db,
                "PATCH",
                &format!("/api/v1/pengguna/{someone}"),
                json!({ "role": "superadmin" }),
                Some(&a)
            )
            .await
            .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            panggil(&db, "GET", "/api/v1/pengguna", json!(null), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        // sesi impersonate (superadmin melihat sebagai pemilik) tidak boleh mengelola pengguna
        let admin = buat_user(&db, "admin@x.id", "superadmin").await;
        sqlx::query("INSERT INTO sesi (id_hash, user_id, kedaluwarsa, impersonated_by) VALUES ($1, $2, now() + interval '1 hour', $3)")
            .bind(crate::auth::sha256_hex("imp")).bind(a_id).bind(admin).execute(&db).await.unwrap();
        assert_eq!(
            panggil(&db, "GET", "/api/v1/pengguna", json!(null), Some("imp"))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
    }
}
