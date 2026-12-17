//! Pembaruan aplikasi UsahaKu: superadmin mengunggah installer per platform dan versi; aplikasi desktop/Android
//! mengecek versi terbaru dan mengunduhnya dari sini. Kontrak: docs/api/pembaruan.md.
use std::path::PathBuf;

use axum::{
    body::Body,
    extract::{rejection::QueryRejection, DefaultBodyLimit, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get},
    Json, Router,
};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{
    admin::Superadmin,
    api::{ok, ApiError, DATA_TIDAK_VALID, PERMINTAAN_SALAH, TIDAK_DITEMUKAN},
    audit::catat,
    batas::KlienIp,
    AppState,
};

/// Batas satu berkas (installer Windows/Android bisa puluhan MB).
const MAKS_BERKAS: usize = 400 * 1024 * 1024;
/// Platform yang dikenal: kunci Tauri (`{target}-{arch}`), kecuali Android yang tanpa arsitektur.
const PLATFORM: [&str; 5] = [
    "linux-x86_64",
    "windows-x86_64",
    "darwin-x86_64",
    "darwin-aarch64",
    "android",
];
const BERKAS_TERLALU_BESAR: ApiError = ApiError::new(
    StatusCode::PAYLOAD_TOO_LARGE,
    "BERKAS_TERLALU_BESAR",
    "Berkas pembaruan maksimal 400 MB.",
);

fn folder() -> PathBuf {
    PathBuf::from(std::env::var("PEMBARUAN_DIR").unwrap_or_else(|_| "data/pembaruan".into()))
}

/// `X.Y.Z` → angka untuk dibandingkan; selain itu (mis. `0.7.17-beta.1`) ditolak.
fn parse_versi(v: &str) -> Option<(u64, u64, u64)> {
    let mut p = v.split('.');
    let x = (
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
    );
    p.next().is_none().then_some(x)
}

/// Nama berkas aman untuk disk dan URL: huruf, angka, titik, minus, garis bawah.
fn nama_aman(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 120
        && !n.starts_with('.')
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

#[derive(Deserialize)]
struct Unggah {
    versi: String,
    platform: String,
    nama: String,
    #[serde(default)]
    tanda_tangan: String,
    #[serde(default)]
    catatan: String,
}

/// Badan permintaan = isi installer mentah; metadata lewat query.
async fn unggah(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    q: Result<Query<Unggah>, QueryRejection>,
    badan: Body,
) -> Result<Json<Value>, ApiError> {
    let Query(q) = q.map_err(|_| PERMINTAAN_SALAH)?;
    let versi = q.versi.trim().to_string();
    if parse_versi(&versi).is_none()
        || !PLATFORM.contains(&q.platform.as_str())
        || !nama_aman(&q.nama)
        || q.catatan.chars().count() > 1000
        || (q.platform != "android" && q.tanda_tangan.trim().is_empty())
        || q.tanda_tangan.len() > 2000
    {
        return Err(DATA_TIDAK_VALID);
    }
    let dir = folder();
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|_| crate::api::GALAT_SERVER)?;
    let tujuan = dir.join(format!("{versi}-{}-{}", q.platform, q.nama));
    let sementara = tujuan.with_extension("bagian");
    let mut berkas = tokio::fs::File::create(&sementara)
        .await
        .map_err(|_| crate::api::GALAT_SERVER)?;
    let (mut ukuran, mut hash) = (0usize, Sha256::new());
    let mut aliran = badan.into_data_stream();
    while let Some(potong) = aliran.next().await {
        let potong = potong.map_err(|_| PERMINTAAN_SALAH)?;
        ukuran += potong.len();
        if ukuran > MAKS_BERKAS {
            drop(berkas);
            let _ = tokio::fs::remove_file(&sementara).await;
            return Err(BERKAS_TERLALU_BESAR);
        }
        hash.update(&potong);
        berkas
            .write_all(&potong)
            .await
            .map_err(|_| crate::api::GALAT_SERVER)?;
    }
    berkas.flush().await.map_err(|_| crate::api::GALAT_SERVER)?;
    drop(berkas);
    if ukuran == 0 {
        let _ = tokio::fs::remove_file(&sementara).await;
        return Err(DATA_TIDAK_VALID);
    }
    let sha: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    // Ganti rilis yang sama (versi + platform): berkas lama dihapus.
    let lama: Option<(String,)> =
        sqlx::query_as("SELECT nama_berkas FROM rilis_aplikasi WHERE versi = $1 AND platform = $2")
            .bind(&versi)
            .bind(&q.platform)
            .fetch_optional(&s.db)
            .await?;
    tokio::fs::rename(&sementara, &tujuan)
        .await
        .map_err(|_| crate::api::GALAT_SERVER)?;
    let mut tx = s.db.begin().await?;
    let (id,): (i64,) = sqlx::query_as(
        "INSERT INTO rilis_aplikasi (versi, platform, nama_berkas, ukuran, sha256, tanda_tangan, catatan)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (versi, platform) DO UPDATE SET nama_berkas = EXCLUDED.nama_berkas, ukuran = EXCLUDED.ukuran,
           sha256 = EXCLUDED.sha256, tanda_tangan = EXCLUDED.tanda_tangan, catatan = EXCLUDED.catatan,
           url_luar = EXCLUDED.url_luar, dibuat = now()
         RETURNING id",
    )
    .bind(&versi)
    .bind(&q.platform)
    .bind(&q.nama)
    .bind(ukuran as i64)
    .bind(&sha)
    .bind(q.tanda_tangan.trim())
    .bind(q.catatan.trim())
    .fetch_one(&mut *tx)
    .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "pembaruan.unggah",
        None,
        json!({ "versi": versi, "platform": q.platform, "ukuran": ukuran }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    if let Some((nama_lama,)) = lama {
        if nama_lama != q.nama {
            let _ = tokio::fs::remove_file(dir.join(format!("{versi}-{}-{nama_lama}", q.platform)))
                .await;
        }
    }
    Ok(ok(json!({ "id": id, "sha256": sha, "ukuran": ukuran })))
}

#[derive(Deserialize)]
struct Tautan {
    versi: String,
    platform: String,
    url: String,
    #[serde(default)]
    tanda_tangan: String,
    #[serde(default)]
    catatan: String,
}

/// Daftarkan rilis yang berkasnya di tempat lain: cukup URL unduhan langsung (https).
async fn tautan(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    Json(q): Json<Tautan>,
) -> Result<Json<Value>, ApiError> {
    let (versi, url) = (q.versi.trim().to_string(), q.url.trim().to_string());
    if parse_versi(&versi).is_none()
        || !PLATFORM.contains(&q.platform.as_str())
        || !url.starts_with("https://")
        || url.len() > 2000
        || url.chars().any(char::is_whitespace)
        || q.catatan.chars().count() > 1000
        || (q.platform != "android" && q.tanda_tangan.trim().is_empty())
        || q.tanda_tangan.len() > 2000
    {
        return Err(DATA_TIDAK_VALID);
    }
    // Nama untuk tampilan: segmen terakhir URL bila aman.
    let ujung = url
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .rsplit('/')
        .next()
        .unwrap_or("");
    let nama = if nama_aman(ujung) { ujung } else { "tautan" };
    let lama: Option<(String, String)> = sqlx::query_as(
        "SELECT nama_berkas, url_luar FROM rilis_aplikasi WHERE versi = $1 AND platform = $2",
    )
    .bind(&versi)
    .bind(&q.platform)
    .fetch_optional(&s.db)
    .await?;
    let mut tx = s.db.begin().await?;
    let (id,): (i64,) = sqlx::query_as(
        "INSERT INTO rilis_aplikasi (versi, platform, nama_berkas, ukuran, sha256, tanda_tangan, catatan, url_luar)
         VALUES ($1, $2, $3, 0, '', $4, $5, $6)
         ON CONFLICT (versi, platform) DO UPDATE SET nama_berkas = EXCLUDED.nama_berkas, ukuran = 0, sha256 = '',
           tanda_tangan = EXCLUDED.tanda_tangan, catatan = EXCLUDED.catatan, url_luar = EXCLUDED.url_luar, dibuat = now()
         RETURNING id",
    )
    .bind(&versi)
    .bind(&q.platform)
    .bind(nama)
    .bind(q.tanda_tangan.trim())
    .bind(q.catatan.trim())
    .bind(&url)
    .fetch_one(&mut *tx)
    .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "pembaruan.tautan",
        None,
        json!({ "versi": versi, "platform": q.platform, "url": url }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    // Rilis yang sama sebelumnya berupa berkas: hapus berkasnya dari disk.
    if let Some((nama_lama, url_lama)) = lama {
        if url_lama.is_empty() {
            let _ = tokio::fs::remove_file(
                folder().join(format!("{versi}-{}-{nama_lama}", q.platform)),
            )
            .await;
        }
    }
    Ok(ok(json!({ "id": id })))
}

async fn daftar(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let baris: Vec<(i64, String, String, String, i64, String, String, String, String)> = sqlx::query_as(
        "SELECT id, versi, platform, nama_berkas, ukuran, sha256, catatan, dibuat::text, url_luar FROM rilis_aplikasi ORDER BY dibuat DESC",
    )
    .fetch_all(&s.db)
    .await?;
    let mut rilis: Vec<_> = baris.into_iter().collect();
    rilis.sort_by(|a, b| {
        parse_versi(&b.1)
            .cmp(&parse_versi(&a.1))
            .then(b.7.cmp(&a.7))
    });
    Ok(ok(rilis
        .into_iter()
        .map(|(id, versi, platform, nama, ukuran, sha, catatan, dibuat, luar)| {
            let url = if luar.is_empty() { format!("/api/v1/pembaruan/berkas/{id}/{nama}") } else { luar.clone() };
            json!({ "id": id, "versi": versi, "platform": platform, "nama": nama, "ukuran": ukuran,
                    "sha256": sha, "catatan": catatan, "dibuat": dibuat, "luar": !luar.is_empty(), "url": url })
        })
        .collect::<Vec<_>>()))
}

async fn hapus(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    let mut tx = s.db.begin().await?;
    let baris: Option<(String, String, String)> = sqlx::query_as(
        "DELETE FROM rilis_aplikasi WHERE id = $1 RETURNING versi, platform, nama_berkas",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (versi, platform, nama) = baris.ok_or(TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "pembaruan.hapus",
        None,
        json!({ "versi": versi, "platform": platform }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    let _ = tokio::fs::remove_file(folder().join(format!("{versi}-{platform}-{nama}"))).await;
    Ok(ok(json!({ "dihapus": true })))
}

/// Alamat publik server untuk tautan unduhan: `PUBLIC_URL`, atau dari header Host bila belum diisi.
fn alamat_dasar(h: &HeaderMap) -> String {
    if let Ok(u) = std::env::var("PUBLIC_URL") {
        return u.trim_end_matches('/').to_string();
    }
    let host = h
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost");
    let skema = h
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("http");
    format!("{skema}://{host}")
}

/// Cek versi, format "dynamic update server" Tauri: 200 + JSON bila ada versi lebih baru, 204 bila tidak.
/// Android tidak punya arsitektur di kuncinya; arsitektur yang dikirim diabaikan.
async fn cek(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path((target, arch, sekarang)): Path<(String, String, String)>,
) -> Result<Response, ApiError> {
    let platform = if target == "android" {
        target
    } else {
        format!("{target}-{arch}")
    };
    // `0.7.17-beta.1` dan sejenisnya: bandingkan bagian angkanya saja.
    let dasar = sekarang.split(['-', '+']).next().unwrap_or("");
    let skrg = parse_versi(dasar).ok_or(PERMINTAAN_SALAH)?;
    if !PLATFORM.contains(&platform.as_str()) {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let baris: Vec<(i64, String, String, String, String, String, String, String)> = sqlx::query_as(
        "SELECT id, versi, nama_berkas, sha256, tanda_tangan, catatan, to_char(dibuat AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'), url_luar
         FROM rilis_aplikasi WHERE platform = $1",
    )
    .bind(&platform)
    .fetch_all(&s.db)
    .await?;
    let terbaru = baris
        .into_iter()
        .filter_map(|r| parse_versi(&r.1).map(|v| (v, r)))
        .max_by_key(|(v, _)| *v);
    let Some((v, (id, versi, nama, sha, ttd, catatan, tgl, luar))) = terbaru else {
        return Ok(StatusCode::NO_CONTENT.into_response());
    };
    if v <= skrg {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let url = if luar.is_empty() {
        format!(
            "{}/api/v1/pembaruan/berkas/{id}/{nama}",
            alamat_dasar(&headers)
        )
    } else {
        luar
    };
    Ok(Json(
        json!({ "version": versi, "notes": catatan, "pub_date": tgl, "url": url,
                    "signature": ttd, "sha256": sha }),
    )
    .into_response())
}

/// Unduh installer (publik). Dibaca bertahap supaya berkas besar tidak masuk memori.
async fn unduh(
    State(s): State<AppState>,
    Path((id, nama)): Path<(i64, String)>,
) -> Result<Response, ApiError> {
    let baris: Option<(String, String, String, i64, String)> = sqlx::query_as(
        "SELECT versi, platform, nama_berkas, ukuran, url_luar FROM rilis_aplikasi WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?;
    let (versi, platform, nama_db, ukuran, luar) = baris.ok_or(TIDAK_DITEMUKAN)?;
    if nama != nama_db {
        return Err(TIDAK_DITEMUKAN);
    }
    if !luar.is_empty() {
        return Ok(axum::response::Redirect::to(&luar).into_response());
    }
    let berkas = tokio::fs::File::open(folder().join(format!("{versi}-{platform}-{nama_db}")))
        .await
        .map_err(|_| TIDAK_DITEMUKAN)?;
    let aliran = futures_util::stream::unfold(berkas, |mut f| async move {
        let mut buf = vec![0u8; 64 * 1024];
        match f.read(&mut buf).await {
            Ok(0) | Err(_) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok::<_, std::io::Error>(buf), f))
            }
        }
    });
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (header::CONTENT_LENGTH, ukuran.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{nama_db}\""),
            ),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".into()),
        ],
        Body::from_stream(aliran),
    )
        .into_response())
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/admin/pembaruan",
            get(daftar)
                .post(unggah)
                .layer(DefaultBodyLimit::max(MAKS_BERKAS + 1024)),
        )
        .route("/admin/pembaruan/tautan", axum::routing::post(tautan))
        .route("/admin/pembaruan/{id}", delete(hapus))
        .route("/pembaruan/{target}/{arch}/{versi}", get(cek))
        .route("/pembaruan/berkas/{id}/{nama}", get(unduh))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tes_util::{app_tes, buat_user, kirim_ke, kirim_mentah, masuk};
    use http_body_util::BodyExt;
    use sqlx::PgPool;
    use tower::ServiceExt;

    #[test]
    fn versi_dan_nama() {
        assert_eq!(parse_versi("0.7.17"), Some((0, 7, 17)));
        assert!(parse_versi("0.7").is_none() && parse_versi("0.7.17-beta.1").is_none());
        assert!(parse_versi("0.10.0") > parse_versi("0.9.9"));
        assert!(
            nama_aman("UsahaKu_0.7.17_amd64.AppImage")
                && !nama_aman("../x")
                && !nama_aman(".rahasia")
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn unggah_cek_unduh_hapus(db: PgPool) {
        std::env::set_var(
            "PEMBARUAN_DIR",
            std::env::temp_dir().join("usaha-pusat-tes-pembaruan"),
        );
        buat_user(&db, "admin@x.id", "superadmin").await;
        buat_user(&db, "p@x.id", "owner").await;
        let admin = masuk(&db, "admin@x.id").await;
        let owner = masuk(&db, "p@x.id").await;
        let app = app_tes(&db);
        let unggah = |cookie: Option<&str>, query: &str, isi: &[u8]| {
            let app = app.clone();
            let url = format!("/api/v1/admin/pembaruan?{query}");
            let hdr = cookie
                .map(|c| vec![("cookie".to_string(), format!("sesi={c}"))])
                .unwrap_or_default();
            let isi = isi.to_vec();
            async move { kirim_mentah(app, "POST", &url, isi, hdr).await }
        };
        let q = |v: &str, p: &str| {
            format!("versi={v}&platform={p}&nama=UsahaKu-{v}.bin&tanda_tangan=SIG{v}&catatan=Catatan+{v}")
        };
        // Hanya superadmin; data harus valid.
        assert_eq!(
            unggah(None, &q("0.7.17", "linux-x86_64"), b"x").await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            unggah(Some(&owner), &q("0.7.17", "linux-x86_64"), b"x")
                .await
                .0,
            StatusCode::FORBIDDEN
        );
        for buruk in [
            q("0.7", "linux-x86_64"),
            q("0.7.17", "amiga"),
            "versi=0.7.17&platform=linux-x86_64&nama=a.bin".to_string(),
            "versi=0.7.17&platform=android&nama=..%2Fx".to_string(),
        ] {
            assert_eq!(
                unggah(Some(&admin), &buruk, b"x").await.0,
                StatusCode::UNPROCESSABLE_ENTITY,
                "{buruk}"
            );
        }
        assert_eq!(
            unggah(Some(&admin), &q("0.7.17", "linux-x86_64"), b"")
                .await
                .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        // Unggah sungguhan: Linux 0.7.17 dan 0.7.18, Android tanpa tanda tangan.
        assert_eq!(
            unggah(Some(&admin), &q("0.7.17", "linux-x86_64"), b"lama")
                .await
                .0,
            StatusCode::OK
        );
        let (st, _, b) = unggah(Some(&admin), &q("0.7.18", "linux-x86_64"), b"isi-baru").await;
        assert_eq!(st, StatusCode::OK);
        let id = b["data"]["id"].as_i64().unwrap();
        assert_eq!(
            unggah(
                Some(&admin),
                "versi=0.7.18&platform=android&nama=a.apk",
                b"apk"
            )
            .await
            .0,
            StatusCode::OK
        );
        // Cek (publik): 0.7.17 → ada 0.7.18; 0.7.18 → terbaru (204); platform kosong → 204; beta dibandingkan angkanya.
        let cek = |p: &str| {
            let (app, url) = (app.clone(), format!("/api/v1/pembaruan/{p}"));
            async move { kirim_ke(app, "GET", &url, json!({}), None).await }
        };
        let (st, _, b) = cek("linux/x86_64/0.7.17").await;
        assert_eq!(
            (
                st,
                b["version"].as_str(),
                b["signature"].as_str(),
                b["notes"].as_str()
            ),
            (
                StatusCode::OK,
                Some("0.7.18"),
                Some("SIG0.7.18"),
                Some("Catatan 0.7.18")
            )
        );
        assert!(b["url"]
            .as_str()
            .unwrap()
            .ends_with(&format!("/api/v1/pembaruan/berkas/{id}/UsahaKu-0.7.18.bin")));
        assert_eq!(cek("linux/x86_64/0.7.18").await.0, StatusCode::NO_CONTENT);
        assert_eq!(cek("linux/x86_64/0.7.17-beta.2").await.0, StatusCode::OK);
        assert_eq!(cek("windows/x86_64/0.1.0").await.0, StatusCode::NO_CONTENT);
        assert_eq!(
            versi_dari(cek("android/aarch64/0.7.17").await),
            Some("0.7.18".into())
        );
        assert_eq!(cek("linux/x86_64/abc").await.0, StatusCode::BAD_REQUEST);
        // Unduh: isi utuh; nama salah ditolak.
        let res = app
            .clone()
            .oneshot(
                axum::http::Request::get(format!(
                    "/api/v1/pembaruan/berkas/{id}/UsahaKu-0.7.18.bin"
                ))
                .body(Body::empty())
                .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            &res.into_body().collect().await.unwrap().to_bytes()[..],
            b"isi-baru"
        );
        assert_eq!(
            cek(&format!("berkas/{id}/lain.bin")).await.0,
            StatusCode::NOT_FOUND
        );
        // Daftar (superadmin) dan hapus.
        assert_eq!(
            kirim_ke(
                app.clone(),
                "GET",
                "/api/v1/admin/pembaruan",
                json!({}),
                Some(&owner)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        let (_, _, l) = kirim_ke(
            app.clone(),
            "GET",
            "/api/v1/admin/pembaruan",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(l["data"].as_array().unwrap().len(), 3);
        assert_eq!(l["data"][0]["versi"], "0.7.18");
        assert_eq!(
            kirim_ke(
                app.clone(),
                "DELETE",
                &format!("/api/v1/admin/pembaruan/{id}"),
                json!({}),
                Some(&admin)
            )
            .await
            .0,
            StatusCode::OK
        );
        assert_eq!(
            versi_dari(cek("linux/x86_64/0.7.16").await),
            Some("0.7.17".into())
        );
        assert_eq!(
            kirim_ke(
                app,
                "DELETE",
                &format!("/api/v1/admin/pembaruan/{id}"),
                json!({}),
                Some(&admin)
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn rilis_lewat_tautan(db: PgPool) {
        buat_user(&db, "admin@x.id", "superadmin").await;
        buat_user(&db, "p@x.id", "owner").await;
        let (admin, owner) = (masuk(&db, "admin@x.id").await, masuk(&db, "p@x.id").await);
        let app = app_tes(&db);
        let url = "https://gitlab.com/x/-/releases/v0.8.0/UsahaKu_0.8.0.AppImage";
        let daftar = |c: &str, isi: Value| {
            let (app, c) = (app.clone(), c.to_string());
            async move { kirim_ke(app, "POST", "/api/v1/admin/pembaruan/tautan", isi, Some(&c)).await }
        };
        let isi = json!({ "versi": "0.8.0", "platform": "linux-x86_64", "url": url, "tanda_tangan": "SIG" });
        assert_eq!(daftar(&owner, isi.clone()).await.0, StatusCode::FORBIDDEN);
        for buruk in [
            json!({ "versi": "0.8.0", "platform": "linux-x86_64", "url": "http://x/a", "tanda_tangan": "S" }),
            json!({ "versi": "0.8.0", "platform": "linux-x86_64", "url": url }),
            json!({ "versi": "0.8", "platform": "linux-x86_64", "url": url, "tanda_tangan": "S" }),
        ] {
            assert_eq!(
                daftar(&admin, buruk).await.0,
                StatusCode::UNPROCESSABLE_ENTITY
            );
        }
        let (st, _, b) = daftar(&admin, isi).await;
        assert_eq!(st, StatusCode::OK);
        let id = b["data"]["id"].as_i64().unwrap();
        // Cek versi mengirim URL luar apa adanya, tanda tangan dari server.
        let (st, _, b) = kirim_ke(
            app.clone(),
            "GET",
            "/api/v1/pembaruan/linux/x86_64/0.7.0",
            json!({}),
            None,
        )
        .await;
        assert_eq!(
            (st, b["url"].as_str(), b["signature"].as_str()),
            (StatusCode::OK, Some(url), Some("SIG"))
        );
        // Unduhan lewat server dialihkan.
        let (st, h, _) = kirim_ke(
            app.clone(),
            "GET",
            &format!("/api/v1/pembaruan/berkas/{id}/UsahaKu_0.8.0.AppImage"),
            json!({}),
            None,
        )
        .await;
        assert!(st.is_redirection());
        assert_eq!(h[header::LOCATION], url);
        let (_, _, l) = kirim_ke(
            app,
            "GET",
            "/api/v1/admin/pembaruan",
            json!({}),
            Some(&admin),
        )
        .await;
        assert_eq!(
            (l["data"][0]["luar"].as_bool(), l["data"][0]["url"].as_str()),
            (Some(true), Some(url))
        );
    }

    fn versi_dari(r: (StatusCode, axum::http::HeaderMap, Value)) -> Option<String> {
        r.2["version"].as_str().map(String::from)
    }
}
