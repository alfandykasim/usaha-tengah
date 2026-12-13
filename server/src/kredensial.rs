//! Kredensial sinkron laporan desktop.
use axum::{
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
    api::{ok, ApiError, DATA_TIDAK_VALID, GALAT_SERVER, TIDAK_DITEMUKAN},
    audit::catat,
    auth::{sha256_hex, token_acak},
    batas::{KlienIp, JENDELA},
    pengguna::Pengelola,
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
const RATE_LIMIT: ApiError = ApiError::new(
    StatusCode::TOO_MANY_REQUESTS,
    "TERLALU_BANYAK_PERMINTAAN",
    "Terlalu banyak permintaan. Coba lagi sebentar.",
);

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
        let mut nonce = [0; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|_| GALAT_SERVER)?;
        let mut encrypted = token_acak().into_bytes();
        self.0
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(tenant.as_bytes()),
                &mut encrypted,
            )
            .map_err(|_| GALAT_SERVER)?;
        Ok([nonce.as_slice(), encrypted.as_slice()].concat())
    }

    fn open(&self, tenant: Uuid, value: &[u8]) -> Result<String, ApiError> {
        let (nonce, encrypted) = value.split_at_checked(NONCE_LEN).ok_or(GALAT_SERVER)?;
        let mut encrypted = encrypted.to_vec();
        let plain = self
            .0
            .open_in_place(
                Nonce::try_assume_unique_for_key(nonce).map_err(|_| GALAT_SERVER)?,
                Aad::from(tenant.as_bytes()),
                &mut encrypted,
            )
            .map_err(|_| GALAT_SERVER)?;
        String::from_utf8(plain.to_vec()).map_err(|_| GALAT_SERVER)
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
        let (tenant, kantor_id, encrypted, identity): (Uuid, Uuid, Vec<u8>, Value) = sqlx::query_as(
            "SELECT t.id, k.id, t.secret_sinkron, json_build_object(
                'tenant', json_build_object('id', t.id, 'nama', t.nama),
                'kantor', json_build_object('id', k.id, 'nama', k.nama))
             FROM token_sinkron p JOIN kantor k ON k.id = p.kantor_id JOIN tenants t ON t.id = k.tenant_id
             WHERE p.hash = $1 AND p.dicabut_pada IS NULL AND t.aktif AND t.secret_sinkron IS NOT NULL",
        ).bind(sha256_hex(token)).fetch_optional(&state.db).await?.ok_or(INVALID)?;
        let expected = key.open(tenant, &encrypted)?;
        // Hash dengan panjang tetap agar perbandingan tidak membocorkan isi kunci.
        if !bool::from(subtle::ConstantTimeEq::ct_eq(
            sha256_hex(secret).as_bytes(),
            sha256_hex(&expected).as_bytes(),
        )) {
            return Err(INVALID);
        }
        Ok(Self {
            kantor_id,
            identity,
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

async fn list(State(state): State<AppState>, owner: Pengelola) -> Result<Json<Value>, ApiError> {
    state.sinkron_key.as_ref().ok_or(UNAVAILABLE)?;
    let data: Value = sqlx::query_scalar(
        "SELECT json_build_object(
           'kantor', (SELECT COALESCE(json_agg(json_build_object('id', id, 'nama', nama) ORDER BY nama, id), '[]'::json)
                      FROM kantor WHERE tenant_id = $1),
           'token', (SELECT COALESCE(json_agg(json_build_object('id', p.id, 'nama', p.nama, 'kantor_id', k.id,
                     'kantor', k.nama, 'dibuat_pada', p.dibuat_pada) ORDER BY p.dibuat_pada DESC), '[]'::json)
                     FROM token_sinkron p JOIN kantor k ON p.kantor_id = k.id WHERE k.tenant_id = $1 AND p.dicabut_pada IS NULL))",
    ).bind(owner.tenant_id).fetch_one(&state.db).await?;
    Ok(ok(data))
}

fn no_store(data: Value) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], ok(data)).into_response()
}

async fn reveal(State(state): State<AppState>, owner: Pengelola) -> Result<Response, ApiError> {
    let key = state.sinkron_key.as_deref().ok_or(UNAVAILABLE)?;
    let mut tx = owner.begin_change(&state.db).await?;
    let tenant = owner.tenant_id;
    let encrypted: Vec<u8> = sqlx::query_scalar("SELECT secret_sinkron FROM tenants WHERE id = $1")
        .bind(tenant)
        .fetch_one(&mut *tx)
        .await?;
    let secret = key.open(tenant, &encrypted)?;
    tx.commit().await?;
    Ok(no_store(json!({ "secret_key": secret })))
}

#[derive(Deserialize)]
struct NewToken {
    nama: String,
    kantor_id: Uuid,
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
    owner: Pengelola,
    KlienIp(ip): KlienIp,
    Json(input): Json<NewToken>,
) -> Result<Response, ApiError> {
    state.sinkron_key.as_ref().ok_or(UNAVAILABLE)?;
    let mut tx = owner.begin_change(&state.db).await?;
    let token = token_acak();
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO token_sinkron (kantor_id, nama, hash)
         SELECT id, $3, $4 FROM kantor WHERE id = $1 AND tenant_id = $2 RETURNING id",
    )
    .bind(input.kantor_id)
    .bind(owner.tenant_id)
    .bind(name(&input.nama)?)
    .bind(sha256_hex(&token))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(owner.user_id),
        "sinkron.token_buat",
        Some(id.to_string()),
        json!({"kantor_id": input.kantor_id}),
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
    owner: Pengelola,
    KlienIp(ip): KlienIp,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let mut tx = owner.begin_change(&state.db).await?;
    let office: Uuid = sqlx::query_scalar(
        "UPDATE token_sinkron p SET dicabut_pada = now() FROM kantor k
         WHERE p.id = $1 AND k.id = p.kantor_id AND k.tenant_id = $2 AND p.dicabut_pada IS NULL RETURNING k.id",
    ).bind(id).bind(owner.tenant_id).fetch_optional(&mut *tx).await?.ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(owner.user_id),
        "sinkron.token_cabut",
        Some(id.to_string()),
        json!({"kantor_id": office}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "dicabut": true })))
}

#[derive(Deserialize)]
struct NewOffice {
    nama: String,
}

async fn create_office(
    State(state): State<AppState>,
    owner: Pengelola,
    KlienIp(ip): KlienIp,
    Json(input): Json<NewOffice>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    state.sinkron_key.as_ref().ok_or(UNAVAILABLE)?;
    let name = name(&input.nama)?;
    let mut tx = owner.begin_change(&state.db).await?;
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO kantor (tenant_id, nama) VALUES ($1, $2) RETURNING id")
            .bind(owner.tenant_id)
            .bind(name)
            .fetch_one(&mut *tx)
            .await?;
    catat(
        &mut *tx,
        Some(owner.user_id),
        "sinkron.kantor_buat",
        Some(id.to_string()),
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, ok(json!({ "id": id, "nama": name }))))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/tenant/sinkron", get(list))
        .route("/tenant/sinkron/secret-key", get(reveal))
        .route("/tenant/sinkron/kantor", post(create_office))
        .route("/tenant/sinkron/token", post(issue))
        .route("/tenant/sinkron/token/{id}", delete(revoke))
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
        let ca = masuk(&db, "alpha@contoh.id").await;
        let cb = masuk(&db, "beta@contoh.id").await;
        let base = "/api/v1/tenant/sinkron";
        let get_secret = |cookie| {
            kirim_ke(
                app.clone(),
                "GET",
                "/api/v1/tenant/sinkron/secret-key",
                json!({}),
                cookie,
            )
        };
        let (status, headers, body) = get_secret(Some(&ca)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
        assert_eq!(body["data"]["secret_key"], secret);
        let (_, _, body) = get_secret(Some(&cb)).await;
        let beta_key = body["data"]["secret_key"].as_str().unwrap();
        assert_ne!(secret, beta_key);
        assert_eq!(get_secret(None).await.0, StatusCode::UNAUTHORIZED);

        let post_office = |office| {
            kirim_ke(
                app.clone(),
                "POST",
                "/api/v1/tenant/sinkron/kantor",
                json!({"nama": office}),
                Some(&ca),
            )
        };
        let (status, _, first) = post_office("Cabang 1").await;
        assert_eq!(status, StatusCode::CREATED, "{first}");
        let (_, _, second) = post_office("Cabang 2").await;
        let first = &first["data"]["id"];
        let second = &second["data"]["id"];
        let issue = |office: &Value, cookie: &str| {
            let body = json!({"nama": "Perangkat kasir", "kantor_id": office});
            let app = app.clone();
            let cookie = cookie.to_owned();
            async move {
                kirim_ke(
                    app,
                    "POST",
                    "/api/v1/tenant/sinkron/token",
                    body,
                    Some(&cookie),
                )
                .await
            }
        };
        let (status, headers, first_token) = issue(first, &ca).await;
        assert_eq!(status, StatusCode::CREATED, "{first_token}");
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
        let (_, _, second_token) = issue(second, &ca).await;
        let tok1 = first_token["data"]["personal_token"].as_str().unwrap();
        let tok2 = second_token["data"]["personal_token"].as_str().unwrap();
        assert_eq!(issue(first, &cb).await.0, StatusCode::NOT_FOUND);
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

        let path = format!(
            "{base}/token/{}",
            first_token["data"]["id"].as_str().unwrap()
        );
        assert_eq!(
            kirim_ke(app.clone(), "DELETE", &path, json!({}), Some(&cb))
                .await
                .0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            kirim_ke(app.clone(), "DELETE", &path, json!({}), Some(&ca))
                .await
                .0,
            StatusCode::OK
        );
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
