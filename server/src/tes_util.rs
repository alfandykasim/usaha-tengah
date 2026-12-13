//! Pembantu tes: kirim permintaan ke router tanpa jaringan dan buat data awal.
use axum::{
    body::Body,
    http::{header, HeaderMap, Request, StatusCode},
    Router,
};
use http_body_util::BodyExt;
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use crate::{auth::hash_kata_sandi, AppState};

pub const SANDI: &str = "rahasia-panjang-1";

pub async fn buat_user(db: &PgPool, email: &str, role: &str) -> Uuid {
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

pub async fn buat_tenant(db: &PgPool, nama: &str, pemilik: Uuid) -> Uuid {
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
    id
}

pub async fn kirim(
    db: &PgPool,
    metode: &str,
    path: &str,
    body: serde_json::Value,
    cookie: Option<&str>,
) -> (StatusCode, HeaderMap, serde_json::Value) {
    let app = crate::app(AppState::baru(db.clone(), false), "/tidak-ada");
    kirim_ke(app, metode, path, body, cookie).await
}

pub async fn kirim_ke(
    app: Router,
    metode: &str,
    path: &str,
    body: serde_json::Value,
    cookie: Option<&str>,
) -> (StatusCode, HeaderMap, serde_json::Value) {
    let header = cookie.map(|c| ("cookie", format!("sesi={c}")));
    kirim_header(app, metode, path, body, header).await
}

/// Permintaan dengan satu header tambahan (cookie sesi atau `Authorization: Bearer`).
pub async fn kirim_header(
    app: Router,
    metode: &str,
    path: &str,
    body: serde_json::Value,
    header: Option<(&str, String)>,
) -> (StatusCode, HeaderMap, serde_json::Value) {
    let headers = header
        .into_iter()
        .map(|(n, v)| (n.to_string(), v))
        .collect();
    kirim_mentah(app, metode, path, body.to_string().into_bytes(), headers).await
}

/// Inti semua pembantu kirim: badan mentah (mis. gzip) dan header bebas.
pub async fn kirim_mentah(
    app: Router,
    metode: &str,
    path: &str,
    body: Vec<u8>,
    headers: Vec<(String, String)>,
) -> (StatusCode, HeaderMap, serde_json::Value) {
    let mut req = Request::builder()
        .method(metode)
        .uri(path)
        .header("content-type", "application/json");
    for (nama, nilai) in headers {
        req = req.header(nama, nilai);
    }
    let res = app
        .oneshot(req.body(Body::from(body)).unwrap())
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

pub async fn masuk(db: &PgPool, email: &str) -> String {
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

/// Kunci penerbit serial untuk tes; server tes memeriksa dengan pasangan publiknya.
pub const KUNCI_RAHASIA: [u8; 32] = [7; 32];

pub fn app_tes(db: &PgPool) -> Router {
    let mut state = AppState::baru(db.clone(), false);
    state.kunci_serial = ed25519_dalek::SigningKey::from_bytes(&KUNCI_RAHASIA)
        .verifying_key()
        .to_bytes();
    crate::app(state, "/tidak-ada")
}
