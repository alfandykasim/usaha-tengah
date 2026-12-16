//! Identitas aplikasi (nama, deskripsi, logo) yang tampil di web. Dibaca publik (halaman Masuk, Landing); diubah superadmin.
//! Kontrak: docs/api/aplikasi.md.
use axum::{
    body::Bytes,
    extract::{rejection::JsonRejection, DefaultBodyLimit, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    admin::Superadmin,
    api::{ok, ApiError, DATA_TIDAK_VALID, PERMINTAAN_SALAH, TIDAK_DITEMUKAN},
    audit::catat,
    batas::KlienIp,
    AppState,
};

const MAKS_LOGO: usize = 512 * 1024;
const LOGO_TERLALU_BESAR: ApiError = ApiError::new(
    StatusCode::PAYLOAD_TOO_LARGE,
    "LOGO_TERLALU_BESAR",
    "Logo maksimal 512 KB.",
);
const LOGO_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "LOGO_TIDAK_VALID",
    "Logo harus berupa gambar PNG, JPEG, WebP, atau SVG.",
);

/// Jenis gambar dari isinya (bukan dari nama berkas atau header kiriman, yang bisa dipalsukan).
fn jenis_gambar(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Some("image/webp")
    } else if std::str::from_utf8(&b[..b.len().min(2048)]).is_ok_and(|t| t.contains("<svg")) {
        Some("image/svg+xml")
    } else {
        None
    }
}

async fn baca(State(s): State<AppState>) -> Result<Json<Value>, ApiError> {
    let (nama, deskripsi, ada, versi): (String, String, bool, i64) = sqlx::query_as(
        "SELECT nama, deskripsi, logo IS NOT NULL, extract(epoch FROM diubah)::bigint FROM pengaturan_aplikasi",
    )
    .fetch_one(&s.db)
    .await?;
    Ok(ok(json!({
        "nama": nama,
        "deskripsi": deskripsi,
        "logo_url": ada.then(|| format!("/api/v1/aplikasi/logo?v={versi}")),
    })))
}

async fn logo(State(s): State<AppState>) -> Result<Response, ApiError> {
    let baris: Option<(Option<Vec<u8>>, Option<String>)> =
        sqlx::query_as("SELECT logo, logo_tipe FROM pengaturan_aplikasi")
            .fetch_optional(&s.db)
            .await?;
    let Some((Some(data), Some(tipe))) = baris else {
        return Err(TIDAK_DITEMUKAN);
    };
    // CSP + nosniff: SVG yang dibuka langsung tidak bisa menjalankan skrip.
    Ok((
        [
            (header::CONTENT_TYPE, tipe),
            (header::CACHE_CONTROL, "public, max-age=3600".into()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".into()),
            (
                header::CONTENT_SECURITY_POLICY,
                "default-src 'none'; style-src 'unsafe-inline'; sandbox".into(),
            ),
        ],
        data,
    )
        .into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ubah {
    nama: String,
    deskripsi: String,
}

async fn ubah(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    body: Result<Json<Ubah>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let (nama, deskripsi) = (b.nama.trim(), b.deskripsi.trim());
    if nama.is_empty() || nama.chars().count() > 60 || deskripsi.chars().count() > 200 {
        return Err(DATA_TIDAK_VALID);
    }
    let mut tx = s.db.begin().await?;
    sqlx::query("UPDATE pengaturan_aplikasi SET nama = $1, deskripsi = $2, diubah = now()")
        .bind(nama)
        .bind(deskripsi)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "aplikasi.ubah",
        None,
        json!({ "nama": nama }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "tersimpan": true })))
}

/// Badan permintaan = isi gambar mentah.
async fn unggah_logo(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    isi: Bytes,
) -> Result<Json<Value>, ApiError> {
    if isi.len() > MAKS_LOGO {
        return Err(LOGO_TERLALU_BESAR);
    }
    let tipe = jenis_gambar(&isi).ok_or(LOGO_TIDAK_VALID)?;
    let mut tx = s.db.begin().await?;
    sqlx::query("UPDATE pengaturan_aplikasi SET logo = $1, logo_tipe = $2, diubah = now()")
        .bind(isi.to_vec())
        .bind(tipe)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "aplikasi.logo_ubah",
        None,
        json!({ "tipe": tipe, "ukuran": isi.len() }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "tersimpan": true })))
}

async fn hapus_logo(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
) -> Result<Json<Value>, ApiError> {
    let mut tx = s.db.begin().await?;
    sqlx::query("UPDATE pengaturan_aplikasi SET logo = NULL, logo_tipe = NULL, diubah = now()")
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "aplikasi.logo_hapus",
        None,
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "dihapus": true })))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/aplikasi", get(baca))
        .route("/aplikasi/logo", get(logo))
        .route("/admin/aplikasi", axum::routing::put(ubah))
        .route(
            "/admin/aplikasi/logo",
            post(unggah_logo)
                .delete(hapus_logo)
                .layer(DefaultBodyLimit::max(MAKS_LOGO + 1024)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tes_util::{app_tes, buat_user, kirim_ke, kirim_mentah, masuk};
    use sqlx::PgPool;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDRfake";

    #[sqlx::test(migrations = "../migrations")]
    async fn nama_deskripsi_dan_logo_diatur_superadmin_dibaca_publik(db: PgPool) {
        buat_user(&db, "admin@x.id", "superadmin").await;
        buat_user(&db, "p@x.id", "owner").await;
        let admin = masuk(&db, "admin@x.id").await;
        let owner = masuk(&db, "p@x.id").await;
        let app = app_tes(&db);
        // Bawaan, tanpa login.
        let (st, _, b) = kirim_ke(app.clone(), "GET", "/api/v1/aplikasi", json!({}), None).await;
        assert_eq!(
            (
                st,
                b["data"]["nama"].as_str(),
                b["data"]["logo_url"].is_null()
            ),
            (StatusCode::OK, Some("UsahaKu"), true)
        );
        // Ubah: hanya superadmin, nama wajib dan dibatasi panjangnya.
        let ubah = |cookie: Option<String>, nama: String| {
            let app = app.clone();
            async move {
                kirim_ke(
                    app,
                    "PUT",
                    "/api/v1/admin/aplikasi",
                    json!({ "nama": nama, "deskripsi": "Kasir offline" }),
                    cookie.as_deref(),
                )
                .await
            }
        };
        assert_eq!(
            ubah(Some(owner.clone()), "X".into()).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(ubah(None, "X".into()).await.0, StatusCode::UNAUTHORIZED);
        assert_eq!(
            ubah(Some(admin.clone()), "  ".into()).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            ubah(Some(admin.clone()), "x".repeat(61)).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            ubah(Some(admin.clone()), " Toko Pusat ".into()).await.0,
            StatusCode::OK
        );
        let (_, _, b) = kirim_ke(app.clone(), "GET", "/api/v1/aplikasi", json!({}), None).await;
        assert_eq!(
            (b["data"]["nama"].as_str(), b["data"]["deskripsi"].as_str()),
            (Some("Toko Pusat"), Some("Kasir offline"))
        );

        // Logo: raw bytes; tipe ditentukan dari isi.
        let unggah = |cookie: &str, isi: Vec<u8>| {
            kirim_mentah(
                app.clone(),
                "POST",
                "/api/v1/admin/aplikasi/logo",
                isi,
                vec![
                    ("cookie".into(), format!("sesi={cookie}")),
                    ("content-type".into(), "application/octet-stream".into()),
                ],
            )
        };
        assert_eq!(unggah(&owner, PNG.to_vec()).await.0, StatusCode::FORBIDDEN);
        assert_eq!(
            unggah(&admin, b"bukan gambar".to_vec()).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            unggah(&admin, b"<?php echo 1;".to_vec()).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let mut besar = PNG.to_vec();
        besar.resize(MAKS_LOGO + 1, 0);
        assert_eq!(unggah(&admin, besar).await.0, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(unggah(&admin, PNG.to_vec()).await.0, StatusCode::OK);
        let (_, _, b) = kirim_ke(app.clone(), "GET", "/api/v1/aplikasi", json!({}), None).await;
        assert!(b["data"]["logo_url"]
            .as_str()
            .unwrap()
            .starts_with("/api/v1/aplikasi/logo?v="));
        let (st, h, _) =
            kirim_mentah(app.clone(), "GET", "/api/v1/aplikasi/logo", vec![], vec![]).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(h[header::CONTENT_TYPE], "image/png");
        assert_eq!(h[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
        assert!(h[header::CONTENT_SECURITY_POLICY]
            .to_str()
            .unwrap()
            .contains("default-src 'none'"));
        let tersimpan: Vec<u8> = sqlx::query_scalar("SELECT logo FROM pengaturan_aplikasi")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(tersimpan, PNG);
        // SVG diterima; hapus mengembalikan ke tanpa logo (404).
        assert_eq!(
            unggah(
                &admin,
                b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec()
            )
            .await
            .0,
            StatusCode::OK
        );
        let (_, h, _) =
            kirim_mentah(app.clone(), "GET", "/api/v1/aplikasi/logo", vec![], vec![]).await;
        assert_eq!(h[header::CONTENT_TYPE], "image/svg+xml");
        let (st, _, _) = kirim_ke(
            app.clone(),
            "DELETE",
            "/api/v1/admin/aplikasi/logo",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            kirim_mentah(app.clone(), "GET", "/api/v1/aplikasi/logo", vec![], vec![])
                .await
                .0,
            StatusCode::NOT_FOUND
        );
        let log: i64 =
            sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE aksi LIKE 'aplikasi.%'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(log, 4);
    }
}
