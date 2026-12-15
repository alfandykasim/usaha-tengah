//! Ringkasan harian lewat email (butuh SMTP aktif dan opsi "ringkasan harian"): superadmin menerima daftar
//! "Perlu perhatian"; pemilik menerima barang yang menipis dan kantor yang belum mengirim data > 24 jam.
//! Satu email per akun per hari (tanggal WIB); tanpa isi tidak ada email.
use std::time::Duration;

use serde_json::Value;
use sqlx::types::time::Date;
use uuid::Uuid;

use crate::{
    api::ApiError,
    email::{kirim, muat},
    laporan::SQL_STOK,
    pantau::daftar_notifikasi,
    AppState,
};

const JAM_KIRIM_WIB: i32 = 7;

async fn isi_pemilik(s: &AppState, user: Uuid) -> Result<Vec<String>, ApiError> {
    let usaha: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT t.id, t.nama FROM tenants t JOIN tenant_anggota a ON a.tenant_id = t.id WHERE a.user_id = $1 AND t.aktif ORDER BY t.nama",
    )
    .bind(user)
    .fetch_all(&s.db)
    .await?;
    let mut baris = Vec::new();
    for (id, nama) in usaha {
        let stok: Value = sqlx::query_scalar(SQL_STOK).bind(vec![id]).bind(None::<Uuid>).fetch_one(&s.db).await?;
        for p in stok.as_array().into_iter().flatten().filter(|p| p["menipis"] == true) {
            baris.push(format!("{nama} · Stok {} tinggal {} (minimum {}).", p["nama"].as_str().unwrap_or("?"), p["stok"], p["min_stok"]));
        }
        let lambat: Vec<String> = sqlx::query_scalar(
            "SELECT k.nama FROM status_sinkron x JOIN kantor k ON k.id = x.kantor_id
             WHERE k.tenant_id = $1 AND x.terakhir_sinkron < now() - interval '24 hours' ORDER BY k.nama",
        )
        .bind(id)
        .fetch_all(&s.db)
        .await?;
        baris.extend(lambat.into_iter().map(|k| format!("{nama} · Kantor {k} belum mengirim data lebih dari 24 jam.")));
    }
    Ok(baris)
}

/// Mengirim ringkasan yang belum terkirim hari ini bila jam WIB sudah ≥ `jam_mulai`; mengembalikan jumlah email terkirim.
pub async fn kirim_ringkasan(s: &AppState, jam_mulai: i32) -> Result<usize, ApiError> {
    let c = muat(s).await?;
    if !c.aktif || !c.notifikasi || c.host.is_empty() {
        return Ok(0);
    }
    let (jam, hari): (i32, Date) =
        sqlx::query_as("SELECT extract(hour FROM now() AT TIME ZONE 'Asia/Jakarta')::int, (now() AT TIME ZONE 'Asia/Jakarta')::date")
            .fetch_one(&s.db)
            .await?;
    if jam < jam_mulai {
        return Ok(0);
    }
    let akun: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT u.id, u.email, u.role FROM users u WHERE u.aktif AND u.role IN ('superadmin', 'owner')
           AND NOT EXISTS (SELECT 1 FROM notifikasi_terkirim n WHERE n.user_id = u.id AND n.tanggal = $1)",
    )
    .bind(hari)
    .fetch_all(&s.db)
    .await?;
    let admin = daftar_notifikasi(&s.db).await?;
    let mut terkirim = 0;
    for (id, email, peran) in akun {
        let baris: Vec<String> = if peran == "superadmin" {
            admin.as_array().into_iter().flatten().map(|n| format!("{} · {}", n["tenant"].as_str().unwrap_or(""), n["pesan"].as_str().unwrap_or(""))).collect()
        } else {
            isi_pemilik(s, id).await?
        };
        if !baris.is_empty() {
            let isi = format!("Ringkasan harian UsahaKu:\n\n- {}\n\nBuka {} untuk rinciannya.\n", baris.join("\n- "), c.url_publik);
            if let Err(e) = kirim(&c, &email, "Ringkasan harian UsahaKu", isi).await {
                tracing::warn!("ringkasan harian gagal: {e}");
                continue; // dicoba lagi pada putaran berikutnya
            }
            terkirim += 1;
        }
        sqlx::query("INSERT INTO notifikasi_terkirim (user_id, tanggal) VALUES ($1, $2) ON CONFLICT DO NOTHING").bind(id).bind(hari).execute(&s.db).await?;
    }
    Ok(terkirim)
}

/// Latar belakang: memeriksa tiap 30 menit.
/// shortcut: satu proses; bila server dijalankan lebih dari satu instance, tabel `notifikasi_terkirim` mencegah ganda hanya sebagian (cek dan kirim tidak atomik).
pub async fn jalankan(s: AppState) {
    tokio::time::sleep(Duration::from_secs(60)).await;
    loop {
        if let Err(e) = kirim_ringkasan(&s, JAM_KIRIM_WIB).await {
            tracing::warn!("ringkasan harian: pemeriksaan gagal ({e:?})");
        }
        tokio::time::sleep(Duration::from_secs(1800)).await;
    }
}
