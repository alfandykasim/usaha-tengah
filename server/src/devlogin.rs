//! Login dev tanpa kata sandi (P20), seperti aplikasi Layanan. Kontrak: docs/api/auth.md.
//! Aktif hanya bila DEV_LOGIN=1 dan PUBLIC_URL bukan https; hanya akun seed `*@contoh.id`.
use axum::{
    extract::{rejection::JsonRejection, State},
    http::header,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    api::{ok, ApiError, PERMINTAAN_SALAH, TIDAK_DITEMUKAN},
    audit::catat,
    auth::{profil, set_cookie, simpan_sesi, Sesi, MASA_SESI_DETIK},
    batas::KlienIp,
    AppState,
};

const AKUN_SEED: &str = "%@contoh.id";

/// Satu-satunya tempat keputusan aktif/tidak: flag harus "1" dan server tidak melayani https.
pub fn aktif(flag: Option<&str>, https: bool) -> bool {
    flag == Some("1") && !https
}

async fn akun(State(s): State<AppState>) -> Result<Json<Value>, ApiError> {
    if !s.dev_login {
        return Err(TIDAK_DITEMUKAN);
    }
    let data = sqlx::query_scalar::<_, Value>(
        "SELECT COALESCE(json_agg(json_build_object('email', email, 'role', role) ORDER BY role DESC, email), '[]'::json)
         FROM users WHERE email LIKE $1 AND aktif",
    )
    .bind(AKUN_SEED)
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

#[derive(Deserialize)]
struct Masuk {
    email: String,
}

async fn masuk(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    body: Result<Json<Masuk>, JsonRejection>,
) -> Result<Response, ApiError> {
    if !s.dev_login {
        return Err(TIDAK_DITEMUKAN);
    }
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let email = b.email.trim().to_lowercase();
    // Akun asli tidak pernah bisa dimasuki lewat jalur ini, apa pun isi emailnya.
    let user: Option<(Uuid, String)> =
        sqlx::query_as("SELECT id, role FROM users WHERE email = $1 AND email LIKE $2 AND aktif")
            .bind(&email)
            .bind(AKUN_SEED)
            .fetch_optional(&s.db)
            .await?;
    let (user_id, role) = user.ok_or(TIDAK_DITEMUKAN)?;
    let token = simpan_sesi(&s.db, user_id, None, MASA_SESI_DETIK).await?;
    catat(&s.db, Some(user_id), "login.dev", None, json!({}), &ip).await?;
    let sesi = Sesi {
        id_hash: String::new(),
        user_id,
        email,
        role,
        impersonated_by: None,
    };
    let cookie = set_cookie(&token, MASA_SESI_DETIK, s.secure);
    Ok(([(header::SET_COOKIE, cookie)], profil(&s, &sesi).await?).into_response())
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/dev/akun", get(akun))
        .route("/auth/dev/masuk", post(masuk))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::json;
    use sqlx::PgPool;

    use super::aktif;
    use crate::{tes_util::*, AppState};

    #[test]
    fn hanya_aktif_dengan_flag_satu_dan_tanpa_https() {
        assert!(aktif(Some("1"), false));
        assert!(!aktif(Some("1"), true)); // https = produksi
        assert!(!aktif(Some("true"), false));
        assert!(!aktif(Some("0"), false));
        assert!(!aktif(None, false));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn mati_secara_bawaan(db: PgPool) {
        buat_user(&db, "pemilik@contoh.id", "owner").await;
        let (st, ..) = kirim(&db, "GET", "/api/v1/auth/dev/akun", json!(null), None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (st, ..) = kirim(
            &db,
            "POST",
            "/api/v1/auth/dev/masuk",
            json!({ "email": "pemilik@contoh.id" }),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn aktif_hanya_untuk_akun_seed(db: PgPool) {
        buat_user(&db, "pemilik@contoh.id", "owner").await;
        buat_user(&db, "asli@toko.id", "owner").await;
        let mut state = AppState::baru(db.clone(), false);
        state.dev_login = true;
        let app = || crate::app(state.clone(), "/tidak-ada");

        let (st, _, b) = kirim_ke(app(), "GET", "/api/v1/auth/dev/akun", json!(null), None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            b["data"],
            json!([{ "email": "pemilik@contoh.id", "role": "owner" }])
        );

        // Akun asli ditolak walau flag menyala; sama seperti akun yang tidak ada.
        for email in [
            "asli@toko.id",
            "tidak-ada@contoh.id",
            "x@contoh.id.evil.com",
        ] {
            let (st, h, _) = kirim_ke(
                app(),
                "POST",
                "/api/v1/auth/dev/masuk",
                json!({ "email": email }),
                None,
            )
            .await;
            assert_eq!(st, StatusCode::NOT_FOUND, "{email}");
            assert!(!h.contains_key("set-cookie"));
        }

        let (st, h, b) = kirim_ke(
            app(),
            "POST",
            "/api/v1/auth/dev/masuk",
            json!({ "email": " Pemilik@Contoh.id " }),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(b["data"]["email"], "pemilik@contoh.id");
        let token = h["set-cookie"]
            .to_str()
            .unwrap()
            .strip_prefix("sesi=")
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();
        let (st, _, b) =
            kirim_ke(app(), "GET", "/api/v1/auth/saya", json!(null), Some(&token)).await;
        assert_eq!(
            (st, b["data"]["role"].as_str()),
            (StatusCode::OK, Some("owner"))
        );
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE aksi = 'login.dev'")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(n, 1);
    }
}
