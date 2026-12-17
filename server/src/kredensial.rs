//! Kredensial sinkron laporan desktop.
use axum::{
    extract::rejection::JsonRejection,
    extract::{FromRequestParts, Path, State},
    http::{header, request::Parts, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    admin::Superadmin,
    api::{ok, ApiError, DATA_TIDAK_VALID, GALAT_SERVER, PERMINTAAN_SALAH, TIDAK_DITEMUKAN},
    audit::catat,
    auth::{sha256_hex, token_acak},
    batas::{KlienIp, JENDELA},
    AppState,
};

const NONCE_LEN: usize = 12;
const UNAVAILABLE: ApiError = ApiError::new(
    StatusCode::SERVICE_UNAVAILABLE,
    "SINKRON_BELUM_DIAKTIFKAN",
    "Sinkron laporan belum diaktifkan di server.",
);
const INVALID: ApiError = ApiError::new(
    StatusCode::UNAUTHORIZED,
    "TOKEN_TIDAK_VALID",
    "Kredensial sinkron tidak valid.",
);
const SUMBER_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "SUMBER_TIDAK_VALID",
    "Identitas sumber data tidak dikirim. Perbarui aplikasi UsahaKu.",
);
pub(crate) const KANTOR_NONAKTIF: ApiError = ApiError::new(
    StatusCode::FORBIDDEN,
    "KANTOR_NONAKTIF",
    "Kantor ini dinonaktifkan sehingga tidak menerima sinkron. Hubungi pengelola UsahaKu.",
);
const KANTOR_TERIKAT: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "KANTOR_SUDAH_TERIKAT",
    "Kantor ini sudah terhubung ke database lain. Minta Superadmin melepas ikatan lama.",
);
const RATE_LIMIT: ApiError = ApiError::new(
    StatusCode::TOO_MANY_REQUESTS,
    "TERLALU_BANYAK_PERMINTAAN",
    "Terlalu banyak permintaan. Coba lagi sebentar.",
);

/// Ubah 64 karakter heksadesimal menjadi 32 byte.
pub fn hex32(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0; 32];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(bytes)
}

pub struct SinkronKey(LessSafeKey);

impl SinkronKey {
    pub fn parse(hex: &str) -> Result<Self, &'static str> {
        const ERROR: &str = "KUNCI_ENKRIPSI_SINKRON harus berisi 64 karakter heksadesimal.";
        if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ERROR);
        }
        let mut bytes = [0; 32];
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|_| ERROR)?;
        }
        Ok(Self(LessSafeKey::new(
            UnboundKey::new(&AES_256_GCM, &bytes).map_err(|_| ERROR)?,
        )))
    }

    fn generate(&self, tenant: Uuid) -> Result<Vec<u8>, ApiError> {
        self.seal(tenant.as_bytes(), token_acak().into_bytes())
    }

    pub(crate) fn seal(&self, context: &[u8], mut encrypted: Vec<u8>) -> Result<Vec<u8>, ApiError> {
        let mut nonce = [0; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|_| GALAT_SERVER)?;
        self.0
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(context),
                &mut encrypted,
            )
            .map_err(|_| GALAT_SERVER)?;
        Ok([nonce.as_slice(), encrypted.as_slice()].concat())
    }

    fn open(&self, tenant: Uuid, value: &[u8]) -> Result<String, ApiError> {
        String::from_utf8(self.decrypt(tenant.as_bytes(), value)?).map_err(|_| GALAT_SERVER)
    }

    pub(crate) fn decrypt(&self, context: &[u8], value: &[u8]) -> Result<Vec<u8>, ApiError> {
        let (nonce, encrypted) = value.split_at_checked(NONCE_LEN).ok_or(GALAT_SERVER)?;
        let mut encrypted = encrypted.to_vec();
        let plain = self
            .0
            .open_in_place(
                Nonce::try_assume_unique_for_key(nonce).map_err(|_| GALAT_SERVER)?,
                Aad::from(context),
                &mut encrypted,
            )
            .map_err(|_| GALAT_SERVER)?;
        Ok(plain.to_vec())
    }
}

pub async fn ensure_secret(
    tx: &mut Transaction<'_, Postgres>,
    key: &SinkronKey,
    tenant: Uuid,
) -> Result<(), ApiError> {
    sqlx::query("UPDATE tenants SET secret_sinkron = $2 WHERE id = $1 AND secret_sinkron IS NULL")
        .bind(tenant)
        .bind(key.generate(tenant)?)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub async fn backfill(db: &PgPool, key: &SinkronKey) -> Result<(), ApiError> {
    let mut tx = db.begin().await?;
    let tenants: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM tenants WHERE secret_sinkron IS NULL ORDER BY id")
            .fetch_all(&mut *tx)
            .await?;
    for tenant in tenants {
        ensure_secret(&mut tx, key, tenant).await?;
    }
    tx.commit().await?;
    Ok(())
}

pub struct OfficeAccess {
    pub kantor_id: Uuid,
    identity: Value,
    /// Masa berlaku Personal Token yang dipakai (RFC 3339 UTC), `None` bila tanpa batas.
    pub token_berakhir: Option<String>,
}

impl FromRequestParts<AppState> for OfficeAccess {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let key = state.sinkron_key.as_deref().ok_or(UNAVAILABLE)?;
        let KlienIp(ip) = KlienIp::from_request_parts(parts, state).await.unwrap();
        if !state
            .laju
            .izinkan(&format!("sinkron-v2:{ip}"), 600, JENDELA)
        {
            return Err(RATE_LIMIT);
        }
        let credential = |name| parts.headers.get(name).and_then(|v| v.to_str().ok());
        let token = credential(header::AUTHORIZATION.as_str())
            .and_then(|h| h.strip_prefix("Bearer "))
            .filter(|s| s.len() == 64)
            .ok_or(INVALID)?;
        let secret = credential("x-secret-key")
            .filter(|s| s.len() == 64)
            .ok_or(INVALID)?;
        let (tenant, kantor_id, encrypted, identity, token_berakhir): (Uuid, Uuid, Vec<u8>, Value, Option<String>) = sqlx::query_as(
            "SELECT t.id, k.id, t.secret_sinkron, json_build_object(
                'tenant', json_build_object('id', t.id, 'nama', t.nama),
                'kantor', json_build_object('id', k.id, 'nama', k.nama, 'aktif', k.aktif)),
                to_char(p.berakhir AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
             FROM token_sinkron p JOIN kantor k ON k.id = p.kantor_id JOIN tenants t ON t.id = k.tenant_id
             WHERE p.hash = $1 AND p.dicabut_pada IS NULL AND (p.berakhir IS NULL OR p.berakhir > now()) AND t.aktif AND t.secret_sinkron IS NOT NULL",
        ).bind(sha256_hex(token)).fetch_optional(&state.db).await?.ok_or(INVALID)?;
        let source = credential("x-sumber-id")
            .filter(|s| (16..=128).contains(&s.len()) && s.is_ascii())
            .ok_or(SUMBER_TIDAK_VALID)?;
        let machine = credential("x-nama-mesin")
            .map(|m| {
                m.chars()
                    .filter(|c| !c.is_control())
                    .take(120)
                    .collect::<String>()
            })
            .filter(|m| !m.is_empty())
            .unwrap_or_else(|| "Tanpa nama".into());
        let expected = key.open(tenant, &encrypted)?;
        // Hash dengan panjang tetap agar perbandingan tidak membocorkan isi kunci.
        if !bool::from(subtle::ConstantTimeEq::ct_eq(
            sha256_hex(secret).as_bytes(),
            sha256_hex(&expected).as_bytes(),
        )) {
            return Err(INVALID);
        }
        // Sambungan pertama mengikat kantor; sumber lain ditolak sampai ikatan dilepas.
        let bound = sqlx::query(
            "INSERT INTO ikatan_sinkron (kantor_id, sumber_hash, mesin) VALUES ($1, $2, $3)
             ON CONFLICT (kantor_id) DO UPDATE SET terakhir_pada = now(), mesin = EXCLUDED.mesin
             WHERE ikatan_sinkron.sumber_hash = EXCLUDED.sumber_hash",
        )
        .bind(kantor_id)
        .bind(sha256_hex(source))
        .bind(machine)
        .execute(&state.db)
        .await?;
        if bound.rows_affected() == 0 {
            return Err(KANTOR_TERIKAT);
        }
        Ok(Self {
            kantor_id,
            identity,
            token_berakhir,
        })
    }
}

pub async fn connect(
    access: OfficeAccess,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    if body != json!({}) {
        return Err(DATA_TIDAK_VALID);
    }
    Ok(ok(access.identity))
}

async fn list(
    State(state): State<AppState>,
    _: Superadmin,
    Path(tenant): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    state.sinkron_key.as_ref().ok_or(UNAVAILABLE)?;
    let data: Option<Value> = sqlx::query_scalar(
        "SELECT json_build_object(
           'kantor', (SELECT COALESCE(json_agg(json_build_object('id', k.id, 'nama', k.nama, 'aktif', k.aktif,
                        'ikatan', (SELECT json_build_object('mesin', i.mesin, 'terhubung_pada', i.terhubung_pada,
                                   'terakhir_pada', i.terakhir_pada) FROM ikatan_sinkron i WHERE i.kantor_id = k.id))
                      ORDER BY k.nama, k.id), '[]'::json) FROM kantor k WHERE k.tenant_id = t.id),
           'token', (SELECT COALESCE(json_agg(json_build_object('id', p.id, 'nama', p.nama, 'kantor_id', k.id,
                     'kantor', k.nama, 'dibuat_pada', p.dibuat_pada, 'berakhir', p.berakhir) ORDER BY p.dibuat_pada DESC), '[]'::json)
                     FROM token_sinkron p JOIN kantor k ON p.kantor_id = k.id WHERE k.tenant_id = t.id AND p.dicabut_pada IS NULL))
         FROM tenants t WHERE t.id = $1",
    ).bind(tenant).fetch_optional(&state.db).await?;
    Ok(ok(data.ok_or(TIDAK_DITEMUKAN)?))
}

fn no_store(data: Value) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], ok(data)).into_response()
}

async fn reveal(
    State(state): State<AppState>,
    _: Superadmin,
    Path(tenant): Path<Uuid>,
) -> Result<Response, ApiError> {
    let key = state.sinkron_key.as_deref().ok_or(UNAVAILABLE)?;
    let encrypted: Vec<u8> = sqlx::query_scalar("SELECT secret_sinkron FROM tenants WHERE id = $1")
        .bind(tenant)
        .fetch_optional(&state.db)
        .await?
        .flatten()
        .ok_or(TIDAK_DITEMUKAN)?;
    Ok(no_store(
        json!({ "secret_key": key.open(tenant, &encrypted)? }),
    ))
}

async fn rotate(
    State(state): State<AppState>,
    admin: Superadmin,
    KlienIp(ip): KlienIp,
    Path(tenant): Path<Uuid>,
) -> Result<Response, ApiError> {
    let key = state.sinkron_key.as_deref().ok_or(UNAVAILABLE)?;
    let encrypted = key.generate(tenant)?;
    let mut tx = state.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE tenants SET secret_sinkron = $2 WHERE id = $1 RETURNING id",
    )
    .bind(tenant)
    .bind(&encrypted)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(admin.0.user_id),
        "sinkron.secret_ulang",
        Some(tenant.to_string()),
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(no_store(
        json!({ "secret_key": key.open(tenant, &encrypted)? }),
    ))
}

#[derive(Deserialize)]
struct NewToken {
    nama: String,
    kantor_id: Uuid,
    /// Masa berlaku dalam hari (1–3650); bawaan 365.
    berlaku_hari: Option<i32>,
}

fn name(value: &str) -> Result<&str, ApiError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 120 || value.chars().any(char::is_control) {
        return Err(DATA_TIDAK_VALID);
    }
    Ok(value)
}

async fn issue(
    State(state): State<AppState>,
    admin: Superadmin,
    KlienIp(ip): KlienIp,
    Path(tenant): Path<Uuid>,
    Json(input): Json<NewToken>,
) -> Result<Response, ApiError> {
    state.sinkron_key.as_ref().ok_or(UNAVAILABLE)?;
    let days = input.berlaku_hari.unwrap_or(365);
    if !(1..=3650).contains(&days) {
        return Err(DATA_TIDAK_VALID);
    }
    let mut tx = state.db.begin().await?;
    let token = token_acak();
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO token_sinkron (kantor_id, nama, hash, berakhir)
         SELECT k.id, $3, $4, now() + make_interval(days => $5) FROM kantor k JOIN tenants t ON t.id = k.tenant_id
         WHERE k.id = $1 AND k.tenant_id = $2 AND t.aktif RETURNING id",
    )
    .bind(input.kantor_id)
    .bind(tenant)
    .bind(name(&input.nama)?)
    .bind(sha256_hex(&token))
    .bind(days)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(admin.0.user_id),
        "sinkron.token_buat",
        Some(id.to_string()),
        json!({"tenant_id": tenant, "kantor_id": input.kantor_id}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    let mut response = no_store(json!({ "id": id, "personal_token": token }));
    *response.status_mut() = StatusCode::CREATED;
    Ok(response)
}

async fn revoke(
    State(state): State<AppState>,
    admin: Superadmin,
    KlienIp(ip): KlienIp,
    Path((tenant, id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>, ApiError> {
    let mut tx = state.db.begin().await?;
    let office: Uuid = sqlx::query_scalar(
        "UPDATE token_sinkron p SET dicabut_pada = now() FROM kantor k
         WHERE p.id = $1 AND k.id = p.kantor_id AND k.tenant_id = $2 AND p.dicabut_pada IS NULL RETURNING k.id",
    ).bind(id).bind(tenant).fetch_optional(&mut *tx).await?.ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(admin.0.user_id),
        "sinkron.token_cabut",
        Some(id.to_string()),
        json!({"tenant_id": tenant, "kantor_id": office}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "dicabut": true })))
}

#[derive(Deserialize)]
struct SetAktif {
    aktif: bool,
}

async fn set_aktif(
    State(state): State<AppState>,
    admin: Superadmin,
    KlienIp(ip): KlienIp,
    Path((tenant, office)): Path<(Uuid, Uuid)>,
    body: Result<Json<SetAktif>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let mut tx = state.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE kantor SET aktif = $3 WHERE id = $1 AND tenant_id = $2 RETURNING id",
    )
    .bind(office)
    .bind(tenant)
    .bind(b.aktif)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(admin.0.user_id),
        if b.aktif {
            "sinkron.kantor_aktif"
        } else {
            "sinkron.kantor_nonaktif"
        },
        Some(office.to_string()),
        json!({"tenant_id": tenant}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "aktif": b.aktif })))
}

async fn release(
    State(state): State<AppState>,
    admin: Superadmin,
    KlienIp(ip): KlienIp,
    Path((tenant, office)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>, ApiError> {
    let mut tx = state.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "DELETE FROM ikatan_sinkron i USING kantor k
         WHERE i.kantor_id = $1 AND k.id = i.kantor_id AND k.tenant_id = $2 RETURNING i.kantor_id",
    )
    .bind(office)
    .bind(tenant)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(admin.0.user_id),
        "sinkron.ikatan_lepas",
        Some(office.to_string()),
        json!({"tenant_id": tenant}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "dilepas": true })))
}

#[derive(Deserialize)]
struct NewOffice {
    nama: String,
}

async fn create_office(
    State(state): State<AppState>,
    admin: Superadmin,
    KlienIp(ip): KlienIp,
    Path(tenant): Path<Uuid>,
    Json(input): Json<NewOffice>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    state.sinkron_key.as_ref().ok_or(UNAVAILABLE)?;
    let name = name(&input.nama)?;
    let mut tx = state.db.begin().await?;
    crate::paket::pastikan_slot_kantor(&mut tx, tenant).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO kantor (tenant_id, nama) SELECT id, $2 FROM tenants WHERE id = $1 AND aktif RETURNING id",
    )
    .bind(tenant)
    .bind(name)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(admin.0.user_id),
        "sinkron.kantor_buat",
        Some(id.to_string()),
        json!({"tenant_id": tenant}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, ok(json!({ "id": id, "nama": name }))))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/tenant/{tenant}/sinkron", get(list))
        .route(
            "/admin/tenant/{tenant}/sinkron/secret-key",
            get(reveal).post(rotate),
        )
        .route("/admin/tenant/{tenant}/sinkron/kantor", post(create_office))
        .route(
            "/admin/tenant/{tenant}/sinkron/kantor/{kantor}",
            axum::routing::put(set_aktif),
        )
        .route(
            "/admin/tenant/{tenant}/sinkron/kantor/{kantor}/ikatan",
            delete(release),
        )
        .route("/admin/tenant/{tenant}/sinkron/token", post(issue))
        .route("/admin/tenant/{tenant}/sinkron/token/{id}", delete(revoke))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tes_util::{buat_tenant, buat_user, kirim_ke, kirim_mentah, masuk};

    async fn api(
        app: &Router,
        method: &str,
        path: &str,
        token: &str,
        secret: &str,
        body: Value,
    ) -> (StatusCode, Value) {
        let headers = vec![
            ("authorization".into(), format!("Bearer {token}")),
            ("x-secret-key".into(), secret.into()),
            ("x-skema-versi".into(), "42".into()),
            ("x-sumber-id".into(), "sumber-satu-0123456789".into()),
        ];
        let (status, _, body) = kirim_mentah(
            app.clone(),
            method,
            &format!("/api/v2/sinkron/{path}"),
            body.to_string().into_bytes(),
            headers,
        )
        .await;
        (status, body)
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn sinkron_tanpa_serial_terisolasi_dan_dapat_dicabut(db: PgPool) {
        let mut state = AppState::baru(db.clone(), false);
        let key = SinkronKey::parse(&"ab".repeat(32)).unwrap();
        let alpha_user = buat_user(&db, "alpha@contoh.id", "owner").await;
        let beta_user = buat_user(&db, "beta@contoh.id", "owner").await;
        let alpha = buat_tenant(&db, "Usaha A", alpha_user).await;
        let beta = buat_tenant(&db, "Usaha B", beta_user).await;
        backfill(&db, &key).await.unwrap();
        let encrypted: Vec<u8> =
            sqlx::query_scalar("SELECT secret_sinkron FROM tenants WHERE id = $1")
                .bind(alpha)
                .fetch_one(&db)
                .await
                .unwrap();
        let secret = key.open(alpha, &encrypted).unwrap();
        assert!(key.open(beta, &encrypted).is_err());
        backfill(&db, &key).await.unwrap();
        state.sinkron_key = Some(std::sync::Arc::new(key));
        let app = crate::app(state, "/tidak-ada");
        buat_user(&db, "admin@contoh.id", "superadmin").await;
        let admin = masuk(&db, "admin@contoh.id").await;
        let owner = masuk(&db, "alpha@contoh.id").await;
        let base_a = format!("/api/v1/admin/tenant/{alpha}/sinkron");
        let base_b = format!("/api/v1/admin/tenant/{beta}/sinkron");
        let call = |method: &'static str, path: String, body: Value, cookie: Option<String>| {
            let app = app.clone();
            async move { kirim_ke(app, method, &path, body, cookie.as_deref()).await }
        };
        let get_secret = |base: &str, cookie: Option<&str>| {
            call(
                "GET",
                format!("{base}/secret-key"),
                json!({}),
                cookie.map(String::from),
            )
        };
        let (status, headers, body) = get_secret(&base_a, Some(&admin)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
        assert_eq!(body["data"]["secret_key"], secret);
        let (_, _, body) = get_secret(&base_b, Some(&admin)).await;
        let beta_key = body["data"]["secret_key"].as_str().unwrap().to_owned();
        let beta_key = beta_key.as_str();
        assert_ne!(secret, beta_key);
        assert_eq!(get_secret(&base_a, None).await.0, StatusCode::UNAUTHORIZED);
        // Pemilik tenant sendiri tidak boleh mengelola kredensial.
        assert_eq!(
            get_secret(&base_a, Some(&owner)).await.0,
            StatusCode::FORBIDDEN
        );

        let post_office = |office| {
            call(
                "POST",
                format!("{base_a}/kantor"),
                json!({"nama": office}),
                Some(admin.clone()),
            )
        };
        let (status, _, first) = post_office("Cabang 1").await;
        assert_eq!(status, StatusCode::CREATED, "{first}");
        let (_, _, second) = post_office("Cabang 2").await;
        let first = &first["data"]["id"];
        let second = &second["data"]["id"];
        let issue = |office: &Value, base: &str| {
            call(
                "POST",
                format!("{base}/token"),
                json!({"nama": "Perangkat kasir", "kantor_id": office}),
                Some(admin.clone()),
            )
        };
        let (status, headers, first_token) = issue(first, &base_a).await;
        assert_eq!(status, StatusCode::CREATED, "{first_token}");
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
        let (_, _, second_token) = issue(second, &base_a).await;
        let tok1 = first_token["data"]["personal_token"].as_str().unwrap();
        let tok2 = second_token["data"]["personal_token"].as_str().unwrap();
        assert_eq!(issue(first, &base_b).await.0, StatusCode::NOT_FOUND);
        let stored: String =
            sqlx::query_scalar("SELECT hash FROM token_sinkron WHERE kantor_id = $1::text::uuid")
                .bind(first.as_str().unwrap())
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(stored, sha256_hex(tok1));
        let (status, body) = api(&app, "POST", "hubungkan", tok1, &secret, json!({})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(&body["data"]["kantor"]["id"], first);
        assert_eq!(
            api(&app, "POST", "hubungkan", tok1, beta_key, json!({}))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let mut batch = json!({
            "batch_id": "tes-v2", "tabel": "products",
            "baris": [{"id": "p123", "updated_at": "2026-12-13T08:30:00Z", "dihapus": false, "data": {"name": "Beras"}}]
        });
        let (status, body) = api(&app, "POST", "push", tok1, &secret, batch.clone()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["diterima"], 1);
        let (_, body) = api(&app, "POST", "push", tok1, &secret, batch.clone()).await;
        assert_eq!(body["data"]["dilewati"], 1);
        let riwayat: Vec<(i32, i32)> =
            sqlx::query_as("SELECT diterima, dilewati FROM riwayat_sinkron ORDER BY id")
                .fetch_all(&db)
                .await
                .unwrap();
        assert_eq!(riwayat, [(1, 0), (0, 1)]);
        batch["tabel"] = json!("shared_settings");
        batch["baris"][0]["id"] = json!("license_serial");
        assert_eq!(
            api(&app, "POST", "push", tok1, &secret, batch).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let (_, body) = api(&app, "GET", "status", tok1, &secret, json!({})).await;
        assert_eq!(body["data"]["tabel"]["products"], 1);
        let (status, body) = api(&app, "GET", "status", tok2, &secret, json!({})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["tabel"], json!({}));

        let id = first_token["data"]["id"].as_str().unwrap();
        let revoke = |base: &str| {
            call(
                "DELETE",
                format!("{base}/token/{id}"),
                json!({}),
                Some(admin.clone()),
            )
        };
        assert_eq!(revoke(&base_b).await.0, StatusCode::NOT_FOUND);
        assert_eq!(revoke(&base_a).await.0, StatusCode::OK);
        assert_eq!(
            api(&app, "GET", "status", tok1, &secret, json!({})).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            api(&app, "GET", "status", tok2, &secret, json!({})).await.0,
            StatusCode::OK
        );
        sqlx::query("UPDATE tenants SET aktif = false WHERE id = $1")
            .bind(alpha)
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(
            api(&app, "GET", "status", tok2, &secret, json!({})).await.0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kantor_hanya_menerima_satu_sumber_sampai_dilepas(db: PgPool) {
        let mut state = AppState::baru(db.clone(), false);
        let key = SinkronKey::parse(&"ab".repeat(32)).unwrap();
        let owner = buat_user(&db, "alpha@contoh.id", "owner").await;
        let tenant = buat_tenant(&db, "Usaha A", owner).await;
        backfill(&db, &key).await.unwrap();
        state.sinkron_key = Some(std::sync::Arc::new(key));
        let app = crate::app(state, "/tidak-ada");
        buat_user(&db, "admin@contoh.id", "superadmin").await;
        let admin = masuk(&db, "admin@contoh.id").await;
        let base = format!("/api/v1/admin/tenant/{tenant}/sinkron");
        let call = |method: &'static str, path: String, body: Value| {
            let (app, admin) = (app.clone(), admin.clone());
            async move { kirim_ke(app, method, &path, body, Some(&admin)).await }
        };
        let (_, _, body) = call("GET", format!("{base}/secret-key"), json!({})).await;
        let secret = body["data"]["secret_key"].as_str().unwrap().to_owned();
        let (status, _, body) = call("POST", format!("{base}/secret-key"), json!({})).await;
        assert_eq!(status, StatusCode::OK);
        assert_ne!(body["data"]["secret_key"], secret.as_str());
        let secret = body["data"]["secret_key"].as_str().unwrap().to_owned();
        let (_, _, office) = call("POST", format!("{base}/kantor"), json!({"nama": "Pusat"})).await;
        let office = office["data"]["id"].as_str().unwrap().to_owned();
        let (_, _, token) = call(
            "POST",
            format!("{base}/token"),
            json!({"nama": "A", "kantor_id": office}),
        )
        .await;
        let token = token["data"]["personal_token"].as_str().unwrap().to_owned();
        let from = |source: &str| {
            let headers = vec![
                ("authorization".into(), format!("Bearer {token}")),
                ("x-secret-key".into(), secret.clone()),
                ("x-sumber-id".into(), source.to_owned()),
                ("x-nama-mesin".into(), "Kasir depan".into()),
            ];
            kirim_mentah(
                app.clone(),
                "GET",
                "/api/v2/sinkron/status",
                Vec::new(),
                headers,
            )
        };
        let (status, _, body) = from("database-satu-0123456789").await;
        assert_eq!(status, StatusCode::OK);
        // Masa berlaku token (bawaan 365 hari) ikut dikirim agar desktop bisa memperingatkan lebih awal.
        let berakhir: String = sqlx::query_scalar("SELECT to_char(berakhir AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') FROM token_sinkron")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(body["data"]["token_berakhir"], berakhir.as_str());
        assert_eq!(from("database-satu-0123456789").await.0, StatusCode::OK);
        // Database lain (termasuk salinan di mesin berbeda) ditolak walau kredensial benar.
        let (status, _, body) = from("database-dua-0123456789").await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"]["kode"], "KANTOR_SUDAH_TERIKAT");
        assert_eq!(from("pendek").await.0, StatusCode::UNPROCESSABLE_ENTITY);
        let (_, _, data) = call("GET", base.clone(), json!({})).await;
        assert_eq!(data["data"]["kantor"][0]["ikatan"]["mesin"], "Kasir depan");
        let release = format!("{base}/kantor/{office}/ikatan");
        assert_eq!(
            call("DELETE", release.clone(), json!({})).await.0,
            StatusCode::OK
        );
        assert_eq!(
            call("DELETE", release, json!({})).await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(from("database-dua-0123456789").await.0, StatusCode::OK);
        assert_eq!(
            from("database-satu-0123456789").await.0,
            StatusCode::CONFLICT
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn nama_kantor_unik_dan_kantor_nonaktif_tidak_menerima_sinkron(db: PgPool) {
        let mut state = AppState::baru(db.clone(), false);
        let key = SinkronKey::parse(&"cd".repeat(32)).unwrap();
        let owner = buat_user(&db, "alpha@contoh.id", "owner").await;
        let tenant = buat_tenant(&db, "Usaha A", owner).await;
        let lain = buat_tenant(&db, "Usaha B", owner).await;
        backfill(&db, &key).await.unwrap();
        state.sinkron_key = Some(std::sync::Arc::new(key));
        let app = crate::app(state, "/tidak-ada");
        buat_user(&db, "admin@contoh.id", "superadmin").await;
        let admin = masuk(&db, "admin@contoh.id").await;
        let base = format!("/api/v1/admin/tenant/{tenant}/sinkron");
        let call = |method: &'static str, path: String, body: Value| {
            let (app, admin) = (app.clone(), admin.clone());
            async move { kirim_ke(app, method, &path, body, Some(&admin)).await }
        };
        let (st, _, office) =
            call("POST", format!("{base}/kantor"), json!({"nama": "Pusat"})).await;
        assert_eq!(st, StatusCode::CREATED);
        let (st, _, body) = call(
            "POST",
            format!("{base}/kantor"),
            json!({"nama": "  pusat "}),
        )
        .await;
        assert_eq!(
            (st, body["error"]["kode"].as_str()),
            (StatusCode::CONFLICT, Some("NAMA_KANTOR_SUDAH_ADA"))
        );
        let (st, _, _) = call(
            "POST",
            format!("/api/v1/admin/tenant/{lain}/sinkron/kantor"),
            json!({"nama": "Pusat"}),
        )
        .await;
        assert_eq!(
            st,
            StatusCode::CREATED,
            "tenant lain boleh memakai nama yang sama"
        );

        let office = office["data"]["id"].as_str().unwrap().to_owned();
        let (_, _, secret) = call("GET", format!("{base}/secret-key"), json!({})).await;
        let secret = secret["data"]["secret_key"].as_str().unwrap().to_owned();
        let (_, _, token) = call(
            "POST",
            format!("{base}/token"),
            json!({"nama": "A", "kantor_id": office}),
        )
        .await;
        let token = token["data"]["personal_token"].as_str().unwrap().to_owned();
        let status = || {
            let headers = vec![
                ("authorization".into(), format!("Bearer {token}")),
                ("x-secret-key".into(), secret.clone()),
                ("x-sumber-id".into(), "database-satu-0123456789".into()),
            ];
            kirim_mentah(
                app.clone(),
                "GET",
                "/api/v2/sinkron/status",
                Vec::new(),
                headers,
            )
        };
        assert_eq!(status().await.0, StatusCode::OK);
        let url = format!("{base}/kantor/{office}");
        assert_eq!(
            call("PUT", url.clone(), json!({"aktif": false})).await.0,
            StatusCode::OK
        );
        // Kantor nonaktif tetap bisa "ping" (hubungkan/status) untuk mengetahui statusnya, tetapi push ditolak.
        let headers = || {
            vec![
                ("authorization".into(), format!("Bearer {token}")),
                ("x-secret-key".into(), secret.clone()),
                ("x-sumber-id".into(), "database-satu-0123456789".into()),
            ]
        };
        assert_eq!(status().await.0, StatusCode::OK);
        let (st, _, ping) = kirim_mentah(
            app.clone(),
            "POST",
            "/api/v2/sinkron/hubungkan",
            b"{}".to_vec(),
            headers(),
        )
        .await;
        assert_eq!(
            (st, ping["data"]["kantor"]["aktif"].as_bool()),
            (StatusCode::OK, Some(false))
        );
        let (st, _, body) = kirim_mentah(
            app.clone(),
            "POST",
            "/api/v2/sinkron/push",
            b"{}".to_vec(),
            headers(),
        )
        .await;
        assert_eq!(
            (st, body["error"]["kode"].as_str()),
            (StatusCode::FORBIDDEN, Some("KANTOR_NONAKTIF"))
        );
        let (_, _, daftar) = call("GET", base.clone(), json!({})).await;
        assert_eq!(daftar["data"]["kantor"][0]["aktif"], false);
        assert_eq!(
            call("PUT", url.clone(), json!({"aktif": true})).await.0,
            StatusCode::OK
        );
        assert_eq!(status().await.0, StatusCode::OK);
        assert_eq!(
            call(
                "PUT",
                format!("{base}/kantor/{}", Uuid::nil()),
                json!({"aktif": false})
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn token_punya_batas_kedaluwarsa(db: PgPool) {
        let mut state = AppState::baru(db.clone(), false);
        let key = SinkronKey::parse(&"ef".repeat(32)).unwrap();
        let owner = buat_user(&db, "alpha@contoh.id", "owner").await;
        let tenant = buat_tenant(&db, "Usaha A", owner).await;
        backfill(&db, &key).await.unwrap();
        state.sinkron_key = Some(std::sync::Arc::new(key));
        let app = crate::app(state, "/tidak-ada");
        buat_user(&db, "admin@contoh.id", "superadmin").await;
        let admin = masuk(&db, "admin@contoh.id").await;
        let base = format!("/api/v1/admin/tenant/{tenant}/sinkron");
        let call = |method: &'static str, path: String, body: Value| {
            let (app, admin) = (app.clone(), admin.clone());
            async move { kirim_ke(app, method, &path, body, Some(&admin)).await }
        };
        let (_, _, body) = call("GET", format!("{base}/secret-key"), json!({})).await;
        let secret = body["data"]["secret_key"].as_str().unwrap().to_owned();
        let (_, _, office) = call("POST", format!("{base}/kantor"), json!({"nama": "Pusat"})).await;
        let office = office["data"]["id"].as_str().unwrap().to_owned();
        for days in [0, 3651] {
            let (status, _, _) = call(
                "POST",
                format!("{base}/token"),
                json!({"nama": "X", "kantor_id": office, "berlaku_hari": days}),
            )
            .await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{days}");
        }
        let (status, _, token) = call(
            "POST",
            format!("{base}/token"),
            json!({"nama": "A", "kantor_id": office, "berlaku_hari": 30}),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let token = token["data"]["personal_token"].as_str().unwrap().to_owned();
        let (_, _, data) = call("GET", base.clone(), json!({})).await;
        assert!(data["data"]["token"][0]["berakhir"].is_string());
        assert_eq!(
            api(&app, "GET", "status", &token, &secret, json!({}))
                .await
                .0,
            StatusCode::OK
        );
        sqlx::query("UPDATE token_sinkron SET berakhir = now() - interval '1 minute'")
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(
            api(&app, "GET", "status", &token, &secret, json!({}))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn tenant_baru_mendapat_secret_saat_dibuat(db: PgPool) {
        let mut state = AppState::baru(db.clone(), false);
        let key = std::sync::Arc::new(SinkronKey::parse(&"cd".repeat(32)).unwrap());
        state.sinkron_key = Some(key.clone());
        let app = crate::app(state, "/tidak-ada");
        buat_user(&db, "admin@contoh.id", "superadmin").await;
        let cookie = masuk(&db, "admin@contoh.id").await;
        let (status, _, body) = kirim_ke(
            app, "POST", "/api/v1/admin/tenant",
            json!({"nama": "Usaha baru", "email": "baru@contoh.id", "kata_sandi": "rahasia-panjang-2"}), Some(&cookie),
        ).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let id = Uuid::parse_str(body["data"]["tenant"]["id"].as_str().unwrap()).unwrap();
        let encrypted: Vec<u8> =
            sqlx::query_scalar("SELECT secret_sinkron FROM tenants WHERE id = $1")
                .bind(id)
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(key.open(id, &encrypted).unwrap().len(), 64);
    }
}
