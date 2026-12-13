//! Dukungan akun tenant oleh superadmin. Kontrak: docs/api/admin.md.
use axum::{
    extract::{
        rejection::{JsonRejection, PathRejection},
        Path, State,
    },
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    admin::Superadmin,
    api::{ok, ApiError, DATA_TIDAK_VALID, GALAT_SERVER, PERMINTAAN_SALAH, TIDAK_DITEMUKAN},
    audit::catat,
    auth::hash_kata_sandi,
    batas::KlienIp,
    AppState,
};

async fn daftar(State(state): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let data: Value = sqlx::query_scalar(
        "SELECT COALESCE(json_agg(json_build_object('id', u.id, 'email', u.email, 'role', u.role,
                    'aktif', u.aktif, 'tenants', memberships.tenants) ORDER BY u.email), '[]'::json)
         FROM users u
         JOIN LATERAL (
             SELECT json_agg(json_build_object('id', t.id, 'nama', t.nama) ORDER BY t.nama, t.id) AS tenants
             FROM tenant_anggota a JOIN tenants t ON t.id = a.tenant_id WHERE a.user_id = u.id
         ) memberships ON memberships.tenants IS NOT NULL
         WHERE u.role IN ('owner', 'manajer')",
    )
    .fetch_one(&state.db)
    .await?;
    Ok(ok(data))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reset {
    kata_sandi: String,
}

async fn reset(
    State(state): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<Reset>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(id) = id.map_err(|_| TIDAK_DITEMUKAN)?;
    let Json(body) = body.map_err(|_| PERMINTAAN_SALAH)?;
    if !(8..=1024).contains(&body.kata_sandi.len()) {
        return Err(DATA_TIDAK_VALID);
    }
    let hash = tokio::task::spawn_blocking(move || hash_kata_sandi(&body.kata_sandi))
        .await
        .map_err(|_| GALAT_SERVER)?;
    let mut tx = state.db.begin().await?;
    let account = sqlx::query(
        "UPDATE users SET password_hash = $2 WHERE id = $1 AND role IN ('owner', 'manajer')
         AND EXISTS (SELECT 1 FROM tenant_anggota WHERE user_id = $1)",
    )
    .bind(id)
    .bind(hash)
    .execute(&mut *tx)
    .await?;
    if account.rows_affected() == 0 {
        return Err(TIDAK_DITEMUKAN);
    }
    let sessions = sqlx::query("DELETE FROM sesi WHERE user_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "pengguna.reset_admin",
        Some(id.to_string()),
        json!({ "sesi_dicabut": sessions.rows_affected() }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "id": id })))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/pengguna", get(daftar))
        .route("/admin/pengguna/{id}/reset-kata-sandi", post(reset))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tes_util::*;
    use axum::http::StatusCode;
    use sqlx::PgPool;

    #[sqlx::test(migrations = "../migrations")]
    async fn superadmin_melihat_pengguna_dan_reset_mencabut_sesi(db: PgPool) {
        let admin = buat_user(&db, "admin@contoh.id", "superadmin").await;
        let owner = buat_user(&db, "pemilik@contoh.id", "owner").await;
        let manager = buat_user(&db, "manajer@contoh.id", "manajer").await;
        let tenant = buat_tenant(&db, "Contoh", owner).await;
        sqlx::query("INSERT INTO tenant_anggota (user_id, tenant_id) VALUES ($1, $2)")
            .bind(manager)
            .bind(tenant)
            .execute(&db)
            .await
            .unwrap();
        let admin_cookie = masuk(&db, "admin@contoh.id").await;
        let owner_cookie = masuk(&db, "pemilik@contoh.id").await;
        let manager_cookie = masuk(&db, "manajer@contoh.id").await;
        sqlx::query("INSERT INTO sesi (id_hash, user_id, kedaluwarsa, impersonated_by) VALUES ($1, $2, now() + interval '1 hour', $3)")
            .bind(crate::auth::sha256_hex("imp")).bind(owner).bind(admin).execute(&db).await.unwrap();
        let list = "/api/v1/admin/pengguna";
        let reset = format!("{list}/{owner}/reset-kata-sandi");
        let reset_body = json!({"kata_sandi":"sementara-baru"});
        for (session, expected) in [
            (None, StatusCode::UNAUTHORIZED),
            (Some(owner_cookie.as_str()), StatusCode::FORBIDDEN),
            (Some(manager_cookie.as_str()), StatusCode::FORBIDDEN),
            (Some("imp"), StatusCode::FORBIDDEN),
        ] {
            assert_eq!(
                kirim_ke(app_tes(&db), "GET", list, Value::Null, session)
                    .await
                    .0,
                expected
            );
            assert_eq!(
                kirim_ke(app_tes(&db), "POST", &reset, reset_body.clone(), session)
                    .await
                    .0,
                expected
            );
        }

        let (status, _, body) =
            kirim_ke(app_tes(&db), "GET", list, Value::Null, Some(&admin_cookie)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"].as_array().unwrap().len(), 2);
        assert_eq!(body["data"][0]["role"], "manajer");
        assert_eq!(body["data"][0]["tenants"][0]["nama"], "Contoh");
        assert!(body["data"][0].get("password_hash").is_none());
        let (_, _, body) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/admin/tenant",
            Value::Null,
            Some(&admin_cookie),
        )
        .await;
        assert_eq!(body["data"][0]["pemilik"].as_array().unwrap().len(), 1);
        assert_eq!(body["data"][0]["pemilik"][0]["id"], owner.to_string());

        let admin_reset = format!("{list}/{admin}/reset-kata-sandi");
        assert_eq!(
            kirim_ke(
                app_tes(&db),
                "POST",
                &admin_reset,
                reset_body.clone(),
                Some(&admin_cookie)
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            kirim_ke(
                app_tes(&db),
                "POST",
                &reset,
                json!({"kata_sandi":"pendek"}),
                Some(&admin_cookie)
            )
            .await
            .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            kirim_ke(
                app_tes(&db),
                "POST",
                &reset,
                reset_body,
                Some(&admin_cookie)
            )
            .await
            .0,
            StatusCode::OK
        );
        for session in [&owner_cookie, "imp"] {
            assert_eq!(
                kirim_ke(
                    app_tes(&db),
                    "GET",
                    "/api/v1/auth/saya",
                    Value::Null,
                    Some(session)
                )
                .await
                .0,
                StatusCode::UNAUTHORIZED
            );
        }
        assert_eq!(
            kirim_ke(
                app_tes(&db),
                "POST",
                "/api/v1/auth/login",
                json!({"email":"pemilik@contoh.id","kata_sandi":"sementara-baru"}),
                None
            )
            .await
            .0,
            StatusCode::OK
        );
        let detail: Value =
            sqlx::query_scalar("SELECT detail FROM audit_log WHERE aksi = 'pengguna.reset_admin'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(detail, json!({"sesi_dicabut": 2}));
    }
}
