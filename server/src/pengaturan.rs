//! Profil usaha dari tenant pemilik yang sedang masuk.
use axum::{
    extract::{rejection::JsonRejection, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    api::{ok, ApiError, DATA_TIDAK_VALID, PERMINTAAN_SALAH},
    audit::catat,
    batas::KlienIp,
    pengguna::Pengelola,
    AppState,
};

async fn profil(State(state): State<AppState>, owner: Pengelola) -> Result<Json<Value>, ApiError> {
    let profile: Value = sqlx::query_scalar(
        "SELECT json_build_object('nama', nama, 'email_kontak', email_kontak, 'telepon', telepon)
         FROM tenants WHERE id = $1",
    )
    .bind(owner.tenant_id)
    .fetch_one(&state.db)
    .await?;
    Ok(ok(profile))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    nama: String,
    email_kontak: Option<String>,
    telepon: Option<String>,
}

fn optional_text(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn valid_email(email: &str) -> bool {
    email.len() <= 254
        && !email
            .chars()
            .any(|char| char.is_whitespace() || char.is_control())
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty() && !domain.is_empty() && !domain.contains('@')
        })
}

fn valid_phone(phone: &str) -> bool {
    let digits = phone.bytes().filter(u8::is_ascii_digit).count();
    phone.len() <= 40
        && (5..=20).contains(&digits)
        && phone
            .trim_start_matches('+')
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b' ' | b'-' | b'(' | b')'))
}

async fn simpan(
    State(state): State<AppState>,
    owner: Pengelola,
    KlienIp(ip): KlienIp,
    body: Result<Json<Profile>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Json(profile) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let name = profile.nama.trim();
    let email = optional_text(profile.email_kontak);
    let phone = optional_text(profile.telepon);
    if !(1..=120).contains(&name.chars().count())
        || name.chars().any(char::is_control)
        || email.as_deref().is_some_and(|value| !valid_email(value))
        || phone.as_deref().is_some_and(|value| !valid_phone(value))
    {
        return Err(DATA_TIDAK_VALID);
    }

    let mut tx = owner.begin_change(&state.db).await?;
    let changed = sqlx::query(
        "UPDATE tenants SET nama = $2, email_kontak = $3, telepon = $4
         WHERE id = $1 AND (nama, email_kontak, telepon) IS DISTINCT FROM ($2, $3, $4)",
    )
    .bind(owner.tenant_id)
    .bind(name)
    .bind(&email)
    .bind(&phone)
    .execute(&mut *tx)
    .await?;
    if changed.rows_affected() != 0 {
        catat(
            &mut *tx,
            Some(owner.user_id),
            "tenant.profil_ubah",
            Some(owner.tenant_id.to_string()),
            json!({}),
            &ip,
        )
        .await?;
    }
    tx.commit().await?;
    Ok(ok(
        json!({ "nama": name, "email_kontak": email, "telepon": phone }),
    ))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/tenant/profil", get(profil).put(simpan))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tes_util::*;
    use axum::http::StatusCode;
    use sqlx::PgPool;

    #[sqlx::test(migrations = "../migrations")]
    async fn profil_terisolasi_dan_perubahan_dicatat(db: PgPool) {
        let owner = buat_user(&db, "pemilik@contoh.id", "owner").await;
        let other = buat_user(&db, "lain@contoh.id", "owner").await;
        buat_tenant(&db, "Usaha awal", owner).await;
        buat_tenant(&db, "Tenant lain", other).await;
        let cookie = masuk(&db, "pemilik@contoh.id").await;
        let other_cookie = masuk(&db, "lain@contoh.id").await;
        let path = "/api/v1/tenant/profil";
        let (status, _, body) =
            kirim_ke(app_tes(&db), "GET", path, Value::Null, Some(&cookie)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body["data"],
            json!({ "nama": "Usaha awal", "email_kontak": null, "telepon": null })
        );

        let profile = json!({ "nama": " Usaha Baru ", "email_kontak": " toko@contoh.id ", "telepon": "+62 812-3456" });
        for _ in 0..2 {
            let (status, _, body) =
                kirim_ke(app_tes(&db), "PUT", path, profile.clone(), Some(&cookie)).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["data"]["nama"], "Usaha Baru");
        }
        let (_, _, body) = kirim_ke(app_tes(&db), "GET", path, Value::Null, Some(&cookie)).await;
        assert_eq!(body["data"]["email_kontak"], "toko@contoh.id");
        let (_, _, body) =
            kirim_ke(app_tes(&db), "GET", path, Value::Null, Some(&other_cookie)).await;
        assert_eq!(body["data"]["nama"], "Tenant lain");

        let (status, _, _) = kirim_ke(
            app_tes(&db),
            "PUT",
            path,
            json!({"nama": " "}),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let (status, _, _) = kirim_ke(
            app_tes(&db),
            "PUT",
            path,
            json!({"nama": "Nama", "tenant_id": "asal"}),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, _, body) = kirim_ke(
            app_tes(&db),
            "PUT",
            path,
            json!({"nama": "Usaha Baru", "email_kontak": "", "telepon": null}),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body["data"]["email_kontak"].is_null());
        assert!(body["data"]["telepon"].is_null());
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE aksi = 'tenant.profil_ubah' AND detail = '{}'::jsonb")
            .fetch_one(&db).await.unwrap();
        assert_eq!(count, 2);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn hanya_pemilik_asli_boleh_mengelola_profil(db: PgPool) {
        let owner = buat_user(&db, "pemilik@contoh.id", "owner").await;
        let manager = buat_user(&db, "manajer@contoh.id", "manajer").await;
        let admin = buat_user(&db, "admin@contoh.id", "superadmin").await;
        let tenant = buat_tenant(&db, "Usaha awal", owner).await;
        sqlx::query("INSERT INTO tenant_anggota (user_id, tenant_id) VALUES ($1, $2)")
            .bind(manager)
            .bind(tenant)
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO sesi (id_hash, user_id, kedaluwarsa, impersonated_by) VALUES ($1, $2, now() + interval '1 hour', $3)")
            .bind(crate::auth::sha256_hex("imp")).bind(owner).bind(admin).execute(&db).await.unwrap();
        let manager_cookie = masuk(&db, "manajer@contoh.id").await;
        let admin_cookie = masuk(&db, "admin@contoh.id").await;
        for (cookie, expected) in [
            (Some(manager_cookie.as_str()), StatusCode::FORBIDDEN),
            (Some(admin_cookie.as_str()), StatusCode::FORBIDDEN),
            (Some("imp"), StatusCode::FORBIDDEN),
            (None, StatusCode::UNAUTHORIZED),
        ] {
            for method in ["GET", "PUT"] {
                let (status, _, _) = kirim_ke(
                    app_tes(&db),
                    method,
                    "/api/v1/tenant/profil",
                    json!({"nama": "Ubah"}),
                    cookie,
                )
                .await;
                assert_eq!(status, expected);
            }
        }
    }
}
