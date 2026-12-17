//! Tugas latar superadmin: cadangan database harian (7 terakhir disimpan di tabel `cadangan_otomatis`) dan email
//! peringatan bila ada galat atau metrik host di atas garis bahaya. Kontrak: docs/api/admin.md.
use std::time::Duration;

use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};

use crate::{
    admin::Superadmin,
    api::{ok, ApiError},
    audit::catat,
    batas::KlienIp,
    AppState,
};

const SIMPAN: i64 = 7;
/// shortcut: dump disimpan di database yang sama (melindungi dari salah hapus/pulih, bukan dari hilangnya database);
/// lewati bila dump > 100 MB, pindahkan ke penyimpanan objek bila database sudah sebesar itu.
const MAKS_BYTE: usize = 100 * 1024 * 1024;
const JEDA_EMAIL_MENIT: i64 = 60;
/// 36 sampel × 5 detik = 3 menit berturut-turut di atas garis bahaya.
const SAMPEL_BAHAYA: usize = 36;

/// Buat cadangan bila yang terakhir lebih tua dari 23 jam; sisakan 7 terbaru. `true` bila cadangan dibuat.
pub async fn cadangan_sekali(db: &sqlx::PgPool) -> Result<bool, ApiError> {
    let baru: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM cadangan_otomatis WHERE dibuat > now() - interval '23 hours')",
    )
    .fetch_one(db)
    .await?;
    if baru {
        return Ok(false);
    }
    let isi = crate::sistem::buat_dump(db).await?;
    if isi.len() > MAKS_BYTE {
        tracing::warn!(
            byte = isi.len(),
            "cadangan harian dilewati: dump terlalu besar untuk disimpan di database"
        );
        return Ok(false);
    }
    sqlx::query("INSERT INTO cadangan_otomatis (ukuran, isi) VALUES ($1, $2)")
        .bind(isi.len() as i64)
        .bind(&isi)
        .execute(db)
        .await?;
    sqlx::query("DELETE FROM cadangan_otomatis WHERE id NOT IN (SELECT id FROM cadangan_otomatis ORDER BY dibuat DESC LIMIT $1)")
        .bind(SIMPAN)
        .execute(db)
        .await?;
    tracing::info!(byte = isi.len(), "cadangan harian dibuat");
    Ok(true)
}

/// Peringatan yang perlu dikirim sekarang: (jenis, subjek, isi). Jenis yang terkirim < 60 menit lalu dilewati.
/// Galat: entri ERROR sejak peringatan galat terakhir (atau 1 jam terakhir).
pub async fn periksa(
    db: &sqlx::PgPool,
    bahaya: &[(&str, f64, u32)],
) -> Result<Vec<(String, String, String)>, ApiError> {
    let jeda = |jenis: &str| {
        sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM peringatan_terkirim WHERE jenis = $1 AND terakhir > now() - make_interval(mins => $2))",
        )
        .bind(jenis.to_string())
        .bind(JEDA_EMAIL_MENIT as i32)
        .fetch_one(db)
    };
    let mut hasil = vec![];
    if !jeda("galat").await? {
        let galat: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT to_char(waktu AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS'), sumber, left(pesan, 300) FROM log_sistem
             WHERE tingkat = 'ERROR' AND waktu > COALESCE((SELECT terakhir FROM peringatan_terkirim WHERE jenis = 'galat'), now() - interval '1 hour')
             ORDER BY id DESC LIMIT 10",
        )
        .fetch_all(db)
        .await?;
        if !galat.is_empty() {
            let baris: Vec<String> = galat
                .iter()
                .map(|(w, s, p)| format!("[{w} UTC] {s}: {p}"))
                .collect();
            hasil.push((
                "galat".into(),
                format!("[UsahaCentrall] {} galat server", galat.len()),
                format!(
                    "Galat terbaru di server (maks. 10):\n\n{}\n",
                    baris.join("\n")
                ),
            ));
        }
    }
    for (label, nilai, batas) in bahaya {
        let jenis = format!("metrik:{label}");
        if !jeda(&jenis).await? {
            hasil.push((
                jenis,
                format!("[UsahaCentrall] {label} di atas batas bahaya"),
                format!("{label} server {nilai}% selama 3 menit terakhir, di atas garis bahaya {batas}%.\n"),
            ));
        }
    }
    Ok(hasil)
}

async fn kirim_peringatan(s: &AppState) -> Result<usize, ApiError> {
    let c = crate::email::muat(s).await?;
    if !c.aktif {
        return Ok(0);
    }
    let daftar = periksa(&s.db, &crate::metrik::di_atas_bahaya(SAMPEL_BAHAYA)).await?;
    if daftar.is_empty() {
        return Ok(0);
    }
    let admin: Vec<String> =
        sqlx::query_scalar("SELECT email FROM users WHERE aktif AND role = 'superadmin'")
            .fetch_all(&s.db)
            .await?;
    let mut n = 0;
    for (jenis, subjek, isi) in daftar {
        let isi = format!(
            "{isi}\nBuka {}/ → Sistem & log untuk rinciannya.\n",
            c.url_publik.trim_end_matches('/')
        );
        for ke in &admin {
            // warn, bukan error: galat pengiriman tidak boleh memicu peringatan galat berikutnya.
            match crate::email::kirim(&c, ke, &subjek, isi.clone()).await {
                Ok(()) => n += 1,
                Err(e) => tracing::warn!("email peringatan gagal: {e}"),
            }
        }
        sqlx::query("INSERT INTO peringatan_terkirim (jenis, terakhir) VALUES ($1, now()) ON CONFLICT (jenis) DO UPDATE SET terakhir = now()")
            .bind(&jenis)
            .execute(&s.db)
            .await?;
    }
    Ok(n)
}

/// Latar belakang: peringatan tiap menit, cadangan diperiksa tiap jam (juga saat server baru menyala,
/// karena mesin bisa tidur saat sepi).
pub async fn jalankan(s: AppState) {
    tokio::time::sleep(Duration::from_secs(120)).await;
    let mut menit = 0u32;
    loop {
        if menit.is_multiple_of(60) {
            if let Err(e) = cadangan_sekali(&s.db).await {
                tracing::warn!("cadangan harian gagal ({e:?})");
            }
        }
        if let Err(e) = kirim_peringatan(&s).await {
            tracing::warn!("pemeriksaan peringatan gagal ({e:?})");
        }
        menit += 1;
        tokio::time::sleep(Duration::from_secs(60)).await;
    }
}

pub async fn daftar(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let v: Value = sqlx::query_scalar(
        "SELECT COALESCE(json_agg(json_build_object('id', id, 'dibuat', to_char(dibuat AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
           'ukuran', ukuran) ORDER BY dibuat DESC), '[]'::json) FROM cadangan_otomatis",
    )
    .fetch_one(&s.db)
    .await?;
    Ok(ok(json!({ "cadangan": v, "simpan": SIMPAN })))
}

pub async fn unduh(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let (isi, nama): (Vec<u8>, String) = sqlx::query_as(
        "SELECT isi, 'usaha-otomatis-' || to_char(dibuat AT TIME ZONE 'UTC', 'YYYYMMDDHH24MISS') || '.dump' FROM cadangan_otomatis WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or(ApiError::new(StatusCode::NOT_FOUND, "TIDAK_DITEMUKAN", "Cadangan tidak ditemukan."))?;
    catat(
        &s.db,
        Some(admin.user_id),
        "sistem.cadangan",
        None,
        json!({ "otomatis": id, "byte": isi.len() }),
        &ip,
    )
    .await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{nama}\""),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        isi,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::json;
    use sqlx::PgPool;

    use super::*;
    use crate::tes_util::*;

    #[sqlx::test(migrations = "../migrations")]
    async fn cadangan_harian_sekali_sehari_disimpan_tujuh_dan_bisa_diunduh(db: PgPool) {
        assert!(
            cadangan_sekali(&db).await.unwrap(),
            "cadangan pertama dibuat"
        );
        assert!(!cadangan_sekali(&db).await.unwrap(), "belum 23 jam");
        sqlx::query("UPDATE cadangan_otomatis SET dibuat = now() - interval '1 day'")
            .execute(&db)
            .await
            .unwrap();
        for i in 0..8 {
            sqlx::query("INSERT INTO cadangan_otomatis (dibuat, ukuran, isi) VALUES (now() - make_interval(days => 2 + $1), 1, 'x')")
                .bind(i)
                .execute(&db)
                .await
                .unwrap();
        }
        assert!(cadangan_sekali(&db).await.unwrap());
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM cadangan_otomatis")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(n, SIMPAN);

        buat_user(&db, "a@x.id", "superadmin").await;
        let p = buat_user(&db, "p@x.id", "owner").await;
        buat_tenant(&db, "W", p).await;
        let (admin, pemilik) = (masuk(&db, "a@x.id").await, masuk(&db, "p@x.id").await);
        let (st, _, b) = kirim(
            &db,
            "GET",
            "/api/v1/admin/sistem/cadangan/otomatis",
            json!(null),
            Some(&admin),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let id = b["data"]["cadangan"][0]["id"].as_i64().unwrap();
        assert!(b["data"]["cadangan"][0]["ukuran"].as_i64().unwrap() > 5);
        let url = format!("/api/v1/admin/sistem/cadangan/otomatis/{id}");
        assert_eq!(
            kirim(&db, "GET", &url, json!(null), Some(&pemilik)).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            kirim(&db, "GET", &url, json!(null), Some(&admin)).await.0,
            StatusCode::OK
        );
        let audit: i64 =
            sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE aksi = 'sistem.cadangan'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(audit, 1);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn peringatan_galat_dan_metrik_dengan_jeda_per_jenis(db: PgPool) {
        assert!(periksa(&db, &[]).await.unwrap().is_empty());
        sqlx::query("INSERT INTO log_sistem (tingkat, sumber, pesan) VALUES ('ERROR', 'panic', 'boom'), ('WARN', 'x', 'lambat')")
            .execute(&db)
            .await
            .unwrap();
        let p = periksa(&db, &[("CPU", 92.0, 85)]).await.unwrap();
        let jenis: Vec<&str> = p.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(jenis, ["galat", "metrik:CPU"]);
        assert!(p[0].2.contains("panic: boom") && !p[0].2.contains("lambat"));
        sqlx::query(
            "INSERT INTO peringatan_terkirim VALUES ('galat', now()), ('metrik:CPU', now())",
        )
        .execute(&db)
        .await
        .unwrap();
        assert!(
            periksa(&db, &[("CPU", 92.0, 85)]).await.unwrap().is_empty(),
            "masih dalam jeda"
        );
        // Jeda lewat: galat lama yang sudah dilaporkan tidak dikirim ulang.
        sqlx::query("UPDATE peringatan_terkirim SET terakhir = now() - interval '2 hours'")
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("UPDATE log_sistem SET waktu = now() - interval '3 hours'")
            .execute(&db)
            .await
            .unwrap();
        let p = periksa(&db, &[("CPU", 92.0, 85)]).await.unwrap();
        assert_eq!(
            p.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(),
            ["metrik:CPU"]
        );
    }
}
