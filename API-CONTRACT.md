# Kontrak API (API-CONTRACT.md) — UsahaCentrall

Sumber kebenaran antarmuka antara **server pusat** (repo ini) dan **aplikasi UsahaKu**. Repo UsahaKu tidak boleh punya versi sendiri; bila beda, versi di sini yang benar. Status: **draf** (belum ada kode server; diperbarui di tiap MR yang menyentuh endpoint).

Setelah `P1`, berkas `openapi.json` dibuat otomatis dari kode (skema Zod) dan menjadi sumber kebenaran bagi mesin; dokumen ini tetap menjelaskan aturan dan alasannya.

**Dua jenis endpoint:**
- **Lintas repo** (kontrak dengan UsahaKu): `/aktivasi`, `/lisensi/*`, `/sinkron/*`. Perubahan di sini wajib Issue pasangan di UsahaKu.
- **Internal** (web ↔ server, satu repo): `/laporan/*`, `/kantor`, `/admin/*`. Tipenya dibagi lewat klien RPC Hono, jadi UsahaKu tidak memakainya.

## Konvensi

- **Base URL:** `https://<host>/api/v1` (host diisi pengguna di aplikasi sebagai "URL server pusat"; tanpa garis miring di akhir). Pakai domain sendiri agar pindah hosting tidak mengubah URL.
- **Format:** JSON UTF-8, `Content-Type: application/json`. Tanggal/waktu **ISO 8601 UTC** (`2026-12-13T08:30:00Z`). Uang dalam **rupiah bulat** (integer).
- **Versi API** ada di path. Perubahan yang merusak (hapus/ubah nama/ubah arti) → `/api/v2`; `v1` tetap hidup sampai semua klien pindah. Menambah kolom/endpoint tidak menaikkan versi.
- **Versi aplikasi** dikirim klien di header `X-Skema-Versi: <angka>` (versi skema database lokal UsahaKu) dan `X-App-Versi: <semver>`. Bila terlalu lama atau terlalu baru → `426` `APLIKASI_PERLU_DIPERBARUI`.

### Autentikasi (dua jenis)

| Pemanggil | Cara | Dipakai untuk |
| :--- | :--- | :--- |
| Perangkat UsahaKu | `Authorization: Bearer <token_perangkat>` (JWT buatan server, didapat dari aktivasi) | `/aktivasi` (tanpa token), `/lisensi/*`, `/sinkron/*` |
| Pengguna web | **Cookie sesi** (HttpOnly) dari Better Auth; login lewat `/api/auth/*` pada domain yang sama | `/laporan/*`, `/kantor`, `/admin/*` |

- Peran pengguna web: `owner` (hanya tenantnya) dan `superadmin` (semua tenant).
- Rute `/api/auth/*` dikelola Better Auth dan **bukan** bagian dari kontrak dengan UsahaKu.
- **Impersonate:** superadmin memulai sesi *sebagai pemilik sebuah tenant* (sesi bertanda `impersonatedBy`, bawaan berlaku 1 jam) lewat fitur admin Better Auth. Sepanjang sesi itu server memperlakukannya seperti `owner` tenant tersebut. Mulai impersonate dicatat di log. Tidak ada header khusus.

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
| 401 | Token/sesi tidak ada atau kedaluwarsa |
| 403 | Tidak berhak (peran/tenant salah, key dicabut) |
| 404 | Tidak ditemukan |
| 409 | Bentrok (mis. slot perangkat penuh) |
| 422 | Isi tidak valid |
| 426 | Aplikasi perlu diperbarui |
| 429 | Terlalu sering (rate limit) |
| 500 | Galat server |

### Healthcheck

`GET /health` (tanpa autentikasi, di luar `/api/v1`) → `200 {"data":{"status":"ok","db":"ok"}}`. Menjalankan satu kueri ringan ke database; juga dipakai penjadwal agar layanan gratis tidak tidur atau database tidak ter-pause.

## Indeks modul

| Modul | Berkas | Pemanggil | Sifat |
| :--- | :--- | :--- | :--- |
| Lisensi & aktivasi | [docs/api/lisensi.md](docs/api/lisensi.md) | Perangkat | Lintas repo |
| Sinkron data | [docs/api/sinkron.md](docs/api/sinkron.md) | Perangkat | Lintas repo |
| Laporan | [docs/api/laporan.md](docs/api/laporan.md) | Web (owner/superadmin) | Internal |
| Admin | [docs/api/admin.md](docs/api/admin.md) | Web (superadmin) | Internal |
