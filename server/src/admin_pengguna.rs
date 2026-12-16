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
                    'aktif', u.aktif, 'dua_langkah', u.totp_aktif, 'tenants', COALESCE(memberships.tenants, '[]'::json)) ORDER BY u.email), '[]'::json)
         FROM users u
         JOIN LATERAL (
             SELECT json_agg(json_build_object('id', t.id, 'nama', t.nama) ORDER BY t.nama, t.id) AS tenants
             FROM tenant_anggota a JOIN tenants t ON t.id = a.tenant_id WHERE a.user_id = u.id
         ) memberships ON true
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetAktif {
    aktif: bool,
}

/// Aktifkan atau nonaktifkan akun pemilik/manajer (termasuk yang tenantnya sudah dihapus). Menonaktifkan mencabut
/// semua sesinya. Akun superadmin tidak bisa diubah dari sini, supaya tidak ada yang mengunci dirinya sendiri.
async fn set_aktif(
    State(state): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<SetAktif>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(id) = id.map_err(|_| TIDAK_DITEMUKAN)?;
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let mut tx = state.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE users SET aktif = $2 WHERE id = $1 AND role IN ('owner', 'manajer') RETURNING id",
    )
    .bind(id)
    .bind(b.aktif)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TIDAK_DITEMUKAN)?;
    let sesi = if b.aktif {
        0
    } else {
        sqlx::query("DELETE FROM sesi WHERE user_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?
            .rows_affected()
    };
    catat(
        &mut *tx,
        Some(admin.user_id),
        if b.aktif {
            "pengguna.aktif"
        } else {
            "pengguna.nonaktif"
        },
        Some(id.to_string()),
        json!({ "sesi_dicabut": sesi }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "aktif": b.aktif })))
}

/// Mematikan 2FA pemilik/manajer yang kehilangan aplikasi autentikatornya (superadmin: lewat CLI `reset-2fa`).
async fn reset_dua_langkah(
    State(state): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(id) = id.map_err(|_| TIDAK_DITEMUKAN)?;
    let mut tx = state.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE users SET totp_aktif = false, totp_rahasia = NULL, totp_langkah = 0, kode_cadangan = '{}'
         WHERE id = $1 AND role IN ('owner', 'manajer') RETURNING id",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "pengguna.2fa_reset",
        Some(id.to_string()),
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "dua_langkah": false })))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/pengguna", get(daftar))
        .route("/admin/pengguna/{id}/reset-kata-sandi", post(reset))
        .route("/admin/pengguna/{id}/aktif", axum::routing::put(set_aktif))
        .route(
            "/admin/pengguna/{id}/2fa",
            axum::routing::delete(reset_dua_langkah),
        )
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

    #[sqlx::test(migrations = "../migrations")]
    async fn superadmin_menonaktifkan_dan_mengaktifkan_akun_tanpa_tenant(db: PgPool) {
        use crate::tes_util::{buat_user, kirim_ke, masuk};
        let admin_id = buat_user(&db, "admin@x.id", "superadmin").await;
        let admin = masuk(&db, "admin@x.id").await;
        let pemilik = buat_user(&db, "p@x.id", "owner").await; // tanpa tenant: tetap tampil di daftar
        let token = masuk(&db, "p@x.id").await;
        let url = format!("/api/v1/admin/pengguna/{pemilik}/aktif");
        let (_, _, daftar) = kirim_ke(
            crate::tes_util::app_tes(&db),
            "GET",
            "/api/v1/admin/pengguna",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(daftar["data"][0]["email"], "p@x.id");
        assert_eq!(daftar["data"][0]["tenants"], json!([]));
        let (st, _, _) = kirim_ke(
            crate::tes_util::app_tes(&db),
            "PUT",
            &url,
            json!({ "aktif": false }),
            Some(&admin),
        )
        .await;
        assert_eq!(st, 200);
        // Sesi dicabut dan tidak bisa masuk lagi.
        assert_eq!(
            kirim_ke(
                crate::tes_util::app_tes(&db),
                "GET",
                "/api/v1/auth/saya",
                json!({}),
                Some(&token)
            )
            .await
            .0,
            401
        );
        let login = || {
            kirim_ke(
                crate::tes_util::app_tes(&db),
                "POST",
                "/api/v1/auth/login",
                json!({ "email": "p@x.id", "kata_sandi": crate::tes_util::SANDI }),
                None,
            )
        };
        assert_eq!(login().await.0, 401);
        assert_eq!(
            kirim_ke(
                crate::tes_util::app_tes(&db),
                "PUT",
                &url,
                json!({ "aktif": true }),
                Some(&admin)
            )
            .await
            .0,
            200
        );
        assert_eq!(login().await.0, 200);
        // Superadmin tidak bisa diubah dari sini; pemilik biasa tidak boleh; ID asing 404.
        let url_admin = format!("/api/v1/admin/pengguna/{admin_id}/aktif");
        assert_eq!(
            kirim_ke(
                crate::tes_util::app_tes(&db),
                "PUT",
                &url_admin,
                json!({ "aktif": false }),
                Some(&admin)
            )
            .await
            .0,
            404
        );
        let owner = masuk(&db, "p@x.id").await;
        assert_eq!(
            kirim_ke(
                crate::tes_util::app_tes(&db),
                "PUT",
                &url,
                json!({ "aktif": false }),
                Some(&owner)
            )
            .await
            .0,
            403
        );
        assert_eq!(
            kirim_ke(
                crate::tes_util::app_tes(&db),
                "PUT",
                &format!("/api/v1/admin/pengguna/{}/aktif", uuid::Uuid::nil()),
                json!({ "aktif": false }),
                Some(&admin)
            )
            .await
            .0,
            404
        );
        let log: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM audit_log WHERE aksi IN ('pengguna.aktif', 'pengguna.nonaktif')",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!(log, 2);
    }
}
