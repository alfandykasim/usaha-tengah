//! Foto produk dari penyimpanan gambar milik kantor (#160). Desktop UsahaKu sudah menyinkronkan gambar ke S3/WebDAV
//! pilihan pemilik (usahaku#232: `produk/indeks.json` = id → sidik, objek `produk/<id>-<sidik>.img` berisi data URL).
//! Center tidak menyimpan atau menerima gambar: klien mengirim pengaturan penyimpanannya (disarankan kunci BACA SAJA),
//! Center menyimpannya terenkripsi per kantor lalu membaca objeknya saat web meminta thumbnail. Kontrak: docs/api/media.md.
use std::{net::IpAddr, time::Duration};

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, put},
    Json, Router,
};
use base64::Engine;
use ring::hmac;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    api::{ok, ApiError, DATA_TIDAK_VALID, PERMINTAAN_SALAH},
    kredensial::OfficeAccess,
    laporan::{pastikan_kantor, TenantSesi},
    AppState,
};

const TIDAK_ADA: ApiError = ApiError::new(StatusCode::NOT_FOUND, "GAMBAR_TIDAK_ADA", "Gambar tidak ada.");
const PENYIMPANAN_GALAT: ApiError = ApiError::new(
    StatusCode::BAD_GATEWAY,
    "PENYIMPANAN_GALAT",
    "Penyimpanan gambar kantor tidak dapat dibaca. Periksa pengaturan penyimpanan di aplikasi UsahaKu.",
);
const KUNCI_BELUM: ApiError = ApiError::new(
    StatusCode::SERVICE_UNAVAILABLE,
    "SINKRON_BELUM_DIAKTIFKAN",
    "Atur KUNCI_ENKRIPSI_SINKRON di server sebelum memakai penyimpanan gambar.",
);
const JENIS_TIDAK_DIDUKUNG: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "PENYIMPANAN_TIDAK_DIDUKUNG",
    "Hanya penyimpanan S3 dan WebDAV yang bisa dibaca Center; folder lokal tidak bisa.",
);
const ALAMAT_DITOLAK: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "ALAMAT_PENYIMPANAN_DITOLAK",
    "Alamat penyimpanan harus https dan mengarah ke server publik.",
);

const MAKS_INDEKS: usize = 2_000_000;
const MAKS_OBJEK: usize = 400_000;
const WAKTU: Duration = Duration::from_secs(10);

/// Pengaturan yang dikirim klien; bidang sama dengan `MediaConfig` di UsahaKu. Kunci akses sebaiknya khusus baca.
#[derive(Debug, Default, Clone, Deserialize, serde::Serialize)]
#[serde(default)]
struct Pengaturan {
    kind: String,
    endpoint: String,
    region: String,
    bucket: String,
    access_key: String,
    secret_key: String,
    path_style: bool,
    url: String,
    user: String,
    password: String,
    prefix: String,
}

impl Pengaturan {
    fn periksa(&self) -> Result<(), ApiError> {
        let isi = |v: &str| !v.trim().is_empty() && v.len() <= 500;
        let sah = match self.kind.as_str() {
            "s3" => {
                isi(&self.bucket) && isi(&self.access_key) && isi(&self.secret_key) && (isi(&self.endpoint) || isi(&self.region))
            }
            "webdav" => isi(&self.url),
            _ => false,
        };
        if sah && self.prefix.len() <= 200 && !self.prefix.split('/').any(|b| b == "..") {
            Ok(())
        } else {
            Err(DATA_TIDAK_VALID)
        }
    }
}

/// Alamat publik saja: Center tidak boleh dipakai untuk menjangkau jaringan dalam (SSRF).
fn ip_publik(ip: IpAddr) -> bool {
    if cfg!(test) && ip.is_loopback() {
        return true;
    }
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            !(v.is_private() || v.is_loopback() || v.is_link_local() || v.is_unspecified() || v.is_broadcast() || v.is_multicast()
                || (o[0] == 100 && (64..128).contains(&o[1])) // CGNAT 100.64.0.0/10
                || o[0] == 0)
        }
        IpAddr::V6(v) => match v.to_ipv4_mapped() {
            Some(m) => ip_publik(IpAddr::V4(m)),
            None => !(v.is_loopback() || v.is_unspecified() || v.is_multicast() || (v.segments()[0] & 0xfe00) == 0xfc00 || (v.segments()[0] & 0xffc0) == 0xfe80),
        },
    }
}

#[allow(deprecated)] // default_provider ring tanpa post-quantum cukup untuk membaca penyimpanan
/// Periksa alamat dan kembalikan klien HTTP yang terkunci ke IP yang sudah diperiksa (tanpa redirect).
async fn klien_aman(alamat: &str) -> Result<(reqwest::Client, reqwest::Url), ApiError> {
    let url = reqwest::Url::parse(alamat.trim()).map_err(|_| ALAMAT_DITOLAK)?;
    if !(url.scheme() == "https" || (cfg!(test) && url.scheme() == "http")) || !url.username().is_empty() {
        return Err(ALAMAT_DITOLAK);
    }
    let host = url.host_str().ok_or(ALAMAT_DITOLAK)?.to_string();
    let port = url.port_or_known_default().ok_or(ALAMAT_DITOLAK)?;
    let dipilih = tokio::net::lookup_host((host.as_str(), port))
        .await
        .map_err(|_| PENYIMPANAN_GALAT)?
        .collect::<Vec<_>>();
    if dipilih.is_empty() || !dipilih.iter().all(|a| ip_publik(a.ip())) {
        return Err(ALAMAT_DITOLAK);
    }
    // Penyedia kripto rustls (ring); sekali per proses, galat "sudah terpasang" tidak masalah.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let klien = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(WAKTU)
        .resolve(&host, dipilih[0])
        .build()
        .map_err(|_| PENYIMPANAN_GALAT)?;
    Ok((klien, url))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn hmac_sha256(kunci: &[u8], data: &str) -> Vec<u8> {
    hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, kunci), data.as_bytes()).as_ref().to_vec()
}

/// Encode tiap segmen jalur (RFC 3986); `/` dipertahankan.
fn encode_jalur(jalur: &str) -> String {
    jalur
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn tanggal_amz() -> String {
    let t = time::OffsetDateTime::now_utc();
    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second()
    )
}

/// AWS Signature V4 untuk GET tanpa query/badan (sama dengan penanda tangan di UsahaKu).
fn tanda_tangan_get(jalur: &str, host: &str, region: &str, akses: &str, rahasia: &str, tanggal: &str) -> String {
    const KOSONG: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let kanonik = format!(
        "GET\n{jalur}\n\nhost:{host}\nx-amz-content-sha256:{KOSONG}\nx-amz-date:{tanggal}\n\nhost;x-amz-content-sha256;x-amz-date\n{KOSONG}"
    );
    let hari = &tanggal[..8];
    let lingkup = format!("{hari}/{region}/s3/aws4_request");
    let sts = format!("AWS4-HMAC-SHA256\n{tanggal}\n{lingkup}\n{}", hex(&Sha256::digest(kanonik.as_bytes())));
    let k = hmac_sha256(&hmac_sha256(&hmac_sha256(&hmac_sha256(format!("AWS4{rahasia}").as_bytes(), hari), region), "s3"), "aws4_request");
    format!(
        "AWS4-HMAC-SHA256 Credential={akses}/{lingkup}, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature={}",
        hex(&hmac_sha256(&k, &sts))
    )
}

fn kunci_objek(awalan: &str, nama: &str) -> String {
    let p = awalan.trim_matches('/');
    if p.is_empty() {
        nama.to_string()
    } else {
        format!("{p}/{nama}")
    }
}

/// Baca satu objek; `None` bila tidak ada. Galat jaringan/izin → `PENYIMPANAN_GALAT` (tanpa membocorkan kredensial).
async fn ambil_objek(p: &Pengaturan, kunci: &str, maks: usize) -> Result<Option<Vec<u8>>, ApiError> {
    let (klien, minta) = match p.kind.as_str() {
        "s3" => {
            let ep = p.endpoint.trim().trim_end_matches('/');
            let (skema, host) = if ep.is_empty() {
                ("https".to_string(), format!("s3.{}.amazonaws.com", p.region.trim()))
            } else {
                let (s, h) = ep.split_once("://").unwrap_or(("https", ep));
                (s.to_string(), h.to_string())
            };
            let enc = encode_jalur(kunci);
            let (host, jalur) = if p.path_style {
                (host, format!("/{}/{enc}", p.bucket.trim()))
            } else {
                (format!("{}.{host}", p.bucket.trim()), format!("/{enc}"))
            };
            let (klien, url) = klien_aman(&format!("{skema}://{host}{jalur}")).await?;
            let tanggal = tanggal_amz();
            let region = if p.region.trim().is_empty() { "auto" } else { p.region.trim() };
            let hostbaris = match url.port() {
                Some(port) => format!("{}:{port}", url.host_str().unwrap_or_default()),
                None => url.host_str().unwrap_or_default().to_string(),
            };
            let auth = tanda_tangan_get(&jalur, &hostbaris, region, p.access_key.trim(), p.secret_key.trim(), &tanggal);
            let r = klien
                .get(url)
                .header("x-amz-date", tanggal)
                .header("x-amz-content-sha256", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
                .header(header::AUTHORIZATION, auth);
            (klien, r)
        }
        "webdav" => {
            let dasar = p.url.trim().trim_end_matches('/');
            let (klien, url) = klien_aman(&format!("{dasar}/{}", encode_jalur(kunci))).await?;
            let r = klien.get(url).basic_auth(p.user.trim(), Some(p.password.as_str()));
            (klien, r)
        }
        _ => return Err(JENIS_TIDAK_DIDUKUNG),
    };
    let _ = klien;
    let mut resp = minta.send().await.map_err(|_| PENYIMPANAN_GALAT)?;
    match resp.status().as_u16() {
        200 => {}
        404 => return Ok(None),
        _ => return Err(PENYIMPANAN_GALAT),
    }
    if resp.content_length().is_some_and(|n| n as usize > maks) {
        return Err(PENYIMPANAN_GALAT);
    }
    let mut isi = Vec::new();
    while let Some(bagian) = resp.chunk().await.map_err(|_| PENYIMPANAN_GALAT)? {
        isi.extend_from_slice(&bagian);
        if isi.len() > maks {
            return Err(PENYIMPANAN_GALAT);
        }
    }
    Ok(Some(isi))
}

fn id_aman(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

fn sidik_sah(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|c| c.is_ascii_hexdigit())
}

fn kunci_enkripsi(s: &AppState) -> Result<&crate::kredensial::SinkronKey, ApiError> {
    s.sinkron_key.as_deref().ok_or(KUNCI_BELUM)
}

async fn simpan_pengaturan(s: &AppState, kantor: Uuid, p: Pengaturan) -> Result<(), ApiError> {
    if p.kind.is_empty() {
        sqlx::query("DELETE FROM penyimpanan_gambar WHERE kantor_id = $1").bind(kantor).execute(&s.db).await?;
        return Ok(());
    }
    if p.kind == "folder" {
        return Err(JENIS_TIDAK_DIDUKUNG);
    }
    p.periksa()?;
    let alamat = if p.kind == "s3" {
        if p.endpoint.trim().is_empty() { format!("https://s3.{}.amazonaws.com", p.region.trim()) } else { p.endpoint.clone() }
    } else {
        p.url.clone()
    };
    klien_aman(&alamat).await?; // tolak alamat dalam sejak disimpan, bukan baru saat dibaca
    let isi = kunci_enkripsi(s)?.seal(kantor.as_bytes(), serde_json::to_vec(&p).map_err(|_| PERMINTAAN_SALAH)?)?;
    sqlx::query(
        "INSERT INTO penyimpanan_gambar (kantor_id, isi) VALUES ($1, $2)
         ON CONFLICT (kantor_id) DO UPDATE SET isi = EXCLUDED.isi, diperbarui = now()",
    )
    .bind(kantor)
    .bind(isi)
    .execute(&s.db)
    .await?;
    Ok(())
}

/// Klien mengirim (atau menghapus, `kind` kosong) pengaturan penyimpanan gambar kantornya.
async fn simpan(State(s): State<AppState>, akses: OfficeAccess, Json(p): Json<Pengaturan>) -> Result<Json<Value>, ApiError> {
    let aktif = !p.kind.is_empty();
    simpan_pengaturan(&s, akses.kantor_id, p).await?;
    Ok(ok(json!({ "tersimpan": aktif })))
}

async fn muat_pengaturan(s: &AppState, kantor: Uuid) -> Result<Option<Pengaturan>, ApiError> {
    let isi: Option<Vec<u8>> = sqlx::query_scalar("SELECT isi FROM penyimpanan_gambar WHERE kantor_id = $1")
        .bind(kantor)
        .fetch_optional(&s.db)
        .await?;
    let Some(isi) = isi else { return Ok(None) };
    let jelas = kunci_enkripsi(s)?.decrypt(kantor.as_bytes(), &isi)?;
    Ok(serde_json::from_slice(&jelas).ok())
}

#[derive(Deserialize)]
struct ParamGambar {
    kantor_id: Uuid,
}

/// Bytes + tipe dari data URL gambar (hanya png/jpeg/webp/gif; SVG ditolak).
fn dari_data_url(teks: &[u8]) -> Option<(&'static str, Vec<u8>)> {
    let t = std::str::from_utf8(teks).ok()?.trim();
    let sisa = t.strip_prefix("data:image/")?;
    let (jenis, b64) = sisa.split_once(";base64,")?;
    let mime = match jenis {
        "png" => "image/png",
        "jpeg" | "jpg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => return None,
    };
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).ok()?;
    (!bytes.is_empty()).then_some((mime, bytes))
}

type Q = Result<Query<ParamGambar>, axum::extract::rejection::QueryRejection>;

/// Foto produk satu barang. 404 bila kantor tanpa penyimpanan, barang tanpa foto, atau objek tidak sah.
async fn gambar_produk(s: State<AppState>, t: TenantSesi, id: Path<String>, q: Q, minta: HeaderMap) -> Result<Response, ApiError> {
    gambar(s, t, id, q, minta, "produk").await
}

/// Foto kendaraan parkir (`parkir/<karcis>-<masuk|keluar>`, #302). Penanda hapus di indeks bukan sidik sah, jadi dijawab 404.
async fn gambar_parkir(s: State<AppState>, t: TenantSesi, id: Path<String>, q: Q, minta: HeaderMap) -> Result<Response, ApiError> {
    gambar(s, t, id, q, minta, "parkir").await
}

async fn gambar(
    State(s): State<AppState>,
    TenantSesi(tenant): TenantSesi,
    Path(id): Path<String>,
    q: Q,
    minta: HeaderMap,
    dir: &str,
) -> Result<Response, ApiError> {
    let Query(p) = q.map_err(|_| PERMINTAAN_SALAH)?;
    pastikan_kantor(&s.db, &tenant, Some(p.kantor_id)).await?;
    if !id_aman(&id) {
        return Err(TIDAK_ADA);
    }
    let cfg = muat_pengaturan(&s, p.kantor_id).await?.ok_or(TIDAK_ADA)?;
    let indeks = ambil_objek(&cfg, &kunci_objek(&cfg.prefix, &format!("{dir}/indeks.json")), MAKS_INDEKS).await?.ok_or(TIDAK_ADA)?;
    let indeks: std::collections::HashMap<String, String> = serde_json::from_slice(&indeks).map_err(|_| TIDAK_ADA)?;
    let sidik = indeks.get(&id).filter(|x| sidik_sah(x)).ok_or(TIDAK_ADA)?;
    let etag = format!("\"{sidik}\"");
    if minta.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str()) {
        return Ok(StatusCode::NOT_MODIFIED.into_response());
    }
    let objek = ambil_objek(&cfg, &kunci_objek(&cfg.prefix, &format!("{dir}/{id}-{sidik}.img")), MAKS_OBJEK).await?.ok_or(TIDAK_ADA)?;
    let (mime, bytes) = dari_data_url(&objek).ok_or(TIDAK_ADA)?;
    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    h.insert(header::ETAG, HeaderValue::from_str(&etag).map_err(|_| TIDAK_ADA)?);
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=300"));
    h.insert(HeaderName::from_static("x-content-type-options"), HeaderValue::from_static("nosniff"));
    Ok((h, bytes).into_response())
}

pub fn routes_v2() -> Router<AppState> {
    Router::new().route("/sinkron/penyimpanan", put(simpan))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/laporan/gambar/produk/{id}", get(gambar_produk)).route("/laporan/gambar/parkir/{id}", get(gambar_parkir))
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, net::SocketAddr, sync::Arc};

    use axum::http::StatusCode;
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

    const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 1, 2, 3];

    /// Server WebDAV tiruan (GET + Basic `u:p`) dari peta jalur → isi.
    async fn dav_tiruan(berkas: HashMap<String, Vec<u8>>) -> SocketAddr {
        let berkas = Arc::new(berkas);
        let app = Router::new().fallback(move |h: HeaderMap, uri: axum::http::Uri| {
            let berkas = berkas.clone();
            async move {
                let auth = h.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).unwrap_or("");
                if auth != format!("Basic {}", base64::engine::general_purpose::STANDARD.encode("u:p")) {
                    return StatusCode::UNAUTHORIZED.into_response();
                }
                match berkas.get(uri.path()) {
                    Some(b) => b.clone().into_response(),
                    None => StatusCode::NOT_FOUND.into_response(),
                }
            }
        });
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let a = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        a
    }

    async fn tenant(db: &PgPool, email: &str, nama: &str) -> (Uuid, String) {
        let pemilik = buat_user(db, email, "owner").await;
        let t = buat_tenant(db, nama, pemilik).await;
        let k: Uuid = sqlx::query_scalar("INSERT INTO kantor (tenant_id, nama) VALUES ($1, $2) RETURNING id")
            .bind(t)
            .bind(format!("Kantor {nama}"))
            .fetch_one(db)
            .await
            .unwrap();
        (k, masuk(db, email).await)
    }

    fn aplikasi(db: &PgPool) -> (AppState, Router) {
        let mut st = AppState::baru(db.clone(), false);
        st.sinkron_key = Some(Arc::new(crate::kredensial::SinkronKey::parse(&"ab".repeat(32)).unwrap()));
        (st.clone(), crate::app(st, "/tidak-ada"))
    }

    fn url_data(isi: &[u8]) -> Vec<u8> {
        format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(isi)).into_bytes()
    }

    #[test]
    fn alamat_dalam_ditolak_dan_publik_diterima() {
        for ip in ["10.0.0.1", "192.168.1.5", "172.16.0.1", "169.254.169.254", "0.0.0.0", "100.64.0.1", "::1", "fd00::1", "fe80::1", "::ffff:10.0.0.1"] {
            assert!(!ip_publik(ip.parse().unwrap()) || ip == "::1", "{ip}");
        }
        assert!(ip_publik("8.8.8.8".parse().unwrap()));
        assert!(ip_publik("2606:4700:4700::1111".parse().unwrap()));
    }

    #[test]
    fn jalur_dan_tanda_tangan_s3() {
        assert_eq!(encode_jalur("/toko a/produk/p 1.img"), "/toko%20a/produk/p%201.img");
        assert_eq!(kunci_objek("/toko/", "produk/x.img"), "toko/produk/x.img");
        assert_eq!(kunci_objek("", "produk/x.img"), "produk/x.img");
        let a = tanda_tangan_get("/b/k", "h.id", "auto", "AK", "SK", "20260101T000000Z");
        assert!(a.starts_with("AWS4-HMAC-SHA256 Credential=AK/20260101/auto/s3/aws4_request, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature="));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn foto_produk_dibaca_dari_webdav_kantor_dan_terisolasi(db: PgPool) {
        let (ka, cookie_a) = tenant(&db, "a@x.id", "A").await;
        let (_, cookie_b) = tenant(&db, "b@x.id", "B").await;
        let sidik = "0123456789abcdef";
        let dav = dav_tiruan(HashMap::from([
            ("/dav/toko/produk/indeks.json".to_string(), format!(r#"{{"p1":"{sidik}","p2":"zzzz","p3":"{sidik}"}}"#).into_bytes()),
            (format!("/dav/toko/produk/p1-{sidik}.img"), url_data(PNG)),
            (format!("/dav/toko/produk/p3-{sidik}.img"), b"<svg onload=alert(1)>".to_vec()),
        ]))
        .await;
        let (st, app) = aplikasi(&db);
        simpan_pengaturan(
            &st,
            ka,
            Pengaturan { kind: "webdav".into(), url: format!("http://{dav}/dav"), user: "u".into(), password: "p".into(), prefix: "toko".into(), ..Default::default() },
        )
        .await
        .unwrap();

        let (s, h, _) = kirim_mentah(app.clone(), "GET", &format!("/api/v1/laporan/gambar/produk/p1?kantor_id={ka}"), vec![], vec![("cookie".into(), format!("sesi={cookie_a}"))]).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(h[header::CONTENT_TYPE], "image/png");
        assert_eq!(h[header::ETAG], format!("\"{sidik}\""));
        assert_eq!(h["x-content-type-options"], "nosniff");

        // Sidik cocok dengan ETag → 304 tanpa membaca objek.
        let (s, _, _) = kirim_mentah(app.clone(), "GET", &format!("/api/v1/laporan/gambar/produk/p1?kantor_id={ka}"), vec![], vec![("cookie".into(), format!("sesi={cookie_a}")), ("if-none-match".into(), format!("\"{sidik}\""))]).await;
        assert_eq!(s, StatusCode::NOT_MODIFIED);

        for (id, mau) in [("p2", StatusCode::NOT_FOUND), ("p3", StatusCode::NOT_FOUND), ("tidak-ada", StatusCode::NOT_FOUND), ("..%2Fx", StatusCode::NOT_FOUND)] {
            let (s, _, _) = kirim_mentah(app.clone(), "GET", &format!("/api/v1/laporan/gambar/produk/{id}?kantor_id={ka}"), vec![], vec![("cookie".into(), format!("sesi={cookie_a}"))]).await;
            assert_eq!(s, mau, "{id}: sidik rusak, isi bukan gambar, id tak dikenal, atau id tak aman");
        }

        // Tenant lain tidak bisa membaca kantor A.
        let (s, _, _) = kirim_mentah(app.clone(), "GET", &format!("/api/v1/laporan/gambar/produk/p1?kantor_id={ka}"), vec![], vec![("cookie".into(), format!("sesi={cookie_b}"))]).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
        // Tanpa sesi ditolak.
        let (s, _, _) = kirim_mentah(app.clone(), "GET", &format!("/api/v1/laporan/gambar/produk/p1?kantor_id={ka}"), vec![], vec![]).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);

        // Kunci akses tersimpan terenkripsi, bukan teks biasa.
        let isi: Vec<u8> = sqlx::query_scalar("SELECT isi FROM penyimpanan_gambar WHERE kantor_id = $1").bind(ka).fetch_one(&db).await.unwrap();
        assert!(!String::from_utf8_lossy(&isi).contains("\"p\"") && !isi.windows(8).any(|w| w == b"password"));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn pengaturan_tidak_sah_ditolak_dan_bisa_dihapus(db: PgPool) {
        let (ka, cookie) = tenant(&db, "a@x.id", "A").await;
        let (st, app) = aplikasi(&db);
        let coba = |p: Pengaturan| {
            let st = st.clone();
            async move { simpan_pengaturan(&st, ka, p).await }
        };
        assert_eq!(coba(Pengaturan { kind: "folder".into(), ..Default::default() }).await.unwrap_err().kode, "PENYIMPANAN_TIDAK_DIDUKUNG");
        assert!(coba(Pengaturan { kind: "webdav".into(), ..Default::default() }).await.is_err(), "alamat wajib");
        assert!(coba(Pengaturan { kind: "s3".into(), bucket: "b".into(), ..Default::default() }).await.is_err(), "kunci akses wajib");
        // Alamat jaringan dalam ditolak (di tes, loopback diizinkan; 10.x tidak).
        assert_eq!(coba(Pengaturan { kind: "webdav".into(), url: "http://10.0.0.5/dav".into(), ..Default::default() }).await.unwrap_err().kode, "ALAMAT_PENYIMPANAN_DITOLAK");
        assert_eq!(coba(Pengaturan { kind: "webdav".into(), url: "ftp://contoh.id/dav".into(), ..Default::default() }).await.unwrap_err().kode, "ALAMAT_PENYIMPANAN_DITOLAK");
        assert!(coba(Pengaturan { kind: "webdav".into(), url: "http://127.0.0.1:1/dav".into(), user: "u".into(), password: "p".into(), ..Default::default() }).await.is_ok());
        // Penyimpanan tidak terjangkau → 502, bukan membocorkan galat dalam.
        let (s, _, b) = kirim_mentah(app.clone(), "GET", &format!("/api/v1/laporan/gambar/produk/p1?kantor_id={ka}"), vec![], vec![("cookie".into(), format!("sesi={cookie}"))]).await;
        assert_eq!(s, StatusCode::BAD_GATEWAY);
        assert!(!b.to_string().contains("127.0.0.1"));
        // `kind` kosong menghapus.
        coba(Pengaturan::default()).await.unwrap();
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM penyimpanan_gambar").fetch_one(&db).await.unwrap();
        assert_eq!(n, 0);
    }

    /// Bukti tanda tangan SigV4 terhadap server S3 sungguhan. Jalankan manual:
    /// `S3_TES=http://localhost:19000 S3_AKSES=akses S3_RAHASIA=... cargo test s3_sungguhan -- --ignored`
    /// (bucket `foto` berisi `toko/produk/indeks.json` dan `toko/produk/p1-0123456789abcdef.img`).
    #[tokio::test]
    #[ignore = "butuh server S3 (lihat komentar)"]
    async fn s3_sungguhan() {
        let env = |k: &str| std::env::var(k).unwrap();
        let cfg = Pengaturan { kind: "s3".into(), endpoint: env("S3_TES"), region: "us-east-1".into(), bucket: "foto".into(), access_key: env("S3_AKSES"), secret_key: env("S3_RAHASIA"), path_style: true, prefix: "toko".into(), ..Default::default() };
        let indeks = ambil_objek(&cfg, &kunci_objek(&cfg.prefix, "produk/indeks.json"), MAKS_INDEKS).await.unwrap().unwrap();
        assert!(String::from_utf8_lossy(&indeks).contains("p1"));
        let objek = ambil_objek(&cfg, &kunci_objek(&cfg.prefix, "produk/p1-0123456789abcdef.img"), MAKS_OBJEK).await.unwrap().unwrap();
        assert_eq!(dari_data_url(&objek).unwrap().0, "image/png");
        assert!(ambil_objek(&cfg, "toko/produk/tidak-ada.img", MAKS_OBJEK).await.unwrap().is_none(), "objek hilang = None");
        let salah = Pengaturan { secret_key: "salah".into(), ..cfg.clone() };
        assert_eq!(ambil_objek(&salah, "toko/produk/indeks.json", MAKS_INDEKS).await.unwrap_err().kode, "PENYIMPANAN_GALAT", "kunci salah ditolak server");
    }
}
