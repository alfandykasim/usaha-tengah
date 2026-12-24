//! Tipe permintaan/respons endpoint perangkat (lintas repo), sesuai kontrak di repo server
//! pusat: `docs/api/lisensi.md` dan `docs/api/sinkron.md`. Nama field SAMA PERSIS dengan
//! kunci JSON di kontrak (bahasa Indonesia), supaya tidak ada pemetaan tersembunyi.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Awalan path semua endpoint perangkat.
pub const API_PREFIX: &str = "/api/v1";
/// Header versi skema database lokal (angka) dan versi aplikasi (semver).
pub const HEADER_SKEMA_VERSI: &str = "X-Skema-Versi";
pub const HEADER_APP_VERSI: &str = "X-App-Versi";
/// Batas baris per permintaan `POST /sinkron/push`.
pub const MAX_BARIS_PER_PUSH: usize = 500;

/// Kode galat yang stabil (`error.kode`); klien memakainya untuk logika.
pub mod kode {
    pub const SERIAL_TIDAK_VALID: &str = "SERIAL_TIDAK_VALID";
    pub const SERIAL_BELUM_TERDAFTAR: &str = "SERIAL_BELUM_TERDAFTAR";
    pub const SERIAL_DICABUT: &str = "SERIAL_DICABUT";
    pub const SERIAL_KEDALUWARSA: &str = "SERIAL_KEDALUWARSA";
    pub const SLOT_PENUH: &str = "SLOT_PENUH";
    pub const KANTOR_BUKAN_MILIK_TENANT: &str = "KANTOR_BUKAN_MILIK_TENANT";
    pub const APLIKASI_PERLU_DIPERBARUI: &str = "APLIKASI_PERLU_DIPERBARUI";
    pub const TABEL_TIDAK_DIKENAL: &str = "TABEL_TIDAK_DIKENAL";
    pub const KOLOM_GAMBAR_DILARANG: &str = "KOLOM_GAMBAR_DILARANG";
}

/// Amplop sukses: `{ "data": ... }`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Envelope<T> {
    pub data: T,
}

/// Amplop galat: `{ "error": { "kode", "pesan" } }`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ErrorEnvelope {
    pub error: ApiError,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApiError {
    pub kode: String,
    pub pesan: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Windows,
    Linux,
    Android,
}

/// `POST /aktivasi`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActivationRequest {
    /// Teks serial lengkap (`UK1.…`), persis seperti yang diisi di aplikasi.
    pub serial: String,
    pub device_id: String,
    pub nama_perangkat: String,
    pub platform: Platform,
    /// Gabung ke kantor yang sudah ada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kantor_id: Option<String>,
    /// Dipakai bila `kantor_id` kosong → kantor baru.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kantor_nama: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActivationResponse {
    /// String buram; disimpan klien apa adanya.
    pub token_perangkat: String,
    pub tenant: Ref,
    pub kantor: Ref,
    pub lisensi: Lisensi,
    pub slot: Slot,
}

/// Rujukan `{ id, nama }` (tenant atau kantor).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Ref {
    pub id: String,
    pub nama: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Lisensi {
    /// `YYYY-MM-DD`.
    pub berakhir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Slot {
    pub dipakai: u32,
    pub maks: u32,
}

/// `POST /sinkron/push` (maks `MAX_BARIS_PER_PUSH` baris).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PushRequest {
    pub batch_id: String,
    pub tabel: String,
    pub baris: Vec<SyncRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SyncRow {
    /// Disimpan sebagai teks di pusat.
    pub id: String,
    /// ISO 8601 UTC menurut kontrak. Catatan: kolom `updated_at` di database lokal berupa
    /// waktu lokal tanpa zona; konversinya dikerjakan di M20, bukan di crate ini.
    pub updated_at: String,
    pub dihapus: bool,
    /// Seluruh kolom baris, kecuali kolom gambar.
    pub data: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PushResponse {
    pub diterima: u32,
    pub dilewati: u32,
    pub ditolak: Vec<RejectedRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RejectedRow {
    pub id: String,
    pub kode: String,
}
