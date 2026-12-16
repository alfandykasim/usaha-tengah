//! Admin (P4): hanya superadmin. Kontrak: docs/api/admin.md.
use axum::{
    extract::{
        rejection::{JsonRejection, PathRejection, QueryRejection},
        FromRequestParts, Path, Query, State,
    },
    http::{request::Parts, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use usahaku_protocol::serial::parse_serial;
use uuid::Uuid;

use crate::{
    api::{
        ok, ApiError, DATA_TIDAK_VALID, DILARANG, GALAT_SERVER, PERMINTAAN_SALAH,
        SERIAL_TIDAK_VALID, TIDAK_DITEMUKAN,
    },
    audit::catat,
    auth::{hash_kata_sandi, sha256_hex, Sesi},
    batas::KlienIp,
    AppState,
};

const EMAIL_SUDAH_ADA: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "EMAIL_SUDAH_ADA",
    "Email sudah dipakai akun lain.",
);
const SERIAL_SUDAH_TERDAFTAR: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "SERIAL_SUDAH_TERDAFTAR",
    "Serial ini sudah didaftarkan.",
);
const TENANT_TIDAK_DITEMUKAN: ApiError = ApiError::new(
    StatusCode::NOT_FOUND,
    "TENANT_TIDAK_DITEMUKAN",
    "Tenant tidak ditemukan.",
);

/// Sesi superadmin. Sesi impersonate berperan `owner`, jadi otomatis ditolak.
pub struct Superadmin(pub Sesi);

impl FromRequestParts<AppState> for Superadmin {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let sesi = Sesi::from_request_parts(parts, state).await?;
        if sesi.role != "superadmin" {
            return Err(DILARANG);
        }
        Ok(Self(sesi))
    }
}

/// Tenant boleh dihapus hanya bila belum punya data sinkron dan (belum punya kantor atau belum punya serial).
/// Selain itu hanya bisa dinonaktifkan. Dipakai daftar (`bisa_dihapus`) dan penghapusan.
macro_rules! bisa_dihapus {
    () => {
        "(NOT EXISTS (SELECT 1 FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id WHERE k.tenant_id = t.id)
      AND (NOT EXISTS (SELECT 1 FROM kantor k WHERE k.tenant_id = t.id) OR NOT EXISTS (SELECT 1 FROM serial_terdaftar l WHERE l.tenant_id = t.id)))"
    };
}

// shortcut: daftar tanpa paginasi, cukup untuk puluhan tenant; tambahkan batas halaman bila membengkak.
async fn daftar_tenant(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let data = sqlx::query_scalar::<_, Value>(concat!(
        r#"SELECT COALESCE(json_agg(q ORDER BY q.dibuat_pada DESC), '[]'::json) FROM (
             SELECT t.id, t.nama, t.aktif, t.paket, t.maks_kantor, t.aktif_sampai::text AS aktif_sampai,
                    to_char(t.dibuat_pada AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS dibuat_pada,
                    COALESCE((SELECT json_agg(json_build_object('id', u.id, 'email', u.email)) FROM tenant_anggota a JOIN users u ON u.id = a.user_id
                              WHERE a.tenant_id = t.id AND u.role = 'owner'), '[]'::json) AS pemilik,
                    (SELECT count(*) FROM kantor k WHERE k.tenant_id = t.id) AS kantor,
                    (SELECT count(*) FROM serial_terdaftar l WHERE l.tenant_id = t.id) AS serial,
                    "#, bisa_dihapus!(), r#" AS bisa_dihapus
             FROM tenants t) q"#
    ))
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

async fn tenant_detail(
    State(state): State<AppState>,
    _: Superadmin,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(id) = id.map_err(|_| TENANT_TIDAK_DITEMUKAN)?;
    let detail: Value = sqlx::query_scalar(
        r#"SELECT json_build_object(
             'id', t.id, 'nama', t.nama, 'aktif', t.aktif, 'email_kontak', t.email_kontak, 'telepon', t.telepon,
             'paket', t.paket, 'maks_kantor', t.maks_kantor, 'aktif_sampai', t.aktif_sampai::text,
             'pengguna', COALESCE((
                SELECT json_agg(json_build_object('id', u.id, 'email', u.email, 'role', u.role, 'aktif', u.aktif) ORDER BY u.email)
                FROM tenant_anggota a JOIN users u ON u.id = a.user_id
                WHERE a.tenant_id = t.id AND u.role IN ('owner', 'manajer')
             ), '[]'::json),
             'kantor', COALESCE((
                SELECT json_agg(json_build_object('id', k.id, 'nama', k.nama,
                  'terakhir_sinkron', to_char(s.terakhir_sinkron AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')) ORDER BY k.nama, k.id)
                FROM kantor k LEFT JOIN status_sinkron s ON s.kantor_id = k.id
                WHERE k.tenant_id = t.id
             ), '[]'::json),
             'serial', COALESCE((
                SELECT json_agg(json_build_object('id', l.id, 'nama', l.nama_di_serial, 'berakhir', l.berakhir,
                   'status', l.status, 'maks_perangkat', l.maks_perangkat, 'perangkat_terpakai',
                   (SELECT count(*) FROM perangkat p WHERE p.serial_id = l.id)) ORDER BY l.nama_di_serial, l.id)
                FROM serial_terdaftar l WHERE l.tenant_id = t.id
             ), '[]'::json)
           ) FROM tenants t WHERE t.id = $1"#,
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(TENANT_TIDAK_DITEMUKAN)?;
    Ok(ok(detail))
}

#[derive(Deserialize)]
struct BuatTenant {
    nama: String,
    email: String,
    #[serde(default)]
    kata_sandi: String,
    /// Hubungkan akun pemilik yang sudah ada (satu akun, banyak usaha) alih-alih membuat akun baru.
    #[serde(default)]
    akun_ada: bool,
}

async fn buat_tenant(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    body: Result<Json<BuatTenant>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let (nama, email) = (b.nama.trim().to_string(), b.email.trim().to_lowercase());
    if nama.is_empty()
        || nama.len() > 200
        || !email.contains('@')
        || email.len() > 254
        || (!b.akun_ada && !(8..=1024).contains(&b.kata_sandi.len()))
    {
        return Err(DATA_TIDAK_VALID);
    }
    let kata = b.kata_sandi;
    let hash = tokio::task::spawn_blocking(move || hash_kata_sandi(&kata))
        .await
        .map_err(|_| GALAT_SERVER)?;

    let mut tx = s.db.begin().await?;
    let user_id: Uuid = if b.akun_ada {
        // Hanya pemilik aktif yang boleh dihubungkan; superadmin dan manajer tidak.
        sqlx::query_scalar("SELECT id FROM users WHERE email = $1 AND role = 'owner' AND aktif")
            .bind(&email)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(TIDAK_DITEMUKAN)?
    } else {
        sqlx::query_scalar(
            "INSERT INTO users (email, password_hash, role) VALUES ($1, $2, 'owner') ON CONFLICT (email) DO NOTHING RETURNING id",
        )
        .bind(&email)
        .bind(hash)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(EMAIL_SUDAH_ADA)?
    };
    let tenant_id: Uuid = sqlx::query_scalar("INSERT INTO tenants (nama) VALUES ($1) RETURNING id")
        .bind(&nama)
        .fetch_one(&mut *tx)
        .await?;
    if let Some(key) = s.sinkron_key.as_deref() {
        crate::kredensial::ensure_secret(&mut tx, key, tenant_id).await?;
    }
    sqlx::query("INSERT INTO tenant_anggota (user_id, tenant_id) VALUES ($1, $2)")
        .bind(user_id)
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "tenant.buat",
        Some(tenant_id.to_string()),
        json!({ "nama": nama, "pemilik": email, "akun_ada": b.akun_ada }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    let data = json!({ "tenant": { "id": tenant_id, "nama": nama }, "pemilik": { "id": user_id, "email": email } });
    Ok((StatusCode::CREATED, ok(data)))
}

#[derive(Deserialize)]
struct TambahPemilik {
    email: String,
}

/// Jadikan akun pemilik yang sudah ada sebagai pemilik usaha ini juga (laporan antar usaha bisa digabung).
async fn tambah_pemilik(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<TambahPemilik>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(tenant) = id.map_err(|_| TENANT_TIDAK_DITEMUKAN)?;
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let email = b.email.trim().to_lowercase();
    let mut tx = s.db.begin().await?;
    sqlx::query_scalar::<_, i32>("SELECT 1 FROM tenants WHERE id = $1")
        .bind(tenant)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(TENANT_TIDAK_DITEMUKAN)?;
    let user: Uuid =
        sqlx::query_scalar("SELECT id FROM users WHERE email = $1 AND role = 'owner' AND aktif")
            .bind(&email)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(TIDAK_DITEMUKAN)?;
    sqlx::query(
        "INSERT INTO tenant_anggota (user_id, tenant_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(user)
    .bind(tenant)
    .execute(&mut *tx)
    .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "tenant.pemilik_tambah",
        Some(tenant.to_string()),
        json!({ "pemilik": email }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "id": user, "email": email })))
}

#[derive(Deserialize)]
struct FilterSerial {
    tenant_id: Option<Uuid>,
    status: Option<String>,
}

async fn daftar_serial(
    State(s): State<AppState>,
    _: Superadmin,
    filter: Result<Query<FilterSerial>, QueryRejection>,
) -> Result<Json<Value>, ApiError> {
    let Query(f) = filter.map_err(|_| PERMINTAAN_SALAH)?;
    let data = sqlx::query_scalar::<_, Value>(
        "SELECT COALESCE(json_agg(q ORDER BY q.nama_di_serial, q.id), '[]'::json) FROM (
           SELECT s.id, s.tenant_id, s.nama_di_serial, s.berakhir::text AS berakhir, s.maks_perangkat, s.status, s.catatan,
                  (SELECT count(*) FROM perangkat p WHERE p.serial_id = s.id) AS perangkat_terpakai
           FROM serial_terdaftar s
           WHERE ($1::uuid IS NULL OR s.tenant_id = $1) AND ($2::text IS NULL OR s.status = $2)) q",
    )
    .bind(f.tenant_id)
    .bind(f.status)
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

#[derive(Deserialize)]
struct DaftarkanSerial {
    tenant_id: Uuid,
    serial: String,
    maks_perangkat: Option<i32>,
    catatan: Option<String>,
}

async fn daftarkan_serial(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    body: Result<Json<DaftarkanSerial>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    Ok((
        StatusCode::CREATED,
        ok(simpan_serial(&s, admin.user_id, &ip, b).await?),
    ))
}

#[derive(Deserialize)]
struct BuatSerial {
    tenant_id: Uuid,
    nama_di_serial: String,
    berakhir: String,
    maks_perangkat: Option<i32>,
    catatan: Option<String>,
}

/// Terbitkan serial dengan kunci penerbit server lalu daftarkan; teks serial hanya dikembalikan sekali.
async fn buat_serial(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    body: Result<Json<BuatSerial>, JsonRejection>,
) -> Result<axum::response::Response, ApiError> {
    use axum::response::IntoResponse;
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let seed = crate::system_settings::issuer(&s)
        .await?
        .ok_or(PENERBIT_MATI)?;
    let nama = b.nama_di_serial.trim();
    let tgl = b.berakhir.as_bytes();
    let tanggal_ok = tgl.len() == 10
        && tgl.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        });
    if nama.is_empty()
        || nama.chars().count() > 80
        || nama.chars().any(char::is_control)
        || !tanggal_ok
    {
        return Err(DATA_TIDAK_VALID);
    }
    let serial = usahaku_protocol::serial::make_serial(nama, &b.berakhir, &seed);
    let data = simpan_serial(
        &s,
        admin.user_id,
        &ip,
        DaftarkanSerial {
            tenant_id: b.tenant_id,
            serial: serial.clone(),
            maks_perangkat: b.maks_perangkat,
            catatan: b.catatan,
        },
    )
    .await?;
    let mut data = data;
    data["serial"] = json!(serial);
    Ok((
        StatusCode::CREATED,
        [("cache-control", "no-store")],
        ok(data),
    )
        .into_response())
}

const PENERBIT_MATI: ApiError = ApiError::new(
    StatusCode::SERVICE_UNAVAILABLE,
    "PENERBIT_SERIAL_BELUM_DIAKTIFKAN",
    "Penerbitan serial di web belum diaktifkan di server.",
);

async fn simpan_serial(
    s: &AppState,
    admin_id: Uuid,
    ip: &str,
    b: DaftarkanSerial,
) -> Result<Value, ApiError> {
    let maks = b.maks_perangkat.unwrap_or(1);
    if !(1..=1000).contains(&maks) {
        return Err(DATA_TIDAK_VALID);
    }
    // Spasi/baris baru hasil salin-tempel dibuang, sama seperti pemeriksaan di aplikasi.
    let serial: String = b.serial.chars().filter(|c| !c.is_whitespace()).collect();
    let (nama, berakhir) =
        parse_serial(&serial, &s.kunci_serial).map_err(|_| SERIAL_TIDAK_VALID)?;
    let ada: Option<i32> = sqlx::query_scalar("SELECT 1 FROM tenants WHERE id = $1")
        .bind(b.tenant_id)
        .fetch_optional(&s.db)
        .await?;
    ada.ok_or(TENANT_TIDAK_DITEMUKAN)?;

    let mut tx = s.db.begin().await?;
    let hasil = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO serial_terdaftar (tenant_id, hash_serial, nama_di_serial, berakhir, maks_perangkat, catatan)
         VALUES ($1, $2, $3, $4::text::date, $5, $6) ON CONFLICT (hash_serial) DO NOTHING RETURNING id",
    )
    .bind(b.tenant_id)
    .bind(sha256_hex(&serial)) // hanya hash yang disimpan, bukan teks serial
    .bind(&nama)
    .bind(&berakhir)
    .bind(maks)
    .bind(b.catatan)
    .fetch_optional(&mut *tx)
    .await;
    let id = match hasil {
        Ok(id) => id.ok_or(SERIAL_SUDAH_TERDAFTAR)?,
        // Kelas 22 = data tak sah, mis. tanggal 2030-02-31 di dalam serial yang sah tanda tangannya.
        Err(e)
            if e.as_database_error()
                .and_then(|d| d.code())
                .is_some_and(|c| c.starts_with("22")) =>
        {
            return Err(SERIAL_TIDAK_VALID)
        }
        Err(e) => return Err(e.into()),
    };
    // Detail hanya metadata; teks serial tidak ikut dicatat.
    catat(&mut *tx, Some(admin_id), "serial.daftar", Some(id.to_string()), json!({ "tenant_id": b.tenant_id, "nama_di_serial": nama, "berakhir": berakhir, "maks_perangkat": maks }), ip).await?;
    tx.commit().await?;
    let data = json!({ "id": id, "tenant_id": b.tenant_id, "nama_di_serial": nama, "berakhir": berakhir, "maks_perangkat": maks, "status": "aktif" });
    Ok(data)
}

async fn cabut_serial(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(id) = id.map_err(|_| TIDAK_DITEMUKAN)?;
    let mut tx = s.db.begin().await?;
    let diubah = sqlx::query("UPDATE serial_terdaftar SET status = 'dicabut' WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if diubah.rows_affected() == 0 {
        return Err(TIDAK_DITEMUKAN);
    }
    catat(
        &mut *tx,
        Some(admin.user_id),
        "serial.cabut",
        Some(id.to_string()),
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "id": id, "status": "dicabut" })))
}

async fn monitor_sync(
    State(state): State<AppState>,
    _: Superadmin,
) -> Result<Json<Value>, ApiError> {
    let rows: Value = sqlx::query_scalar(
        r#"SELECT COALESCE(json_agg(row_to_json(q) ORDER BY q.tenant, q.tenant_id, q.kantor, q.kantor_id), '[]'::json)
           FROM (
               SELECT t.id AS tenant_id, t.nama AS tenant, k.id AS kantor_id, k.nama AS kantor,
                   to_char(s.terakhir_sinkron AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS terakhir_sinkron,
                   s.skema_versi,
                   CASE
                       WHEN k.id IS NULL THEN 'tanpa_kantor'
                       WHEN NOT k.aktif THEN 'nonaktif'
                       WHEN s.terakhir_sinkron IS NULL THEN 'belum_sinkron'
                       WHEN s.terakhir_sinkron < now() - interval '24 hours' THEN 'terlambat'
                       ELSE 'terbaru'
                   END AS status
               FROM tenants t
               LEFT JOIN kantor k ON k.tenant_id = t.id
               LEFT JOIN status_sinkron s ON s.kantor_id = k.id
               WHERE t.aktif
           ) q"#,
    )
    .fetch_one(&state.db)
    .await?;
    Ok(ok(rows))
}

const TENANT_PUNYA_DATA: ApiError = ApiError::new(
    StatusCode::CONFLICT,
    "TENANT_PUNYA_DATA",
    "Tenant ini sudah punya kantor dan serial atau data sinkron, jadi tidak bisa dihapus. Nonaktifkan saja.",
);

#[derive(Deserialize)]
struct SetAktif {
    aktif: bool,
}

/// Nonaktifkan atau aktifkan tenant. Tenant nonaktif tidak muncul bagi pemilik, tidak menerima sinkron, dan tidak
/// ikut laporan; datanya tetap tersimpan.
async fn set_tenant_aktif(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<SetAktif>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(tenant) = id.map_err(|_| TENANT_TIDAK_DITEMUKAN)?;
    let Json(b) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let mut tx = s.db.begin().await?;
    sqlx::query_scalar::<_, Uuid>("UPDATE tenants SET aktif = $2 WHERE id = $1 RETURNING id")
        .bind(tenant)
        .bind(b.aktif)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(TENANT_TIDAK_DITEMUKAN)?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        if b.aktif {
            "tenant.aktif"
        } else {
            "tenant.nonaktif"
        },
        Some(tenant.to_string()),
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "aktif": b.aktif })))
}

/// Hapus tenant yang belum punya data (lihat `bisa_dihapus!`). Akun pemilik/manajer yang tidak punya tenant lain
/// **tidak dihapus**, hanya dinonaktifkan (sesinya dicabut); datanya tetap ada dan bisa diaktifkan kembali.
async fn hapus_tenant(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Value>, ApiError> {
    let Path(tenant) = id.map_err(|_| TENANT_TIDAK_DITEMUKAN)?;
    let mut tx = s.db.begin().await?;
    // Kunci baris tenant: sinkron atau kantor baru tidak bisa menyelinap di antara pemeriksaan dan penghapusan.
    let (nama, boleh): (String, bool) = sqlx::query_as(concat!(
        "SELECT t.nama, ",
        bisa_dihapus!(),
        " FROM tenants t WHERE t.id = $1 FOR UPDATE"
    ))
    .bind(tenant)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(TENANT_TIDAK_DITEMUKAN)?;
    if !boleh {
        return Err(TENANT_PUNYA_DATA);
    }
    let anggota: Vec<Uuid> =
        sqlx::query_scalar("SELECT user_id FROM tenant_anggota WHERE tenant_id = $1")
            .bind(tenant)
            .fetch_all(&mut *tx)
            .await?;
    sqlx::query("DELETE FROM impersonate_log WHERE tenant_id = $1")
        .bind(tenant)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM tenants WHERE id = $1")
        .bind(tenant)
        .execute(&mut *tx)
        .await?;
    let akun: Vec<Uuid> = sqlx::query_scalar(
        "UPDATE users u SET aktif = false WHERE u.id = ANY($1::uuid[]) AND u.role <> 'superadmin' AND u.aktif
           AND NOT EXISTS (SELECT 1 FROM tenant_anggota a WHERE a.user_id = u.id) RETURNING u.id",
    )
    .bind(&anggota)
    .fetch_all(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM sesi WHERE user_id = ANY($1::uuid[])")
        .bind(&akun)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "tenant.hapus",
        Some(tenant.to_string()),
        json!({ "nama": nama, "akun_dinonaktifkan": akun.len() }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(
        json!({ "dihapus": true, "akun_dinonaktifkan": akun.len() }),
    ))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/tenant", get(daftar_tenant).post(buat_tenant))
        .route(
            "/admin/tenant/{id}",
            get(tenant_detail).delete(hapus_tenant),
        )
        .route(
            "/admin/tenant/{id}/aktif",
            axum::routing::put(set_tenant_aktif),
        )
        .route("/admin/tenant/{id}/pemilik", post(tambah_pemilik))
        .route("/admin/monitor-sinkron", get(monitor_sync))
        .route("/admin/serial", get(daftar_serial).post(daftarkan_serial))
        .route("/admin/serial/buat", post(buat_serial))
        .route("/admin/serial/{id}/cabut", post(cabut_serial))
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;
    use usahaku_protocol::serial::make_serial;

    use super::*;
    use crate::tes_util::*;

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

    async fn admin(db: &PgPool) -> String {
        buat_user(db, "admin@x.id", "superadmin").await;
        masuk(db, "admin@x.id").await
    }

    async fn tenant_baru(db: &PgPool, cookie: &str, email: &str) -> String {
        let (status, body) = panggil(
            db,
            "POST",
            "/api/v1/admin/tenant",
            json!({ "nama": "Warung Maju", "email": email, "kata_sandi": "sementara-1" }),
            Some(cookie),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        body["data"]["tenant"]["id"].as_str().unwrap().to_string()
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn hanya_superadmin_boleh(db: PgPool) {
        buat_user(&db, "pemilik@x.id", "owner").await;
        let owner = masuk(&db, "pemilik@x.id").await;
        let id = Uuid::nil();
        let rute = [
            ("GET", "/api/v1/admin/tenant".to_string()),
            ("POST", "/api/v1/admin/tenant".to_string()),
            ("GET", "/api/v1/admin/serial".to_string()),
            ("GET", "/api/v1/admin/monitor-sinkron".to_string()),
            ("GET", format!("/api/v1/admin/tenant/{id}")),
            ("POST", "/api/v1/admin/serial".to_string()),
            ("POST", format!("/api/v1/admin/serial/{id}/cabut")),
        ];
        for (metode, path) in rute {
            let (status, body) = panggil(&db, metode, &path, json!({}), Some(&owner)).await;
            assert_eq!(
                (status, body["error"]["kode"].as_str()),
                (StatusCode::FORBIDDEN, Some("DILARANG")),
                "owner {metode} {path}"
            );
            let (status, _) = panggil(&db, metode, &path, json!({}), None).await;
            assert_eq!(
                status,
                StatusCode::UNAUTHORIZED,
                "tanpa sesi {metode} {path}"
            );
        }
        // Sesi impersonate berperan owner, jadi tidak bisa memakai admin.
        let admin_id = buat_user(&db, "admin@x.id", "superadmin").await;
        let owner_id: Uuid =
            sqlx::query_scalar("SELECT id FROM users WHERE email = 'pemilik@x.id'")
                .fetch_one(&db)
                .await
                .unwrap();
        sqlx::query("INSERT INTO sesi (id_hash, user_id, kedaluwarsa, impersonated_by) VALUES ($1, $2, now() + interval '1 hour', $3)")
            .bind(crate::auth::sha256_hex("imp"))
            .bind(owner_id)
            .bind(admin_id)
            .execute(&db)
            .await
            .unwrap();
        for path in [
            "/api/v1/admin/tenant",
            "/api/v1/admin/monitor-sinkron",
            "/api/v1/admin/tenant/00000000-0000-0000-0000-000000000000",
        ] {
            assert_eq!(
                panggil(&db, "GET", path, json!(null), Some("imp")).await.0,
                StatusCode::FORBIDDEN
            );
        }
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn detail_tenant_hanya_menampilkan_relasi_tenant_terpilih(db: PgPool) {
        let cookie = admin(&db).await;
        let owner = buat_user(&db, "pemilik@x.id", "owner").await;
        let other = buat_user(&db, "lain@x.id", "owner").await;
        let tenant = crate::tes_util::buat_tenant(&db, "Toko A", owner).await;
        let other_tenant = crate::tes_util::buat_tenant(&db, "Toko B", other).await;
        for (id, name) in [(tenant, "Pusat"), (other_tenant, "Cabang B")] {
            sqlx::query("INSERT INTO kantor (tenant_id, nama) VALUES ($1, $2)")
                .bind(id)
                .bind(name)
                .execute(&db)
                .await
                .unwrap();
            sqlx::query("INSERT INTO serial_terdaftar (tenant_id, hash_serial, nama_di_serial) VALUES ($1, $2, $2)")
                .bind(id)
                .bind(name)
                .execute(&db)
                .await
                .unwrap();
        }
        let (status, body) = panggil(
            &db,
            "GET",
            &format!("/api/v1/admin/tenant/{tenant}"),
            Value::Null,
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let data = &body["data"];
        assert_eq!(data["nama"], "Toko A");
        assert_eq!(data["pengguna"].as_array().unwrap().len(), 1);
        assert_eq!(data["pengguna"][0]["email"], "pemilik@x.id");
        assert_eq!(data["kantor"].as_array().unwrap().len(), 1);
        assert_eq!(data["kantor"][0]["nama"], "Pusat");
        assert_eq!(data["serial"].as_array().unwrap().len(), 1);
        assert_eq!(data["serial"][0]["perangkat_terpakai"], 0);
        assert!(data["serial"][0].get("hash_serial").is_none());
        let (status, _) = panggil(
            &db,
            "GET",
            &format!("/api/v1/admin/tenant/{}", Uuid::nil()),
            Value::Null,
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn monitor_menampilkan_status_kantor_tenant_aktif(db: PgPool) {
        let cookie = admin(&db).await;
        let path = "/api/v1/admin/monitor-sinkron";
        let (status, body) = panggil(&db, "GET", path, Value::Null, Some(&cookie)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"], json!([]));

        sqlx::raw_sql(
            "INSERT INTO tenants (nama, aktif) VALUES ('A', true), ('B', true), ('C', false);
             INSERT INTO kantor (tenant_id, nama)
               SELECT id, nama_kantor FROM tenants CROSS JOIN (VALUES ('Pusat'), ('Cabang'), ('Baru')) k(nama_kantor)
               WHERE tenants.nama = 'A';
             INSERT INTO kantor (tenant_id, nama)
               SELECT id, 'Arsip' FROM tenants WHERE nama = 'C';
             INSERT INTO status_sinkron (kantor_id, terakhir_sinkron, skema_versi)
               SELECT id, CASE WHEN nama = 'Pusat' THEN now() ELSE now() - interval '25 hours' END, 42
               FROM kantor WHERE nama IN ('Pusat', 'Cabang');",
        )
        .execute(&db)
        .await
        .unwrap();

        let (_, body) = panggil(&db, "GET", path, Value::Null, Some(&cookie)).await;
        let rows = body["data"].as_array().unwrap();
        let statuses: Vec<_> = rows
            .iter()
            .filter_map(|row| row["status"].as_str())
            .collect();
        assert_eq!(
            statuses,
            ["belum_sinkron", "terlambat", "terbaru", "tanpa_kantor"]
        );
        assert!(rows[0]["terakhir_sinkron"].is_null());
        assert_eq!(rows[1]["skema_versi"], 42);
        assert!(rows[2]["terakhir_sinkron"].as_str().unwrap().ends_with('Z'));
        assert!(rows[3]["kantor_id"].is_null());
        assert_eq!(rows[3]["tenant"], "B");
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn buat_tenant_membuat_pemilik_yang_bisa_masuk(db: PgPool) {
        let cookie = admin(&db).await;
        tenant_baru(&db, &cookie, " Pemilik@Warung.id ").await;

        let (status, _, _) = kirim_ke(
            app_tes(&db),
            "POST",
            "/api/v1/auth/login",
            json!({ "email": "pemilik@warung.id", "kata_sandi": "sementara-1" }),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        let (_, daftar) = panggil(
            &db,
            "GET",
            "/api/v1/admin/tenant",
            json!(null),
            Some(&cookie),
        )
        .await;
        assert_eq!(daftar["data"][0]["nama"], "Warung Maju");
        assert_eq!(
            daftar["data"][0]["pemilik"][0]["email"],
            "pemilik@warung.id"
        );
        assert!(daftar["data"][0]["pemilik"][0]["id"].is_string());

        let ulang = panggil(
            &db,
            "POST",
            "/api/v1/admin/tenant",
            json!({ "nama": "Lain", "email": "pemilik@warung.id", "kata_sandi": "sementara-1" }),
            Some(&cookie),
        )
        .await;
        assert_eq!(
            (ulang.0, ulang.1["error"]["kode"].as_str()),
            (StatusCode::CONFLICT, Some("EMAIL_SUDAH_ADA"))
        );
        let jumlah: i64 = sqlx::query_scalar("SELECT count(*) FROM tenants")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(jumlah, 1, "tenant gagal tidak boleh tersisa");
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn buat_tenant_menolak_isian_tidak_valid(db: PgPool) {
        let cookie = admin(&db).await;
        for body in [
            json!({ "nama": "", "email": "a@x.id", "kata_sandi": "sementara-1" }),
            json!({ "nama": "T", "email": "bukan-email", "kata_sandi": "sementara-1" }),
            json!({ "nama": "T", "email": "a@x.id", "kata_sandi": "pendek" }),
        ] {
            assert_eq!(
                panggil(&db, "POST", "/api/v1/admin/tenant", body, Some(&cookie))
                    .await
                    .0,
                StatusCode::UNPROCESSABLE_ENTITY
            );
        }
        assert_eq!(
            panggil(
                &db,
                "POST",
                "/api/v1/admin/tenant",
                json!({ "nama": "T" }),
                Some(&cookie)
            )
            .await
            .0,
            StatusCode::BAD_REQUEST
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn daftarkan_serial_menyimpan_hash_bukan_teks(db: PgPool) {
        let cookie = admin(&db).await;
        let tenant = tenant_baru(&db, &cookie, "p@x.id").await;
        let serial = make_serial("Warung Maju", "2030-01-31", &KUNCI_RAHASIA);
        let kirim_serial = |s: String| json!({ "tenant_id": tenant, "serial": s, "maks_perangkat": 3, "catatan": "lunas" });

        // Serial hasil salin-tempel (spasi/baris baru) tetap diterima.
        let (status, body) = panggil(
            &db,
            "POST",
            "/api/v1/admin/serial",
            kirim_serial(format!(" {serial}\n")),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(
            (
                body["data"]["nama_di_serial"].as_str(),
                body["data"]["berakhir"].as_str()
            ),
            (Some("Warung Maju"), Some("2030-01-31"))
        );

        let tersimpan: String = sqlx::query_scalar("SELECT hash_serial FROM serial_terdaftar")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(tersimpan, crate::auth::sha256_hex(&serial));
        let (_, daftar) = panggil(
            &db,
            "GET",
            "/api/v1/admin/serial",
            json!(null),
            Some(&cookie),
        )
        .await;
        assert!(!daftar.to_string().contains(&serial) && !daftar.to_string().contains("hash"));
        assert_eq!(
            (
                daftar["data"][0]["maks_perangkat"].as_i64(),
                daftar["data"][0]["perangkat_terpakai"].as_i64()
            ),
            (Some(3), Some(0))
        );

        let ulang = panggil(
            &db,
            "POST",
            "/api/v1/admin/serial",
            kirim_serial(serial.clone()),
            Some(&cookie),
        )
        .await;
        assert_eq!(
            (ulang.0, ulang.1["error"]["kode"].as_str()),
            (StatusCode::CONFLICT, Some("SERIAL_SUDAH_TERDAFTAR"))
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn daftarkan_serial_menolak_yang_tidak_sah(db: PgPool) {
        let cookie = admin(&db).await;
        let tenant = tenant_baru(&db, &cookie, "p@x.id").await;
        let sah = make_serial("Warung Maju", "2030-01-31", &KUNCI_RAHASIA);
        let palsu = make_serial("Warung Maju", "2030-01-31", &[9; 32]);
        let tanggal_ngawur = make_serial("Warung Maju", "2030-02-31", &KUNCI_RAHASIA);
        for serial in [
            palsu,
            "UK1.ngawur".to_string(),
            "".to_string(),
            tanggal_ngawur,
        ] {
            let (status, body) = panggil(
                &db,
                "POST",
                "/api/v1/admin/serial",
                json!({ "tenant_id": tenant, "serial": serial }),
                Some(&cookie),
            )
            .await;
            assert_eq!(
                (status, body["error"]["kode"].as_str()),
                (StatusCode::BAD_REQUEST, Some("SERIAL_TIDAK_VALID"))
            );
        }
        let (status, body) = panggil(
            &db,
            "POST",
            "/api/v1/admin/serial",
            json!({ "tenant_id": Uuid::nil(), "serial": sah }),
            Some(&cookie),
        )
        .await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (StatusCode::NOT_FOUND, Some("TENANT_TIDAK_DITEMUKAN"))
        );
        let (status, _) = panggil(
            &db,
            "POST",
            "/api/v1/admin/serial",
            json!({ "tenant_id": tenant, "serial": sah, "maks_perangkat": 0 }),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let jumlah: i64 = sqlx::query_scalar("SELECT count(*) FROM serial_terdaftar")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(jumlah, 0);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn cabut_serial_dan_filter_daftar(db: PgPool) {
        let cookie = admin(&db).await;
        let tenant = tenant_baru(&db, &cookie, "p@x.id").await;
        let (_, dibuat) = panggil(&db, "POST", "/api/v1/admin/serial", json!({ "tenant_id": tenant, "serial": make_serial("T", "2030-01-31", &KUNCI_RAHASIA) }), Some(&cookie)).await;
        let id = dibuat["data"]["id"].as_str().unwrap().to_string();

        let (status, body) = panggil(
            &db,
            "POST",
            &format!("/api/v1/admin/serial/{id}/cabut"),
            json!({}),
            Some(&cookie),
        )
        .await;
        assert_eq!(
            (status, body["data"]["status"].as_str()),
            (StatusCode::OK, Some("dicabut"))
        );
        let (_, aktif) = panggil(
            &db,
            "GET",
            "/api/v1/admin/serial?status=aktif",
            json!(null),
            Some(&cookie),
        )
        .await;
        let (_, dicabut) = panggil(
            &db,
            "GET",
            &format!("/api/v1/admin/serial?status=dicabut&tenant_id={tenant}"),
            json!(null),
            Some(&cookie),
        )
        .await;
        assert_eq!(
            (
                aktif["data"].as_array().unwrap().len(),
                dicabut["data"].as_array().unwrap().len()
            ),
            (0, 1)
        );

        let (status, _) = panggil(
            &db,
            "POST",
            &format!("/api/v1/admin/serial/{}/cabut", Uuid::nil()),
            json!({}),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = panggil(
            &db,
            "GET",
            "/api/v1/admin/serial?tenant_id=bukan-uuid",
            json!(null),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn buat_serial_menerbitkan_dan_mendaftarkan(db: PgPool) {
        let cookie = admin(&db).await;
        let tenant = tenant_baru(&db, &cookie, "p@x.id").await;
        let kirim = |body: Value, cookie: Option<String>, nyala: bool| {
            let mut state = AppState::baru(db.clone(), false);
            state.kunci_serial = ed25519_dalek::SigningKey::from_bytes(&KUNCI_RAHASIA)
                .verifying_key()
                .to_bytes();
            state.kunci_penerbit = nyala.then_some(KUNCI_RAHASIA);
            let app = crate::app(state, "/tidak-ada");
            async move {
                crate::tes_util::kirim_ke(
                    app,
                    "POST",
                    "/api/v1/admin/serial/buat",
                    body,
                    cookie.as_deref(),
                )
                .await
            }
        };
        let ok_body = json!({ "tenant_id": tenant, "nama_di_serial": "Warung Maju", "berakhir": "2030-01-31", "maks_perangkat": 2 });
        assert_eq!(
            kirim(ok_body.clone(), Some(cookie.clone()), false).await.0,
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(
            kirim(ok_body.clone(), None, true).await.0,
            StatusCode::UNAUTHORIZED
        );
        let (status, headers, body) = kirim(ok_body.clone(), Some(cookie.clone()), true).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(headers["cache-control"], "no-store");
        let serial = body["data"]["serial"].as_str().unwrap();
        // Serial hasil web sah menurut kunci publik aplikasi dan hanya hash-nya yang tersimpan.
        assert_eq!(
            parse_serial(
                serial,
                &ed25519_dalek::SigningKey::from_bytes(&KUNCI_RAHASIA)
                    .verifying_key()
                    .to_bytes()
            )
            .unwrap()
            .1,
            "2030-01-31"
        );
        let hash: String = sqlx::query_scalar("SELECT hash_serial FROM serial_terdaftar")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(hash, sha256_hex(serial));
        for buruk in [
            json!({"nama_di_serial": " ", "berakhir": "2030-01-31"}),
            json!({"nama_di_serial": "A", "berakhir": "31-01-2030"}),
            json!({"nama_di_serial": "A", "berakhir": "2030-02-31"}),
        ] {
            let mut b = ok_body.clone();
            b.as_object_mut()
                .unwrap()
                .extend(buruk.as_object().unwrap().clone());
            let st = kirim(b, Some(cookie.clone()), true).await.0;
            assert!(
                st == StatusCode::UNPROCESSABLE_ENTITY || st == StatusCode::BAD_REQUEST,
                "{st}"
            );
        }
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn satu_akun_dihubungkan_ke_banyak_usaha(db: PgPool) {
        let cookie = admin(&db).await;
        let tenant_a = tenant_baru(&db, &cookie, "p@x.id").await;
        buat_user(&db, "manajer@x.id", "manajer").await;
        let b = json!({ "nama": "Usaha Kedua", "email": "p@x.id", "akun_ada": true });
        let (status, body) = panggil(
            &db,
            "POST",
            "/api/v1/admin/tenant",
            b.clone(),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let (n, ): (i64,) = sqlx::query_as("SELECT count(*) FROM tenant_anggota a JOIN users u ON u.id = a.user_id WHERE u.email = 'p@x.id'").fetch_one(&db).await.unwrap();
        assert_eq!(n, 2);
        // Akun yang bukan pemilik (manajer, superadmin) atau tidak ada tidak bisa dihubungkan.
        for email in ["manajer@x.id", "admin@x.id", "tidak-ada@x.id"] {
            let jalur = format!("/api/v1/admin/tenant/{tenant_a}/pemilik");
            let (st, _) = panggil(
                &db,
                "POST",
                &jalur,
                json!({ "email": email }),
                Some(&cookie),
            )
            .await;
            assert_eq!(st, StatusCode::NOT_FOUND, "{email}");
        }
        let jalur = format!("/api/v1/admin/tenant/{tenant_a}/pemilik");
        assert_eq!(
            panggil(
                &db,
                "POST",
                &jalur,
                json!({ "email": "p@x.id" }),
                Some(&cookie)
            )
            .await
            .0,
            StatusCode::OK
        );
        // Pemilik biasa tidak boleh menghubungkan akun.
        buat_user(&db, "o@x.id", "owner").await;
        let owner_cookie = masuk(&db, "o@x.id").await;
        assert_eq!(
            panggil(
                &db,
                "POST",
                &jalur,
                json!({ "email": "p@x.id" }),
                Some(&owner_cookie)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            panggil(&db, "POST", &jalur, json!({ "email": "p@x.id" }), None)
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn tenant_bisa_dinonaktifkan_dan_hanya_yang_belum_berdata_bisa_dihapus(db: PgPool) {
        let cookie = admin(&db).await;
        let kosong = tenant_baru(&db, &cookie, "a@x.id").await;
        let berserial = tenant_baru(&db, &cookie, "b@x.id").await;
        let berdata = tenant_baru(&db, &cookie, "c@x.id").await;
        sqlx::query("INSERT INTO serial_terdaftar (tenant_id, hash_serial, nama_di_serial, berakhir) VALUES ($1::uuid, 'h-b', 'S', now() + interval '90 days'), ($2::uuid, 'h-c', 'S', now() + interval '90 days')")
            .bind(&berserial).bind(&berdata).execute(&db).await.unwrap();
        // Punya serial dan kantor (belum ada data) juga tidak bisa dihapus; punya serial tanpa kantor masih bisa.
        sqlx::query("INSERT INTO kantor (tenant_id, nama) VALUES ($1::uuid, 'Pusat')")
            .bind(&berserial)
            .execute(&db)
            .await
            .unwrap();
        let kantor_c: Uuid = sqlx::query_scalar(
            "INSERT INTO kantor (tenant_id, nama) VALUES ($1::uuid, 'Pusat') RETURNING id",
        )
        .bind(&berdata)
        .fetch_one(&db)
        .await
        .unwrap();
        sqlx::query("INSERT INTO data_sinkron (kantor_id, tabel, row_id, updated_at, data) VALUES ($1, 'products', 'p1', now(), '{}')").bind(kantor_c).execute(&db).await.unwrap();
        let (_, daftar) =
            panggil(&db, "GET", "/api/v1/admin/tenant", json!({}), Some(&cookie)).await;
        let bisa = |id: &str| {
            daftar["data"]
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["id"] == id)
                .unwrap()["bisa_dihapus"]
                .as_bool()
                .unwrap()
        };
        assert_eq!(
            (bisa(&kosong), bisa(&berserial), bisa(&berdata)),
            (true, false, false)
        );

        // Nonaktifkan dan aktifkan kembali: boleh untuk semua tenant, termasuk yang sudah berdata.
        let url = |id: &str| format!("/api/v1/admin/tenant/{id}");
        assert_eq!(
            panggil(
                &db,
                "PUT",
                &format!("{}/aktif", url(&berdata)),
                json!({ "aktif": false }),
                Some(&cookie)
            )
            .await
            .0,
            StatusCode::OK
        );
        let aktif: bool = sqlx::query_scalar("SELECT aktif FROM tenants WHERE id = $1::uuid")
            .bind(&berdata)
            .fetch_one(&db)
            .await
            .unwrap();
        assert!(!aktif);
        assert_eq!(
            panggil(
                &db,
                "PUT",
                &format!("{}/aktif", url(&berdata)),
                json!({ "aktif": true }),
                Some(&cookie)
            )
            .await
            .0,
            StatusCode::OK
        );

        // Yang punya serial atau data tidak bisa dihapus.
        for id in [&berserial, &berdata] {
            let (st, body) = panggil(&db, "DELETE", &url(id), json!({}), Some(&cookie)).await;
            assert_eq!(
                (st, body["error"]["kode"].as_str()),
                (StatusCode::CONFLICT, Some("TENANT_PUNYA_DATA")),
                "{body}"
            );
        }
        // Yang belum berdata terhapus; akun pemilik yang tidak punya tenant lain dinonaktifkan, bukan dihapus.
        let (st, body) = panggil(&db, "DELETE", &url(&kosong), json!({}), Some(&cookie)).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["akun_dinonaktifkan"], 1);
        let tenant_ada: i64 =
            sqlx::query_scalar("SELECT count(*) FROM tenants WHERE id = $1::uuid")
                .bind(&kosong)
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(tenant_ada, 0);
        // Akun pemilik tidak dihapus, hanya dinonaktifkan (tidak punya tenant lagi); akunnya masih ada.
        let aktif: bool = sqlx::query_scalar("SELECT aktif FROM users WHERE email = 'a@x.id'")
            .fetch_one(&db)
            .await
            .unwrap();
        assert!(!aktif);
        assert_eq!(
            panggil(&db, "DELETE", &url(&kosong), json!({}), Some(&cookie))
                .await
                .0,
            StatusCode::NOT_FOUND
        );
        let log: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE aksi IN ('tenant.hapus', 'tenant.nonaktif', 'tenant.aktif')").fetch_one(&db).await.unwrap();
        assert_eq!(log, 3);
        // Pemilik biasa tidak boleh.
        buat_user(&db, "pemilik@x.id", "owner").await;
        let owner = masuk(&db, "pemilik@x.id").await;
        assert_eq!(
            panggil(&db, "DELETE", &url(&berserial), json!({}), Some(&owner))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            panggil(
                &db,
                "PUT",
                &format!("{}/aktif", url(&berserial)),
                json!({ "aktif": false }),
                Some(&owner)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
    }
}
