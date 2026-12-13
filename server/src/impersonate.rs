//! Impersonate (P9): superadmin melihat sebagai pemilik tenant. Kontrak: docs/api/admin.md.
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
    admin::Superadmin,
    api::{ok, ApiError, DILARANG, PERMINTAAN_SALAH},
    audit::catat,
    auth::{profil, set_cookie, simpan_sesi, Sesi, MASA_SESI_DETIK, SESI_TIDAK_VALID},
    batas::KlienIp,
    AppState,
};

const MASA_IMPERSONATE_DETIK: i64 = 3600;
const PEMILIK_TIDAK_DITEMUKAN: ApiError = ApiError::new(
    axum::http::StatusCode::NOT_FOUND,
    "PEMILIK_TIDAK_DITEMUKAN",
    "Pemilik tidak ditemukan.",
);

#[derive(Deserialize)]
struct Mulai {
    user_id: Uuid,
}

async fn mulai(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    body: Result<Json<Mulai>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let target: (String, String) =
        sqlx::query_as("SELECT email, role FROM users WHERE id = $1 AND aktif")
            .bind(b.user_id)
            .fetch_optional(&s.db)
            .await?
            .ok_or(PEMILIK_TIDAK_DITEMUKAN)?;
    if target.1 != "owner" {
        return Err(DILARANG); // superadmin tidak boleh meng-impersonate superadmin
    }
    // Tenant dipilih dengan aturan yang sama seperti laporan (TenantSesi), supaya log dan data yang terlihat cocok.
    let tenant: Uuid = sqlx::query_scalar(
        "SELECT a.tenant_id FROM tenant_anggota a JOIN tenants t ON t.id = a.tenant_id
         WHERE a.user_id = $1 AND t.aktif ORDER BY a.tenant_id LIMIT 1",
    )
    .bind(b.user_id)
    .fetch_optional(&s.db)
    .await?
    .ok_or(PEMILIK_TIDAK_DITEMUKAN)?;

    // Log dan sesi satu transaksi: tidak ada impersonate tanpa catatan.
    let mut tx = s.db.begin().await?;
    sqlx::query("INSERT INTO impersonate_log (aktor, tenant_id) VALUES ($1, $2)")
        .bind(admin.user_id)
        .bind(tenant)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM sesi WHERE id_hash = $1")
        .bind(&admin.id_hash)
        .execute(&mut *tx)
        .await?;
    let token = simpan_sesi(
        &mut *tx,
        b.user_id,
        Some(admin.user_id),
        MASA_IMPERSONATE_DETIK,
    )
    .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "impersonate.mulai",
        Some(b.user_id.to_string()),
        json!({ "tenant_id": tenant }),
        &ip,
    )
    .await?;
    tx.commit().await?;

    let sesi = Sesi {
        id_hash: String::new(),
        user_id: b.user_id,
        email: target.0,
        role: target.1,
        impersonated_by: Some(admin.user_id),
    };
    let cookie = set_cookie(&token, MASA_IMPERSONATE_DETIK, s.secure);
    Ok(([(header::SET_COOKIE, cookie)], profil(&s, &sesi).await?).into_response())
}

/// Mengakhiri impersonate: sesi pemilik dihapus dan superadmin mendapat sesi biasa yang baru.
async fn berhenti(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    sesi: Sesi,
) -> Result<Response, ApiError> {
    let admin_id = sesi.impersonated_by.ok_or(DILARANG)?;
    let mut tx = s.db.begin().await?;
    sqlx::query("DELETE FROM sesi WHERE id_hash = $1")
        .bind(&sesi.id_hash)
        .execute(&mut *tx)
        .await?;
    let admin: Option<String> = sqlx::query_scalar(
        "SELECT email FROM users WHERE id = $1 AND aktif AND role = 'superadmin'",
    )
    .bind(admin_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(email) = admin else {
        tx.commit().await?; // sesi impersonate tetap dicabut walau superadmin sudah dinonaktifkan
        return Err(SESI_TIDAK_VALID);
    };
    let token = simpan_sesi(&mut *tx, admin_id, None, MASA_SESI_DETIK).await?;
    catat(
        &mut *tx,
        Some(admin_id),
        "impersonate.berhenti",
        Some(sesi.user_id.to_string()),
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;

    let sesi = Sesi {
        id_hash: String::new(),
        user_id: admin_id,
        email,
        role: "superadmin".into(),
        impersonated_by: None,
    };
    let cookie = set_cookie(&token, MASA_SESI_DETIK, s.secure);
    Ok(([(header::SET_COOKIE, cookie)], profil(&s, &sesi).await?).into_response())
}

// shortcut: 500 catatan terbaru tanpa paginasi; tambahkan bila riwayat sudah panjang.
async fn log(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let data = sqlx::query_scalar::<_, Value>(
        r#"SELECT COALESCE(json_agg(json_build_object(
                  'id', l.id, 'aktor', json_build_object('id', u.id, 'email', u.email),
                  'tenant', json_build_object('id', t.id, 'nama', t.nama),
                  'waktu', to_char(l.waktu AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')) ORDER BY l.id DESC), '[]'::json)
           FROM (SELECT * FROM impersonate_log ORDER BY id DESC LIMIT 500) l
           JOIN users u ON u.id = l.aktor JOIN tenants t ON t.id = l.tenant_id"#,
    )
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/impersonate", post(mulai))
        .route("/admin/impersonate/berhenti", post(berhenti))
        .route("/admin/impersonate-log", get(log))
}

#[cfg(test)]
mod tests {
    use axum::http::{header, HeaderMap, StatusCode};
    use serde_json::json;
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

    struct Dunia {
        admin: Uuid,
        pemilik_a: Uuid,
        pemilik_b: Uuid,
        kantor_a: Uuid,
        cookie_admin: String,
    }

    async fn dunia(db: &PgPool) -> Dunia {
        let admin = buat_user(db, "admin@x.id", "superadmin").await;
        let pemilik_a = buat_user(db, "a@x.id", "owner").await;
        let pemilik_b = buat_user(db, "b@x.id", "owner").await;
        let ta = buat_tenant(db, "Tenant A", pemilik_a).await;
        let tb = buat_tenant(db, "Tenant B", pemilik_b).await;
        let kantor_a: Uuid = sqlx::query_scalar(
            "INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'Kantor A') RETURNING id",
        )
        .bind(ta)
        .fetch_one(db)
        .await
        .unwrap();
        sqlx::query("INSERT INTO kantor (tenant_id, nama) VALUES ($1, 'Kantor B')")
            .bind(tb)
            .execute(db)
            .await
            .unwrap();
        Dunia {
            admin,
            pemilik_a,
            pemilik_b,
            kantor_a,
            cookie_admin: masuk(db, "admin@x.id").await,
        }
    }

    async fn panggil(
        db: &PgPool,
        metode: &str,
        path: &str,
        body: Value,
        cookie: Option<&str>,
    ) -> (StatusCode, HeaderMap, Value) {
        kirim_ke(app_tes(db), metode, path, body, cookie).await
    }

    fn token(h: &HeaderMap) -> String {
        h[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .strip_prefix("sesi=")
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string()
    }

    async fn mulai_sebagai(db: &PgPool, _d: &Dunia, target: Uuid) -> String {
        let (status, h, _) = panggil(
            db,
            "POST",
            "/api/v1/admin/impersonate",
            json!({ "user_id": target }),
            Some(&masuk(db, "admin@x.id").await),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        token(&h)
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn superadmin_menjadi_pemilik_dan_tercatat(db: PgPool) {
        let d = dunia(&db).await;
        let (status, h, body) = panggil(
            &db,
            "POST",
            "/api/v1/admin/impersonate",
            json!({ "user_id": d.pemilik_a }),
            Some(&d.cookie_admin),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let data = &body["data"];
        assert_eq!(
            (
                data["role"].as_str(),
                data["tenant"]["nama"].as_str(),
                &data["impersonated_by"]
            ),
            (Some("owner"), Some("Tenant A"), &json!(d.admin))
        );
        let cookie = h[header::SET_COOKIE].to_str().unwrap();
        assert!(
            cookie.contains("HttpOnly") && cookie.contains("Max-Age=3600"),
            "{cookie}"
        );

        // Sesi tersimpan 1 jam, bertanda superadmin; catatan ada.
        let (menit, oleh): (f64, Uuid) = sqlx::query_as("SELECT (EXTRACT(EPOCH FROM kedaluwarsa - now()) / 60)::float8, impersonated_by FROM sesi WHERE user_id = $1").bind(d.pemilik_a).fetch_one(&db).await.unwrap();
        assert!((59.0..=60.1).contains(&menit) && oleh == d.admin, "{menit}");
        let (aktor, tenant): (Uuid, String) = sqlx::query_as(
            "SELECT l.aktor, t.nama FROM impersonate_log l JOIN tenants t ON t.id = l.tenant_id",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!((aktor, tenant.as_str()), (d.admin, "Tenant A"));
        // Sesi superadmin lama tidak dibiarkan menggantung.
        let sesi_admin: i64 = sqlx::query_scalar("SELECT count(*) FROM sesi WHERE user_id = $1")
            .bind(d.admin)
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(sesi_admin, 0);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn sesi_impersonate_hanya_melihat_tenant_target(db: PgPool) {
        let d = dunia(&db).await;
        let imp = mulai_sebagai(&db, &d, d.pemilik_a).await;
        let (status, _, kantor) =
            panggil(&db, "GET", "/api/v1/kantor", json!(null), Some(&imp)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(kantor["data"].as_array().unwrap().len(), 1);
        assert_eq!(kantor["data"][0]["kantor_id"], json!(d.kantor_a));
        let (_, _, saya) = panggil(&db, "GET", "/api/v1/auth/saya", json!(null), Some(&imp)).await;
        assert_eq!(saya["data"]["impersonated_by"], json!(d.admin));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn hanya_superadmin_asli_boleh_memulai(db: PgPool) {
        let d = dunia(&db).await;
        let owner = masuk(&db, "a@x.id").await;
        let mulai = json!({ "user_id": d.pemilik_b });
        assert_eq!(
            panggil(
                &db,
                "POST",
                "/api/v1/admin/impersonate",
                mulai.clone(),
                Some(&owner)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            panggil(
                &db,
                "POST",
                "/api/v1/admin/impersonate",
                mulai.clone(),
                None
            )
            .await
            .0,
            StatusCode::UNAUTHORIZED
        );
        // Sesi impersonate (berperan owner) tidak bisa impersonate lagi, membuka admin, atau membaca log.
        let imp = mulai_sebagai(&db, &d, d.pemilik_a).await;
        assert_eq!(
            panggil(&db, "POST", "/api/v1/admin/impersonate", mulai, Some(&imp))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            panggil(&db, "GET", "/api/v1/admin/tenant", json!(null), Some(&imp))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            panggil(
                &db,
                "GET",
                "/api/v1/admin/impersonate-log",
                json!(null),
                Some(&imp)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        let jumlah: i64 = sqlx::query_scalar("SELECT count(*) FROM impersonate_log")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(jumlah, 1, "hanya impersonate yang sah yang tercatat");
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn target_tidak_sah_ditolak_tanpa_jejak(db: PgPool) {
        let d = dunia(&db).await;
        let lain_admin = buat_user(&db, "admin2@x.id", "superadmin").await;
        let nonaktif = buat_user(&db, "mati@x.id", "owner").await;
        buat_tenant(&db, "Tenant Mati", nonaktif).await;
        sqlx::query("UPDATE users SET aktif = false WHERE id = $1")
            .bind(nonaktif)
            .execute(&db)
            .await
            .unwrap();
        let tanpa_tenant = buat_user(&db, "yatim@x.id", "owner").await;
        let tenant_nonaktif = buat_user(&db, "tn@x.id", "owner").await;
        let tid = buat_tenant(&db, "Tenant Nonaktif", tenant_nonaktif).await;
        sqlx::query("UPDATE tenants SET aktif = false WHERE id = $1")
            .bind(tid)
            .execute(&db)
            .await
            .unwrap();

        for (target, status, kode) in [
            (lain_admin, StatusCode::FORBIDDEN, "DILARANG"),
            (d.admin, StatusCode::FORBIDDEN, "DILARANG"),
            (
                Uuid::nil(),
                StatusCode::NOT_FOUND,
                "PEMILIK_TIDAK_DITEMUKAN",
            ),
            (nonaktif, StatusCode::NOT_FOUND, "PEMILIK_TIDAK_DITEMUKAN"),
            (
                tanpa_tenant,
                StatusCode::NOT_FOUND,
                "PEMILIK_TIDAK_DITEMUKAN",
            ),
            (
                tenant_nonaktif,
                StatusCode::NOT_FOUND,
                "PEMILIK_TIDAK_DITEMUKAN",
            ),
        ] {
            let (s, _, body) = panggil(
                &db,
                "POST",
                "/api/v1/admin/impersonate",
                json!({ "user_id": target }),
                Some(&d.cookie_admin),
            )
            .await;
            assert_eq!(
                (s, body["error"]["kode"].as_str()),
                (status, Some(kode)),
                "{target}"
            );
        }
        assert_eq!(
            panggil(
                &db,
                "POST",
                "/api/v1/admin/impersonate",
                json!({ "user_id": "bukan-uuid" }),
                Some(&d.cookie_admin)
            )
            .await
            .0,
            StatusCode::BAD_REQUEST
        );
        let (log, sesi_admin): (i64, i64) = (
            sqlx::query_scalar("SELECT count(*) FROM impersonate_log")
                .fetch_one(&db)
                .await
                .unwrap(),
            sqlx::query_scalar("SELECT count(*) FROM sesi WHERE user_id = $1")
                .bind(d.admin)
                .fetch_one(&db)
                .await
                .unwrap(),
        );
        assert_eq!(
            (log, sesi_admin),
            (0, 1),
            "gagal tidak mencatat dan tidak mencabut sesi admin"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn berhenti_kembali_ke_sesi_superadmin(db: PgPool) {
        let d = dunia(&db).await;
        let imp = mulai_sebagai(&db, &d, d.pemilik_a).await;
        let (status, h, body) = panggil(
            &db,
            "POST",
            "/api/v1/admin/impersonate/berhenti",
            json!({}),
            Some(&imp),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            (
                body["data"]["role"].as_str(),
                &body["data"]["impersonated_by"]
            ),
            (Some("superadmin"), &json!(null))
        );
        let baru = token(&h);
        assert_eq!(
            panggil(&db, "GET", "/api/v1/auth/saya", json!(null), Some(&imp))
                .await
                .0,
            StatusCode::UNAUTHORIZED,
            "sesi impersonate sudah mati"
        );
        assert_eq!(
            panggil(&db, "GET", "/api/v1/admin/tenant", json!(null), Some(&baru))
                .await
                .0,
            StatusCode::OK
        );
        // Sesi biasa tidak bisa memakai "berhenti".
        assert_eq!(
            panggil(
                &db,
                "POST",
                "/api/v1/admin/impersonate/berhenti",
                json!({}),
                Some(&baru)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            panggil(
                &db,
                "POST",
                "/api/v1/admin/impersonate/berhenti",
                json!({}),
                None
            )
            .await
            .0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn berhenti_gagal_bila_superadmin_dinonaktifkan(db: PgPool) {
        let d = dunia(&db).await;
        let imp = mulai_sebagai(&db, &d, d.pemilik_a).await;
        sqlx::query("UPDATE users SET aktif = false WHERE id = $1")
            .bind(d.admin)
            .execute(&db)
            .await
            .unwrap();
        // Sesi impersonate ikut mati begitu pengaktornya dinonaktifkan; berhenti tidak membuat sesi admin baru.
        let (status, _, _) = panggil(
            &db,
            "POST",
            "/api/v1/admin/impersonate/berhenti",
            json!({}),
            Some(&imp),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let sesi_admin: i64 = sqlx::query_scalar("SELECT count(*) FROM sesi WHERE user_id = $1")
            .bind(d.admin)
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(
            sesi_admin, 1,
            "hanya sisa login awal; tidak ada sesi admin baru"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn impersonate_kedaluwarsa_dan_logout(db: PgPool) {
        let d = dunia(&db).await;
        let imp = mulai_sebagai(&db, &d, d.pemilik_a).await;
        sqlx::query("UPDATE sesi SET kedaluwarsa = now() - interval '1 second' WHERE impersonated_by IS NOT NULL").execute(&db).await.unwrap();
        assert_eq!(
            panggil(&db, "GET", "/api/v1/kantor", json!(null), Some(&imp))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );

        let imp2 = mulai_sebagai(&db, &d, d.pemilik_a).await;
        assert_eq!(
            panggil(&db, "POST", "/api/v1/auth/logout", json!({}), Some(&imp2))
                .await
                .0,
            StatusCode::OK
        );
        assert_eq!(
            panggil(&db, "GET", "/api/v1/kantor", json!(null), Some(&imp2))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn log_terbaru_dulu_dan_hanya_superadmin(db: PgPool) {
        let d = dunia(&db).await;
        let imp = mulai_sebagai(&db, &d, d.pemilik_a).await;
        let (_, h, _) = panggil(
            &db,
            "POST",
            "/api/v1/admin/impersonate/berhenti",
            json!({}),
            Some(&imp),
        )
        .await;
        let admin_baru = token(&h);
        let (status, _, _) = panggil(
            &db,
            "POST",
            "/api/v1/admin/impersonate",
            json!({ "user_id": d.pemilik_b }),
            Some(&admin_baru),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        let (status, _, body) = panggil(
            &db,
            "GET",
            "/api/v1/admin/impersonate-log",
            json!(null),
            Some(&admin_baru),
        )
        .await;
        // Sesi admin baru dicabut saat impersonate kedua, jadi pakai login ulang.
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
        let ulang = masuk(&db, "admin@x.id").await;
        let (status, _, body) = panggil(
            &db,
            "GET",
            "/api/v1/admin/impersonate-log",
            json!(null),
            Some(&ulang),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let nama: Vec<&str> = body["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["tenant"]["nama"].as_str().unwrap())
            .collect();
        assert_eq!(nama, ["Tenant B", "Tenant A"]);
        assert_eq!(body["data"][0]["aktor"]["email"], "admin@x.id");
        assert!(body["data"][0]["waktu"].as_str().unwrap().ends_with('Z'));
        let owner = masuk(&db, "a@x.id").await;
        assert_eq!(
            panggil(
                &db,
                "GET",
                "/api/v1/admin/impersonate-log",
                json!(null),
                Some(&owner)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
    }
}
