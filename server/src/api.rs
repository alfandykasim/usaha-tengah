//! Amplop respons sesuai API-CONTRACT.md: `{"data": …}` atau `{"error": {"kode", "pesan"}}`.
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use serde_json::json;

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    pub(crate) kode: &'static str,
    pesan: &'static str,
}

impl ApiError {
    pub const fn new(status: StatusCode, kode: &'static str, pesan: &'static str) -> Self {
        Self {
            status,
            kode,
            pesan,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({ "error": { "kode": self.kode, "pesan": self.pesan } });
        (self.status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        if e.as_database_error()
            .is_some_and(|d| d.constraint() == Some("kantor_nama_unik"))
        {
            return Self::new(
                StatusCode::CONFLICT,
                "NAMA_KANTOR_SUDAH_ADA",
                "Nama kantor sudah dipakai di usaha ini. Gunakan nama lain.",
            );
        }
        tracing::error!("galat database: {e}");
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "GALAT_SERVER",
            "Terjadi kesalahan di server. Coba lagi nanti.",
        )
    }
}

pub fn ok<T: Serialize>(data: T) -> Json<serde_json::Value> {
    Json(json!({ "data": data }))
}

pub const TIDAK_DITEMUKAN: ApiError = ApiError::new(
    StatusCode::NOT_FOUND,
    "TIDAK_DITEMUKAN",
    "Alamat tidak ditemukan.",
);
pub const GALAT_SERVER: ApiError = ApiError::new(
    StatusCode::INTERNAL_SERVER_ERROR,
    "GALAT_SERVER",
    "Terjadi kesalahan di server. Coba lagi nanti.",
);
pub const PERMINTAAN_SALAH: ApiError = ApiError::new(
    StatusCode::BAD_REQUEST,
    "PERMINTAAN_SALAH",
    "Permintaan tidak dapat dibaca.",
);
pub const DATA_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "DATA_TIDAK_VALID",
    "Isi tidak valid. Periksa lagi isian Anda.",
);
pub const SERIAL_TIDAK_VALID: ApiError = ApiError::new(
    StatusCode::BAD_REQUEST,
    usahaku_protocol::api::kode::SERIAL_TIDAK_VALID,
    "Serial tidak valid. Periksa lagi huruf dan angkanya.",
);
pub const DILARANG: ApiError = ApiError::new(
    StatusCode::FORBIDDEN,
    "DILARANG",
    "Anda tidak berhak mengakses ini.",
);
