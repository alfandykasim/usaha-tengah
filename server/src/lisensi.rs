//! Aktivasi perangkat dan token perangkat (P5). Kontrak: docs/api/lisensi.md.
use axum::{
    extract::{rejection::JsonRejection, FromRequestParts, State},
    http::{header, request::Parts, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use usahaku_protocol::{
    api::{kode, ActivationRequest, ActivationResponse, Lisensi, Platform, Ref, Slot},
    serial::parse_serial,
};
use uuid::Uuid;

use crate::{
    api::{ok, ApiError, DATA_TIDAK_VALID, PERMINTAAN_SALAH, SERIAL_TIDAK_VALID},
    audit::catat,
    auth::{sha256_hex, token_acak},
    batas::{KlienIp, JENDELA, MAKS_AKTIVASI_PER_MENIT},
    AppState,
};

const SERIAL_BELUM_TERDAFTAR: ApiError = ApiError::new(
    StatusCode::NOT_FOUND,
    kode::SERIAL_BELUM_TERDAFTAR,
    "Serial ini belum terdaftar. Hubungi penjual aplikasi.",
);
const SERIAL_DICABUT: ApiError = ApiError::new(
    StatusCode::FORBIDDEN,
    kode::SERIAL_DICABUT,
    "Serial ini sudah dicabut. Hubungi penjual aplikasi.",
);
const SERIAL_KEDALUWARSA: ApiError = ApiError::new(
    StatusCode::FORBIDDEN,
    kode::SERIAL_KEDALUWARSA,
    "Serial ini sudah kedaluwarsa.",
);
const SLOT_PENUH: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    kode::SLOT_PENUH,
    "Batas perangkat untuk serial ini sudah penuh.",
);
const KANTOR_BUKAN_MILIK_TENANT: ApiError = ApiError::new(
    StatusCode::FORBIDDEN,
    kode::KANTOR_BUKAN_MILIK_TENANT,
    "Kantor itu bukan milik pemilik serial ini.",
);
const TERLALU_SERING: ApiError = ApiError::new(
    StatusCode::TOO_MANY_REQUESTS,
    "TERLALU_SERING",
    "Terlalu banyak percobaan. Coba lagi beberapa menit lagi.",
);
const TOKEN_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNAUTHORIZED,
    "TOKEN_TIDAK_VALID",
    "Token perangkat tidak valid. Aktifkan ulang aplikasi.",
);

/// Perangkat yang dikenali dari `Authorization: Bearer <token>`; mencatat `terakhir_terlihat`.
pub struct Perangkat {
    pub id: Uuid,
    pub kantor_id: Uuid,
    status_serial: String,
    tenant_aktif: bool,
    kedaluwarsa: bool,
}

impl Perangkat {
    /// Sinkron hanya untuk serial yang aktif dan belum kedaluwarsa; status tetap bisa dibaca.
    pub fn pastikan_aktif(&self) -> Result<(), ApiError> {
        if self.status_serial != "aktif" || !self.tenant_aktif {
            Err(SERIAL_DICABUT)
        } else if self.kedaluwarsa {
            Err(SERIAL_KEDALUWARSA)
        } else {
            Ok(())
        }
    }
}

impl FromRequestParts<AppState> for Perangkat {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or(TOKEN_TIDAK_VALID)?;
        let baris: Option<(Uuid, Uuid, String, bool, bool)> = sqlx::query_as(
            "UPDATE perangkat p SET terakhir_terlihat = now()
             FROM serial_terdaftar s JOIN tenants t ON t.id = s.tenant_id
             WHERE s.id = p.serial_id AND p.token_hash = $1
             RETURNING p.id, p.kantor_id, s.status, t.aktif, COALESCE(s.berakhir < current_date, false)",
        )
        .bind(sha256_hex(token))
        .fetch_optional(&state.db)
        .await?;
        let (id, kantor_id, status_serial, tenant_aktif, kedaluwarsa) =
            baris.ok_or(TOKEN_TIDAK_VALID)?;
        Ok(Self {
            id,
            kantor_id,
            status_serial,
            tenant_aktif,
            kedaluwarsa,
        })
    }
}

fn nama_platform(p: Platform) -> &'static str {
    match p {
        Platform::Windows => "windows",
        Platform::Linux => "linux",
        Platform::Android => "android",
    }
}

fn batas(teks: &str, maks: usize) -> Option<&str> {
    let t = teks.trim();
    (!t.is_empty() && t.len() <= maks).then_some(t)
}

type BarisSerial = (Uuid, Uuid, String, bool, String, bool, String, i32);

async fn aktivasi(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    body: Result<Json<ActivationRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    if !s
        .laju
        .izinkan(&format!("aktivasi:{ip}"), MAKS_AKTIVASI_PER_MENIT, JENDELA)
    {
        return Err(TERLALU_SERING);
    }
    let Json(r) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let device_id = batas(&r.device_id, 100).ok_or(DATA_TIDAK_VALID)?;
    let nama_perangkat = batas(&r.nama_perangkat, 100).ok_or(DATA_TIDAK_VALID)?;
    let kantor_id = match r
        .kantor_id
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty())
    {
        Some(k) => Some(k.parse::<Uuid>().map_err(|_| DATA_TIDAK_VALID)?),
        None => None,
    };
    let kantor_nama = match r
        .kantor_nama
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
    {
        Some(n) => batas(n, 200).ok_or(DATA_TIDAK_VALID)?,
        None => "Kantor Utama",
    };
    let serial: String = r.serial.chars().filter(|c| !c.is_whitespace()).collect();
    parse_serial(&serial, &s.kunci_serial).map_err(|_| SERIAL_TIDAK_VALID)?;

    // Baris serial dikunci agar dua aktivasi bersamaan tidak sama-sama lolos batas perangkat.
    let mut tx = s.db.begin().await?;
    let serial_row: Option<BarisSerial> = sqlx::query_as(
        "SELECT s.id, t.id, t.nama, t.aktif, s.status, COALESCE(s.berakhir < current_date, false),
                COALESCE(s.berakhir::text, ''), s.maks_perangkat
         FROM serial_terdaftar s JOIN tenants t ON t.id = s.tenant_id
         WHERE s.hash_serial = $1 FOR UPDATE OF s",
    )
    .bind(sha256_hex(&serial))
    .fetch_optional(&mut *tx)
    .await?;
    let (serial_id, tenant_id, tenant_nama, tenant_aktif, status, kedaluwarsa, berakhir, maks) =
        serial_row.ok_or(SERIAL_BELUM_TERDAFTAR)?;
    if status != "aktif" || !tenant_aktif {
        return Err(SERIAL_DICABUT);
    }
    if kedaluwarsa {
        return Err(SERIAL_KEDALUWARSA);
    }

    let ada: Option<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, kantor_id FROM perangkat WHERE serial_id = $1 AND device_id = $2",
    )
    .bind(serial_id)
    .bind(device_id)
    .fetch_optional(&mut *tx)
    .await?;
    let terpakai: i64 = sqlx::query_scalar("SELECT count(*) FROM perangkat WHERE serial_id = $1")
        .bind(serial_id)
        .fetch_one(&mut *tx)
        .await?;
    if ada.is_none() && terpakai >= i64::from(maks) {
        return Err(SLOT_PENUH);
    }

    let kantor_pilihan = kantor_id.or(ada.map(|(_, k)| k));
    let (kantor_id, kantor_nama): (Uuid, String) = match kantor_pilihan {
        Some(k) => sqlx::query_as("SELECT id, nama FROM kantor WHERE id = $1 AND tenant_id = $2")
            .bind(k)
            .bind(tenant_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(KANTOR_BUKAN_MILIK_TENANT)?,
        None => {
            crate::paket::pastikan_slot_kantor(&mut tx, tenant_id).await?;
            // Nama kantor unik per tenant: perangkat baru dengan nama yang sudah ada diberi nomor ("Pusat (2)").
            let mut nama = kantor_nama.to_string();
            let mut n = 1;
            while sqlx::query_scalar::<_, i32>("SELECT 1 FROM kantor WHERE tenant_id = $1 AND lower(btrim(nama)) = lower(btrim($2))")
                .bind(tenant_id)
                .bind(&nama)
                .fetch_optional(&mut *tx)
                .await?
                .is_some()
            {
                n += 1;
                nama = format!("{kantor_nama} ({n})");
            }
            sqlx::query_as(
                "INSERT INTO kantor (tenant_id, nama) VALUES ($1, $2) RETURNING id, nama",
            )
            .bind(tenant_id)
            .bind(nama)
            .fetch_one(&mut *tx)
            .await?
        }
    };

    let token = token_acak();
    let hash = sha256_hex(&token);
    let platform = nama_platform(r.platform);
    match ada {
        // Perangkat yang sama minta token baru: token lama mati, slot tidak bertambah.
        Some((id, _)) => {
            sqlx::query("UPDATE perangkat SET kantor_id = $2, nama = $3, platform = $4, token_hash = $5, terakhir_terlihat = now() WHERE id = $1")
                .bind(id)
                .bind(kantor_id)
                .bind(nama_perangkat)
                .bind(platform)
                .bind(hash)
                .execute(&mut *tx)
                .await?;
        }
        None => {
            sqlx::query("INSERT INTO perangkat (serial_id, kantor_id, device_id, nama, platform, token_hash, terakhir_terlihat) VALUES ($1, $2, $3, $4, $5, $6, now())")
                .bind(serial_id)
                .bind(kantor_id)
                .bind(device_id)
                .bind(nama_perangkat)
                .bind(platform)
                .bind(hash)
                .execute(&mut *tx)
                .await?;
        }
    }
    let detail = json!({ "serial_id": serial_id, "tenant_id": tenant_id, "kantor_id": kantor_id, "platform": platform, "ulang": ada.is_some() });
    catat(
        &mut *tx,
        None,
        "perangkat.aktivasi",
        Some(device_id.to_string()),
        detail,
        &ip,
    )
    .await?;
    tx.commit().await?;

    let dipakai = if ada.is_some() {
        terpakai
    } else {
        terpakai + 1
    };
    let respons = ActivationResponse {
        token_perangkat: token,
        tenant: Ref {
            id: tenant_id.to_string(),
            nama: tenant_nama,
        },
        kantor: Ref {
            id: kantor_id.to_string(),
            nama: kantor_nama,
        },
        lisensi: Lisensi { berakhir },
        slot: Slot {
            dipakai: u32::try_from(dipakai).unwrap_or(u32::MAX),
            maks: u32::try_from(maks).unwrap_or(0),
        },
    };
    Ok((StatusCode::CREATED, ok(respons)))
}

type BarisStatus = (
    Uuid,
    String,
    Uuid,
    String,
    String,
    String,
    bool,
    bool,
    i32,
    i64,
);

async fn status(
    State(s): State<AppState>,
    Perangkat { id, .. }: Perangkat,
) -> Result<Json<Value>, ApiError> {
    let (
        tenant_id,
        tenant_nama,
        kantor_id,
        kantor_nama,
        berakhir,
        status,
        tenant_aktif,
        kedaluwarsa,
        maks,
        dipakai,
    ): BarisStatus = sqlx::query_as(
        "SELECT t.id, t.nama, k.id, k.nama, COALESCE(s.berakhir::text, ''), s.status, t.aktif,
                    COALESCE(s.berakhir < current_date, false), s.maks_perangkat,
                    (SELECT count(*) FROM perangkat x WHERE x.serial_id = s.id)
             FROM perangkat p JOIN serial_terdaftar s ON s.id = p.serial_id
             JOIN tenants t ON t.id = s.tenant_id JOIN kantor k ON k.id = p.kantor_id
             WHERE p.id = $1",
    )
    .bind(id)
    .fetch_one(&s.db)
    .await?;
    let status = if status != "aktif" || !tenant_aktif {
        "dicabut"
    } else if kedaluwarsa {
        "kedaluwarsa"
    } else {
        "aktif"
    };
    Ok(ok(json!({
        "status": status,
        "tenant": Ref { id: tenant_id.to_string(), nama: tenant_nama },
        "kantor": Ref { id: kantor_id.to_string(), nama: kantor_nama },
        "lisensi": Lisensi { berakhir },
        "slot": Slot { dipakai: u32::try_from(dipakai).unwrap_or(u32::MAX), maks: u32::try_from(maks).unwrap_or(0) },
    })))
}

/// Melepas perangkat: token mati dan slot kosong lagi. Data yang sudah tersinkron tetap (milik kantor).
async fn lepas(
    State(s): State<AppState>,
    KlienIp(ip): KlienIp,
    Perangkat { id, kantor_id, .. }: Perangkat,
) -> Result<Json<Value>, ApiError> {
    let mut tx = s.db.begin().await?;
    sqlx::query("DELETE FROM perangkat WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        None,
        "perangkat.lepas",
        Some(id.to_string()),
        json!({ "kantor_id": kantor_id }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({})))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/aktivasi", post(aktivasi))
        .route("/lisensi/status", get(status))
        .route("/lisensi/lepas", post(lepas))
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;
    use usahaku_protocol::serial::make_serial;

    use super::*;
    use crate::tes_util::*;

    /// Tenant + serial terdaftar; mengembalikan (tenant_id, teks serial).
    async fn siapkan(db: &PgPool, nama: &str, maks: i32, berakhir: &str) -> (Uuid, String) {
        let tenant: Uuid =
            sqlx::query_scalar("INSERT INTO tenants (nama) VALUES ($1) RETURNING id")
                .bind(nama)
                .fetch_one(db)
                .await
                .unwrap();
        let serial = make_serial(nama, berakhir, &KUNCI_RAHASIA);
        sqlx::query("INSERT INTO serial_terdaftar (tenant_id, hash_serial, nama_di_serial, berakhir, maks_perangkat) VALUES ($1, $2, $3, $4::text::date, $5)")
            .bind(tenant)
            .bind(sha256_hex(&serial))
            .bind(nama)
            .bind(berakhir)
            .bind(maks)
            .execute(db)
            .await
            .unwrap();
        (tenant, serial)
    }

    async fn aktifkan(
        db: &PgPool,
        serial: &str,
        device: &str,
        ekstra: Value,
    ) -> (StatusCode, Value) {
        let mut body = json!({ "serial": serial, "device_id": device, "nama_perangkat": "Kasir Depan", "platform": "windows" });
        body.as_object_mut()
            .unwrap()
            .extend(ekstra.as_object().unwrap().clone());
        let (status, _, body) = kirim_ke(app_tes(db), "POST", "/api/v1/aktivasi", body, None).await;
        (status, body)
    }

    async fn dengan_token(
        db: &PgPool,
        metode: &str,
        path: &str,
        token: &str,
    ) -> (StatusCode, Value) {
        let (status, _, body) = kirim_header(
            app_tes(db),
            metode,
            path,
            json!({}),
            Some(("authorization", format!("Bearer {token}"))),
        )
        .await;
        (status, body)
    }

    fn kode_galat(body: &Value) -> Option<&str> {
        body["error"]["kode"].as_str()
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn aktivasi_berhasil_menyimpan_hash_token(db: PgPool) {
        let (_, serial) = siapkan(&db, "Warung Maju", 1, "2099-12-31").await;
        let (status, body) = aktifkan(
            &db,
            &format!(" {serial}\n"),
            "dev-1",
            json!({ "kantor_nama": "Cabang Pusat" }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let d = &body["data"];
        let token = d["token_perangkat"].as_str().unwrap();
        assert_eq!(token.len(), 64);
        assert_eq!(
            (
                d["tenant"]["nama"].as_str(),
                d["kantor"]["nama"].as_str(),
                d["lisensi"]["berakhir"].as_str()
            ),
            (
                Some("Warung Maju"),
                Some("Cabang Pusat"),
                Some("2099-12-31")
            )
        );
        assert_eq!(
            (d["slot"]["dipakai"].as_i64(), d["slot"]["maks"].as_i64()),
            (Some(1), Some(1))
        );
        let tersimpan: String = sqlx::query_scalar("SELECT token_hash FROM perangkat")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(tersimpan, sha256_hex(token));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn perangkat_sama_dapat_token_baru_tanpa_slot_tambahan(db: PgPool) {
        let (_, serial) = siapkan(&db, "Warung Maju", 1, "2099-12-31").await;
        let (_, a) = aktifkan(&db, &serial, "dev-1", json!({})).await;
        let (status, b) = aktifkan(&db, &serial, "dev-1", json!({})).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(b["data"]["slot"]["dipakai"], 1);
        assert_eq!(
            a["data"]["kantor"]["id"], b["data"]["kantor"]["id"],
            "kantor lama dipakai lagi"
        );
        let (lama, baru) = (
            a["data"]["token_perangkat"].as_str().unwrap(),
            b["data"]["token_perangkat"].as_str().unwrap(),
        );
        assert_ne!(lama, baru);
        assert_eq!(
            dengan_token(&db, "GET", "/api/v1/lisensi/status", lama)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            dengan_token(&db, "GET", "/api/v1/lisensi/status", baru)
                .await
                .0,
            StatusCode::OK
        );
        let kantor: i64 = sqlx::query_scalar("SELECT count(*) FROM kantor")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(kantor, 1);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn slot_penuh_menolak_perangkat_kedua_tanpa_sisa(db: PgPool) {
        let (_, serial) = siapkan(&db, "Warung Maju", 1, "2099-12-31").await;
        aktifkan(&db, &serial, "dev-1", json!({})).await;
        let (status, body) = aktifkan(&db, &serial, "dev-2", json!({})).await;
        assert_eq!(
            (status, kode_galat(&body)),
            (StatusCode::CONFLICT, Some("SLOT_PENUH"))
        );
        let (perangkat, kantor): (i64, i64) = (
            sqlx::query_scalar("SELECT count(*) FROM perangkat")
                .fetch_one(&db)
                .await
                .unwrap(),
            sqlx::query_scalar("SELECT count(*) FROM kantor")
                .fetch_one(&db)
                .await
                .unwrap(),
        );
        assert_eq!(
            (perangkat, kantor),
            (1, 1),
            "aktivasi gagal tidak boleh membuat kantor"
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn aktivasi_bersamaan_tidak_melewati_batas(db: PgPool) {
        let (_, serial) = siapkan(&db, "Warung Maju", 2, "2099-12-31").await;
        let hasil = futures_util::future::join_all((0..6).map(|i| {
            let (db, serial) = (db.clone(), serial.clone());
            async move {
                aktifkan(&db, &serial, &format!("dev-{i}"), json!({}))
                    .await
                    .0
            }
        }))
        .await;
        assert_eq!(
            hasil.iter().filter(|s| **s == StatusCode::CREATED).count(),
            2,
            "{hasil:?}"
        );
        let jumlah: i64 = sqlx::query_scalar("SELECT count(*) FROM perangkat")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(jumlah, 2);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn serial_bermasalah_ditolak_dengan_kode_kontrak(db: PgPool) {
        let (_, dicabut) = siapkan(&db, "A", 1, "2099-12-31").await;
        sqlx::query("UPDATE serial_terdaftar SET status = 'dicabut'")
            .execute(&db)
            .await
            .unwrap();
        let (_, lewat) = siapkan(&db, "B", 1, "2020-01-01").await;
        let belum_terdaftar = make_serial("C", "2099-12-31", &KUNCI_RAHASIA);
        let palsu = make_serial("D", "2099-12-31", &[9; 32]);
        for (serial, status, kode) in [
            (dicabut, StatusCode::FORBIDDEN, "SERIAL_DICABUT"),
            (lewat, StatusCode::FORBIDDEN, "SERIAL_KEDALUWARSA"),
            (
                belum_terdaftar,
                StatusCode::NOT_FOUND,
                "SERIAL_BELUM_TERDAFTAR",
            ),
            (palsu, StatusCode::BAD_REQUEST, "SERIAL_TIDAK_VALID"),
            (
                "UK1.ngawur".to_string(),
                StatusCode::BAD_REQUEST,
                "SERIAL_TIDAK_VALID",
            ),
        ] {
            let (s, body) = aktifkan(&db, &serial, "dev-1", json!({})).await;
            assert_eq!((s, kode_galat(&body)), (status, Some(kode)));
        }
        let jumlah: i64 = sqlx::query_scalar("SELECT count(*) FROM perangkat")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(jumlah, 0);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kantor_hanya_milik_tenant_sendiri(db: PgPool) {
        let (_, serial_a) = siapkan(&db, "A", 2, "2099-12-31").await;
        let (_, serial_b) = siapkan(&db, "B", 1, "2099-12-31").await;
        let (_, a) = aktifkan(&db, &serial_a, "dev-a", json!({})).await;
        let kantor_a = a["data"]["kantor"]["id"].as_str().unwrap();

        // Tenant B tidak boleh menempel ke kantor tenant A.
        let (status, body) =
            aktifkan(&db, &serial_b, "dev-b", json!({ "kantor_id": kantor_a })).await;
        assert_eq!(
            (status, kode_galat(&body)),
            (StatusCode::FORBIDDEN, Some("KANTOR_BUKAN_MILIK_TENANT"))
        );
        let (status, body) =
            aktifkan(&db, &serial_b, "dev-b", json!({ "kantor_id": Uuid::nil() })).await;
        assert_eq!(
            (status, kode_galat(&body)),
            (StatusCode::FORBIDDEN, Some("KANTOR_BUKAN_MILIK_TENANT"))
        );
        let (status, _) = aktifkan(
            &db,
            &serial_b,
            "dev-b",
            json!({ "kantor_id": "bukan-uuid" }),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

        // Perangkat kedua tenant A boleh bergabung ke kantor yang sama.
        let (status, b) =
            aktifkan(&db, &serial_a, "dev-a2", json!({ "kantor_id": kantor_a })).await;
        assert_eq!(
            (status, b["data"]["kantor"]["id"].as_str()),
            (StatusCode::CREATED, Some(kantor_a))
        );
        let jumlah: i64 =
            sqlx::query_scalar("SELECT count(*) FROM perangkat WHERE kantor_id = $1::uuid")
                .bind(kantor_a)
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(jumlah, 2);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn status_lepas_dan_pencabutan(db: PgPool) {
        let (_, serial) = siapkan(&db, "Warung Maju", 1, "2099-12-31").await;
        let (_, a) = aktifkan(&db, &serial, "dev-1", json!({})).await;
        let token = a["data"]["token_perangkat"].as_str().unwrap();

        let (status, body) = dengan_token(&db, "GET", "/api/v1/lisensi/status", token).await;
        assert_eq!(
            (
                status,
                body["data"]["status"].as_str(),
                body["data"]["tenant"]["nama"].as_str()
            ),
            (StatusCode::OK, Some("aktif"), Some("Warung Maju"))
        );

        // Serial dicabut: token tetap bisa membaca status (aplikasi perlu tahu alasannya).
        sqlx::query("UPDATE serial_terdaftar SET status = 'dicabut'")
            .execute(&db)
            .await
            .unwrap();
        let (_, body) = dengan_token(&db, "GET", "/api/v1/lisensi/status", token).await;
        assert_eq!(body["data"]["status"], "dicabut");
        sqlx::query("UPDATE serial_terdaftar SET status = 'aktif'")
            .execute(&db)
            .await
            .unwrap();

        let (status, _) = dengan_token(&db, "POST", "/api/v1/lisensi/lepas", token).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            dengan_token(&db, "GET", "/api/v1/lisensi/status", token)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        // Slot kosong lagi: perangkat lain bisa aktivasi.
        assert_eq!(
            aktifkan(&db, &serial, "dev-2", json!({})).await.0,
            StatusCode::CREATED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn token_salah_atau_tanpa_token_ditolak(db: PgPool) {
        assert_eq!(
            dengan_token(&db, "GET", "/api/v1/lisensi/status", "palsu")
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            dengan_token(&db, "POST", "/api/v1/lisensi/lepas", "")
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let (status, _, body) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/lisensi/status",
            json!(null),
            None,
        )
        .await;
        assert_eq!(
            (status, kode_galat(&body)),
            (StatusCode::UNAUTHORIZED, Some("TOKEN_TIDAK_VALID"))
        );
        // Cookie sesi web tidak berlaku sebagai token perangkat.
        let (status, _, _) = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/lisensi/status",
            json!(null),
            Some("apa-saja"),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn isian_tidak_valid_ditolak(db: PgPool) {
        let (_, serial) = siapkan(&db, "Warung Maju", 1, "2099-12-31").await;
        assert_eq!(
            aktifkan(&db, &serial, " ", json!({})).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            aktifkan(&db, &serial, "dev-1", json!({ "nama_perangkat": "" }))
                .await
                .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            aktifkan(&db, &serial, "dev-1", json!({ "platform": "ios" }))
                .await
                .0,
            StatusCode::BAD_REQUEST
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn nama_kantor_unik_per_tenant_perangkat_baru_diberi_nomor(db: PgPool) {
        let (tenant, serial) = siapkan(&db, "Warung Maju", 3, "2099-12-31").await;
        let nama = |b: &Value| b["data"]["kantor"]["nama"].as_str().unwrap().to_string();
        let (_, a) = aktifkan(
            &db,
            &serial,
            "dev-1",
            json!({ "kantor_nama": "Cabang Pusat" }),
        )
        .await;
        let (_, b) = aktifkan(
            &db,
            &serial,
            "dev-2",
            json!({ "kantor_nama": " cabang pusat " }),
        )
        .await;
        let (_, c) = aktifkan(
            &db,
            &serial,
            "dev-3",
            json!({ "kantor_nama": "Cabang Pusat" }),
        )
        .await;
        assert_eq!(
            (nama(&a), nama(&b), nama(&c)),
            (
                "Cabang Pusat".into(),
                "cabang pusat (2)".into(),
                "Cabang Pusat (3)".into()
            )
        );
        // Pembuatan langsung dengan nama ganda ditolak oleh basis data dan dipetakan ke 409.
        let err = sqlx::query("INSERT INTO kantor (tenant_id, nama) VALUES ($1, ' CABANG PUSAT')")
            .bind(tenant)
            .execute(&db)
            .await
            .unwrap_err();
        let resp = axum::response::IntoResponse::into_response(ApiError::from(err));
        assert_eq!(resp.status(), StatusCode::CONFLICT);
        // Tenant lain boleh memakai nama yang sama.
        let (_, serial2) = siapkan(&db, "Toko Lain", 1, "2099-12-31").await;
        let (st, d) = aktifkan(
            &db,
            &serial2,
            "dev-9",
            json!({ "kantor_nama": "Cabang Pusat" }),
        )
        .await;
        assert_eq!((st, nama(&d)), (StatusCode::CREATED, "Cabang Pusat".into()));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kantor_nonaktif_menolak_sinkron_perangkat_v1(db: PgPool) {
        let (_, serial) = siapkan(&db, "Warung Maju", 1, "2099-12-31").await;
        let (_, a) = aktifkan(&db, &serial, "dev-1", json!({ "kantor_nama": "Pusat" })).await;
        let token = a["data"]["token_perangkat"].as_str().unwrap().to_string();
        sqlx::query("UPDATE kantor SET aktif = false")
            .execute(&db)
            .await
            .unwrap();
        let (status, body) = dengan_token(&db, "POST", "/api/v1/sinkron/push", &token).await;
        assert_eq!(
            (status, kode_galat(&body)),
            (StatusCode::FORBIDDEN, Some("KANTOR_NONAKTIF"))
        );
    }
}
