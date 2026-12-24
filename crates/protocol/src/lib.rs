//! Protokol bersama aplikasi UsahaKu dan server pusat (repo alfandy/usaha-tengah).
//! Tanpa SQLite dan tanpa jaringan: hanya tipe, konstanta, dan aturan murni, supaya
//! perbedaan pemahaman antara aplikasi dan server menjadi galat compile.
//! Kontrak tertulisnya ada di API-CONTRACT.md dan docs/api/ repo server pusat.
//!
//! Rilis dengan tag `protocol-vX.Y.Z`; server mengunci versinya.

pub mod api;
pub mod serial;
pub mod sync;

pub use sync::{is_image_cell, is_sync_table, keep_existing, IMAGE_COLUMNS, IMAGE_SETTING_IDS, SYNC_TABLES};
