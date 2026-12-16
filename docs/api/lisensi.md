# Lisensi & aktivasi (P5, P12)

Dokumen ini menjelaskan API v1. Alur desktop yang direncanakan memakai [Secret Key dan Personal Token](kredensial-sinkron.md).

Pasangan di UsahaKu: `M19`, `M23`. Aplikasi **sudah** punya lisensi serial offline (`UK1.`, ditandatangani Ed25519, diperiksa tanpa internet; lihat `crates/core/src/license.rs` di UsahaKu). Modul ini **menambah** aktivasi online untuk sinkron; tidak menggantikan pemeriksaan offline.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| POST | `/aktivasi` | Publik (rate limit ketat) | Menukar serial dengan token perangkat. `P5` |
| GET | `/lisensi/status` | Perangkat | Status serial, sisa slot, kantor terikat. `P5` |
| POST | `/lisensi/lepas` | Perangkat | Melepas perangkat ini dari serial (slot kosong lagi). `P5` |

## POST /aktivasi

Permintaan:
```json
{
  "serial": "UK1.… (teks serial lengkap, persis seperti yang diisi di aplikasi)",
  "device_id": "uuid dibuat aplikasi sekali",
  "nama_perangkat": "Kasir Depan",
  "platform": "windows|linux|android",
  "kantor_id": "uuid (opsional: gabung ke kantor yang sudah ada)",
  "kantor_nama": "Cabang Pusat (dipakai bila kantor_id kosong → kantor baru)"
}
```
Respons `201`:
```json
{ "data": {
  "token_perangkat": "string buram",
  "tenant": { "id": "uuid", "nama": "Warung Maju" },
  "kantor": { "id": "uuid", "nama": "Cabang Pusat" },
  "lisensi": { "berakhir": "2027-12-31" },
  "slot": { "dipakai": 1, "maks": 1 }
} }
```
Galat: `SERIAL_TIDAK_VALID` (400), `SERIAL_BELUM_TERDAFTAR` (404), `SERIAL_DICABUT` (403), `SERIAL_KEDALUWARSA` (403), `SLOT_PENUH` (409), `KANTOR_BUKAN_MILIK_TENANT` (403), `BATAS_KANTOR` (403, kantor baru melebihi batas paket), `PAKET_BERAKHIR` (403, paket tenant berakhir; hanya saat membuat kantor baru). Pasangan: alfandy/usahaku#126.

## GET /lisensi/status dan POST /lisensi/lepas

Header `Authorization: Bearer <token_perangkat>`. Token tidak ada, salah, atau sudah diganti/dilepas → `401` `TOKEN_TIDAK_VALID` (aplikasi diminta aktivasi ulang).

`GET /lisensi/status` → `200`:
```json
{ "data": {
  "status": "aktif|dicabut|kedaluwarsa",
  "tenant": { "id": "uuid", "nama": "Warung Maju" },
  "kantor": { "id": "uuid", "nama": "Cabang Pusat" },
  "lisensi": { "berakhir": "2027-12-31" },
  "slot": { "dipakai": 1, "maks": 1 }
} }
```
Serial yang dicabut atau kedaluwarsa tetap bisa dibaca statusnya (aplikasi perlu menampilkan alasannya); sinkron (`P6`) ditolak untuk status selain `aktif`.

`POST /lisensi/lepas` → `200 {"data":{}}`. Token mati dan slot kosong lagi; data yang sudah tersinkron tetap karena milik kantor.

## Aturan

- Server memeriksa **tanda tangan serial dengan kode yang sama** dengan aplikasi (crate `usahaku-protocol`). Tidak lolos → `SERIAL_TIDAK_VALID`.
- Serial sah tetapi belum didaftarkan admin ke sebuah tenant → `SERIAL_BELUM_TERDAFTAR`.
- **Batas perangkat ditegakkan hanya saat aktivasi.** Serial `UK1.` yang sudah ada boleh dipakai banyak perangkat dan tidak memuat batas, jadi batasnya diatur admin saat mendaftarkan serial (bawaan 1). Bentuk batas di dalam serial baru (`UK2.`) adalah keputusan terbuka (planning bagian 8).
- `device_id` sama + serial sama → token baru, **tidak** memakai slot kedua; token lama langsung mati. `kantor_id` kosong pada perangkat yang sudah terdaftar memakai kantornya semula.
- Kantor dan tenant mengikuti serial: `kantor_id` yang bukan milik tenant serial (atau tidak ada) → `KANTOR_BUKAN_MILIK_TENANT`; `kantor_id` bukan uuid, `device_id`/`nama_perangkat` kosong atau lebih dari 100 karakter → `422` `DATA_TIDAK_VALID`; `platform` di luar daftar → `400`.
- Serial milik tenant yang dinonaktifkan diperlakukan seperti dicabut. Batas perangkat dijaga dengan mengunci baris serial saat aktivasi, jadi aktivasi bersamaan tidak melewati batas.
- `/aktivasi` dibatasi **10 permintaan per menit per alamat IP** → `429` `TERLALU_SERING`. Aktivasi juga hanya berhasil untuk serial yang sudah didaftarkan admin, dan jumlah perangkat dibatasi slot.
- Serial mengikat perangkat ke **tenant**; data tersinkron mengikuti **kantor** (database), bukan serial.
- Token perangkat berupa string acak buram; server hanya menyimpan hash-nya dan dapat mencabutnya. Klien menyimpannya apa adanya.
- **Offline-first:** bila server tidak terjangkau, aplikasi tetap berjalan penuh dengan pemeriksaan serial offline yang sudah ada. Server hanya diperlukan untuk sinkron.
