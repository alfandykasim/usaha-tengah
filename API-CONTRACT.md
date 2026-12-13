# Kontrak API (API-CONTRACT.md) — UsahaCentrall

Sumber kebenaran antarmuka antara **server pusat** (repo ini) dan **aplikasi UsahaKu**. Repo UsahaKu tidak boleh punya versi sendiri; bila beda, versi di sini yang benar. Status: **draf** (belum ada kode server; diperbarui di tiap MR yang menyentuh endpoint).

## Konvensi

- **Base URL:** `https://<host>/api/v1` (host diisi pengguna di aplikasi sebagai "URL server pusat"; tanpa garis miring di akhir).
- **Format:** JSON UTF-8, `Content-Type: application/json`. Tanggal/waktu **ISO 8601 UTC** (`2026-12-13T08:30:00Z`). Uang dalam **rupiah bulat** (integer).
- **Versi API** ada di path. Perubahan yang merusak (hapus/ubah nama/ubah arti) → `/api/v2`; `v1` tetap hidup sampai semua klien pindah. Menambah kolom/endpoint tidak menaikkan versi.
- **Versi aplikasi** dikirim klien di header `X-Skema-Versi: <angka>` (versi skema database lokal UsahaKu) dan `X-App-Versi: <semver>`. Bila terlalu lama atau terlalu baru → `426` `APLIKASI_PERLU_DIPERBARUI`.

### Autentikasi (dua jenis)

| Pemanggil | Header | Dipakai untuk |
| :--- | :--- | :--- |
| Perangkat UsahaKu | `Authorization: Bearer <token_perangkat>` (JWT buatan server, didapat dari aktivasi) | `/aktivasi` (tanpa token), `/lisensi/*`, `/sinkron/*` |
| Pengguna web | `Authorization: Bearer <access_token Supabase Auth>` | `/laporan/*`, `/kantor`, `/admin/*` |

- Peran pengguna web: `owner` (hanya tenantnya) dan `superadmin` (semua tenant).
- **Impersonate:** superadmin menambah header `X-Impersonate-Tenant: <tenant_id>`; server memperlakukannya seperti `owner` tenant itu dan mencatat ke log. Header ini diabaikan/ditolak (`403`) untuk peran lain.

### Amplop respons

Sukses:
```json
{ "data": { } }
```
Galat:
```json
{ "error": { "kode": "KEY_TIDAK_VALID", "pesan": "Serial key tidak dikenal." } }
```
- `kode` huruf besar bergaris bawah, stabil (dipakai klien untuk logika); `pesan` bahasa Indonesia untuk ditampilkan ke pengguna.

### Kode status

| Status | Arti |
| :--- | :--- |
| 200 / 201 | Berhasil / dibuat |
| 400 | Permintaan salah bentuk |
| 401 | Token tidak ada/kedaluwarsa |
| 403 | Tidak berhak (peran/tenant salah, key dicabut) |
| 404 | Tidak ditemukan |
| 409 | Bentrok (mis. slot perangkat penuh) |
| 422 | Isi tidak valid |
| 426 | Aplikasi perlu diperbarui |
| 429 | Terlalu sering (rate limit) |
| 500 | Galat server |

### Healthcheck

`GET /health` (tanpa autentikasi, di luar `/api/v1`) → `200 {"data":{"status":"ok","db":"ok"}}`. Menjalankan satu kueri ringan ke database; juga dipakai penjadwal agar layanan gratis tidak tidur/ter-pause.

## Indeks modul

| Modul | Berkas | Pemanggil |
| :--- | :--- | :--- |
| Lisensi & aktivasi | [docs/api/lisensi.md](docs/api/lisensi.md) | Perangkat |
| Sinkron data | [docs/api/sinkron.md](docs/api/sinkron.md) | Perangkat |
| Laporan | [docs/api/laporan.md](docs/api/laporan.md) | Web (owner/superadmin) |
| Admin | [docs/api/admin.md](docs/api/admin.md) | Web (superadmin) |
