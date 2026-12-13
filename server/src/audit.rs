//! Audit log aksi penting (P11). Kontrak: docs/api/admin.md. Detail tidak boleh memuat rahasia
//! (kata sandi, token, teks serial).
use axum::{
    extract::{rejection::QueryRejection, Query, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::Value;
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    admin::Superadmin,
    api::{ok, ApiError, PERMINTAAN_SALAH},
    AppState,
};

/// Menulis satu catatan. Dipanggil di dalam transaksi aksinya bila ada, supaya aksi dan catatannya jadi satu.
pub async fn catat<'e, E: PgExecutor<'e>>(
    db: E,
    aktor: Option<Uuid>,
    aksi: &str,
    target: Option<String>,
    detail: Value,
    ip: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO audit_log (aktor, aksi, target, detail, ip) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(aktor)
    .bind(aksi)
    .bind(target)
    .bind(detail)
    .bind(ip)
    .execute(db)
    .await?;
    Ok(())
}

#[derive(Deserialize)]
struct Filter {
    aksi: Option<String>,
}

// shortcut: 500 catatan terbaru tanpa paginasi dan tanpa masa simpan; hapus yang lama dengan
// `DELETE FROM audit_log WHERE waktu < now() - interval '1 year'` bila tabel membesar.
async fn daftar(
    State(s): State<AppState>,
    _: Superadmin,
    f: Result<Query<Filter>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(f) = f.map_err(|_| PERMINTAAN_SALAH)?;
    let data = sqlx::query_scalar::<_, Value>(
        r#"SELECT COALESCE(json_agg(json_build_object(
                  'id', l.id, 'waktu', to_char(l.waktu AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"'),
                  'aktor', CASE WHEN u.id IS NULL THEN NULL ELSE json_build_object('id', u.id, 'email', u.email) END,
                  'aksi', l.aksi, 'target', l.target, 'detail', l.detail, 'ip', l.ip) ORDER BY l.id DESC), '[]'::json)
           FROM (SELECT * FROM audit_log WHERE $1::text IS NULL OR aksi = $1 ORDER BY id DESC LIMIT 500) l
           LEFT JOIN users u ON u.id = l.aktor"#,
    )
    .bind(f.aksi)
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/admin/audit-log", get(daftar))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::json;
    use sqlx::PgPool;
    use usahaku_protocol::serial::make_serial;

    use super::*;
    use crate::{auth::sha256_hex, tes_util::*};

    async fn aksi(db: &PgPool) -> Vec<String> {
        sqlx::query_scalar("SELECT aksi FROM audit_log ORDER BY id")
            .fetch_all(db)
            .await
            .unwrap()
    }

    async fn semua_teks(db: &PgPool) -> String {
        let baris: Vec<String> = sqlx::query_scalar("SELECT row_to_json(a)::text FROM audit_log a")
            .fetch_all(db)
            .await
            .unwrap();
        baris.join("\n")
    }

    async fn panggil(
        db: &PgPool,
        metode: &str,
        path: &str,
        body: Value,
        cookie: Option<&str>,
    ) -> (StatusCode, Value) {
        let (status, _, body) = kirim_ke(app_tes(db), metode, path, body, cookie).await;
        (status, body)
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn login_dan_logout_tercatat_tanpa_rahasia(db: PgPool) {
        let pemilik = buat_user(&db, "a@x.id", "owner").await;
        let salah = json!({ "email": "Orang@Asing.id", "kata_sandi": "kata-sandi-rahasia-9" });
        assert_eq!(
            panggil(&db, "POST", "/api/v1/auth/login", salah, None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let cookie = masuk(&db, "a@x.id").await;
        assert_eq!(
            panggil(&db, "POST", "/api/v1/auth/logout", json!({}), Some(&cookie))
                .await
                .0,
            StatusCode::OK
        );

        assert_eq!(aksi(&db).await, ["login.gagal", "login.berhasil", "logout"]);
        let (aktor, detail): (Option<Uuid>, Value) =
            sqlx::query_as("SELECT aktor, detail FROM audit_log WHERE aksi = 'login.gagal'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(
            (aktor, detail["email"].as_str()),
            (None, Some("orang@asing.id"))
        );
        let berhasil: Option<Uuid> =
            sqlx::query_scalar("SELECT aktor FROM audit_log WHERE aksi = 'login.berhasil'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(berhasil, Some(pemilik));

        let teks = semua_teks(&db).await;
        assert!(
            !teks.contains("kata-sandi-rahasia-9")
                && !teks.contains(SANDI)
                && !teks.contains(&cookie),
            "rahasia bocor ke audit: {teks}"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn aksi_admin_tercatat_dengan_aktor_dan_target(db: PgPool) {
        let admin = buat_user(&db, "admin@x.id", "superadmin").await;
        let cookie = masuk(&db, "admin@x.id").await;
        let (_, tenant) = panggil(
            &db,
            "POST",
            "/api/v1/admin/tenant",
            json!({ "nama": "Warung", "email": "p@x.id", "kata_sandi": "sementara-1" }),
            Some(&cookie),
        )
        .await;
        let tenant_id = tenant["data"]["tenant"]["id"].as_str().unwrap().to_string();
        let serial = make_serial("Warung", "2099-12-31", &KUNCI_RAHASIA);
        let (_, dibuat) = panggil(
            &db,
            "POST",
            "/api/v1/admin/serial",
            json!({ "tenant_id": tenant_id, "serial": serial }),
            Some(&cookie),
        )
        .await;
        let serial_id = dibuat["data"]["id"].as_str().unwrap().to_string();
        panggil(
            &db,
            "POST",
            &format!("/api/v1/admin/serial/{serial_id}/cabut"),
            json!({}),
            Some(&cookie),
        )
        .await;

        let baris: Vec<(Option<Uuid>, String, Option<String>)> =
            sqlx::query_as("SELECT aktor, aksi, target FROM audit_log WHERE aksi LIKE 'tenant.%' OR aksi LIKE 'serial.%' ORDER BY id").fetch_all(&db).await.unwrap();
        assert_eq!(
            baris,
            [
                (Some(admin), "tenant.buat".into(), Some(tenant_id)),
                (Some(admin), "serial.daftar".into(), Some(serial_id.clone())),
                (Some(admin), "serial.cabut".into(), Some(serial_id))
            ]
        );
        let teks = semua_teks(&db).await;
        assert!(
            !teks.contains(&serial)
                && !teks.contains(&sha256_hex(&serial))
                && !teks.contains("sementara-1"),
            "rahasia bocor ke audit: {teks}"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn aksi_gagal_tidak_meninggalkan_catatan(db: PgPool) {
        buat_user(&db, "admin@x.id", "superadmin").await;
        let cookie = masuk(&db, "admin@x.id").await;
        let sebelum = aksi(&db).await.len();
        let (status, _) = panggil(
            &db,
            "POST",
            "/api/v1/admin/serial/00000000-0000-0000-0000-000000000000/cabut",
            json!({}),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = panggil(
            &db,
            "POST",
            "/api/v1/admin/serial",
            json!({ "tenant_id": Uuid::nil(), "serial": "UK1.ngawur" }),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(aksi(&db).await.len(), sebelum);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn impersonate_dan_perangkat_tercatat(db: PgPool) {
        let admin = buat_user(&db, "admin@x.id", "superadmin").await;
        let pemilik = buat_user(&db, "a@x.id", "owner").await;
        let tenant = buat_tenant(&db, "Warung", pemilik).await;
        let cookie = masuk(&db, "admin@x.id").await;
        let (_, h, _) = kirim_ke(
            app_tes(&db),
            "POST",
            "/api/v1/admin/impersonate",
            json!({ "user_id": pemilik }),
            Some(&cookie),
        )
        .await;
        let imp = h[axum::http::header::SET_COOKIE]
            .to_str()
            .unwrap()
            .strip_prefix("sesi=")
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();
        panggil(
            &db,
            "POST",
            "/api/v1/admin/impersonate/berhenti",
            json!({}),
            Some(&imp),
        )
        .await;

        let serial = make_serial("Warung", "2099-12-31", &KUNCI_RAHASIA);
        sqlx::query("INSERT INTO serial_terdaftar (tenant_id, hash_serial, nama_di_serial, berakhir) VALUES ($1, $2, 'Warung', '2099-12-31')").bind(tenant).bind(sha256_hex(&serial)).execute(&db).await.unwrap();
        let aktif = json!({ "serial": serial, "device_id": "dev-1", "nama_perangkat": "Kasir", "platform": "linux" });
        let (_, a) = panggil(&db, "POST", "/api/v1/aktivasi", aktif, None).await;
        let token = a["data"]["token_perangkat"].as_str().unwrap().to_string();
        let (status, _, _) = kirim_header(
            app_tes(&db),
            "POST",
            "/api/v1/lisensi/lepas",
            json!({}),
            Some(("authorization", format!("Bearer {token}"))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        let baris: Vec<(Option<Uuid>, String, Option<String>)> = sqlx::query_as("SELECT aktor, aksi, target FROM audit_log WHERE aksi LIKE 'impersonate.%' OR aksi LIKE 'perangkat.%' ORDER BY id").fetch_all(&db).await.unwrap();
        let aksi_urut: Vec<&str> = baris.iter().map(|b| b.1.as_str()).collect();
        assert_eq!(
            aksi_urut,
            [
                "impersonate.mulai",
                "impersonate.berhenti",
                "perangkat.aktivasi",
                "perangkat.lepas"
            ]
        );
        assert_eq!(
            (baris[0].0, baris[0].2.as_deref()),
            (Some(admin), Some(pemilik.to_string().as_str()))
        );
        assert_eq!(baris[1].0, Some(admin));
        assert_eq!((baris[2].0, baris[2].2.as_deref()), (None, Some("dev-1")));
        let teks = semua_teks(&db).await;
        assert!(
            !teks.contains(&serial)
                && !teks.contains(&token)
                && !teks.contains(&sha256_hex(&token)),
            "rahasia bocor ke audit: {teks}"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn endpoint_audit_hanya_superadmin_dengan_filter(db: PgPool) {
        buat_user(&db, "admin@x.id", "superadmin").await;
        buat_user(&db, "a@x.id", "owner").await;
        let owner = masuk(&db, "a@x.id").await;
        let admin = masuk(&db, "admin@x.id").await;
        panggil(
            &db,
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "x@x.id", "kata_sandi": "salah" }),
            None,
        )
        .await;

        let (status, semua) = panggil(
            &db,
            "GET",
            "/api/v1/admin/audit-log",
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{semua}");
        let urut: Vec<&str> = semua["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["aksi"].as_str().unwrap())
            .collect();
        assert_eq!(
            urut,
            ["login.gagal", "login.berhasil", "login.berhasil"],
            "terbaru dulu"
        );
        assert!(semua["data"][0]["waktu"].as_str().unwrap().ends_with('Z'));
        assert_eq!(semua["data"][0]["aktor"], json!(null));
        assert_eq!(semua["data"][1]["aktor"]["email"], "admin@x.id");

        let (_, gagal) = panggil(
            &db,
            "GET",
            "/api/v1/admin/audit-log?aksi=login.gagal",
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(gagal["data"].as_array().unwrap().len(), 1);
        assert_eq!(
            panggil(
                &db,
                "GET",
                "/api/v1/admin/audit-log",
                json!(null),
                Some(&owner)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            panggil(&db, "GET", "/api/v1/admin/audit-log", json!(null), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
    }
}
