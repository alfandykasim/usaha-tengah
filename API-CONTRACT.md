# Kontrak API (API-CONTRACT.md) — UsahaCentrall

Sumber kebenaran antarmuka antara **server pusat** (repo ini) dan **aplikasi UsahaKu**. Repo UsahaKu tidak boleh punya versi sendiri; bila beda, versi di sini yang benar. Status: **draf** (belum ada kode server; diperbarui di tiap MR yang menyentuh endpoint).

**Sumber kebenaran kode:** tipe permintaan/respons endpoint perangkat ada di crate **`usahaku-protocol`** (dipakai aplikasi dan server). Setelah `P1`, berkas `openapi.json` dibuat otomatis dari kode (utoipa) dan menjadi sumber kebenaran bagi mesin; dokumen ini tetap menjelaskan aturan dan alasannya.

**Dua jenis endpoint:**
- **Lintas repo** (kontrak dengan UsahaKu): `/aktivasi`, `/lisensi/*`, `/sinkron/*`. Perubahan di sini wajib Issue pasangan di UsahaKu.
- **Internal** (web ↔ server, satu repo): `/auth/*`, `/laporan/*`, `/kantor`, `/pengguna/*`, `/tenant/profil`, `/admin/*`. UsahaKu tidak memakainya; tipe TypeScript untuk web dibuat dari `openapi.json`.

## Konvensi

- **Base URL:** `https://<host>/api/v1` (host diisi pengguna di aplikasi sebagai "URL server pusat"; tanpa garis miring di akhir). Pakai domain sendiri agar pindah hosting tidak mengubah URL.
- **Format:** JSON UTF-8, `Content-Type: application/json`. Tanggal/waktu **ISO 8601 UTC** (`2026-12-13T08:30:00Z`); tanggal saja `YYYY-MM-DD`. Uang dalam **rupiah bulat** (integer).
- **Versi API** ada di path. Perubahan yang merusak (hapus/ubah nama/ubah arti) → `/api/v2`; `v1` tetap hidup sampai semua klien pindah. Menambah kolom/endpoint tidak menaikkan versi.
- **Versi aplikasi** dikirim klien di header `X-Skema-Versi: <angka>` (versi skema database lokal UsahaKu) dan `X-App-Versi: <semver>`. Bila terlalu lama atau terlalu baru → `426` `APLIKASI_PERLU_DIPERBARUI`.

### Autentikasi

| Pemanggil | Cara | Dipakai untuk |
| :--- | :--- | :--- |
| Perangkat UsahaKu | `Authorization: Bearer <token_perangkat>` (string buram yang didapat dari aktivasi; klien menyimpannya apa adanya) | `/aktivasi` (tanpa token), `/lisensi/*`, `/sinkron/*` |
| Desktop UsahaKu (laporan) | `Authorization: Bearer <personal_token>` dan `X-Secret-Key` | `/api/v2/sinkron/*` |
| Pengguna web | **Cookie sesi** (HttpOnly) dari `POST /auth/login`, pada domain yang sama dengan API | `/auth/*`, `/laporan/*`, `/kantor`, `/pengguna/*`, `/tenant/profil`, `/admin/*` |

- Peran pengguna web: `owner` (laporan dan pengelolaan pengguna tenant sendiri), `manajer` (laporan tenant sendiri), dan `superadmin` (pengelolaan pusat).
- **Impersonate:** superadmin memulai sesi *sebagai pemilik sebuah tenant* lewat `POST /admin/impersonate`. Sesi itu bertanda `impersonated_by`, berlaku 1 jam, dan tercatat di log. Sesi tersebut dapat membaca laporan tenant. Endpoint kelola pengguna dan ganti kata sandi menolaknya. Tidak ada header khusus.

### Amplop respons

Sukses:
```json
{ "data": { } }
```
Galat:
```json
{ "error": { "kode": "SERIAL_TIDAK_VALID", "pesan": "Serial tidak valid. Periksa lagi huruf dan angkanya." } }
```
- `kode` huruf besar bergaris bawah, stabil (dipakai klien untuk logika); `pesan` bahasa Indonesia untuk ditampilkan ke pengguna.

### Kode status

| Status | Arti |
| :--- | :--- |
| 200 / 201 | Berhasil / dibuat |
| 400 | Permintaan salah bentuk |
| 401 | Token/sesi tidak ada atau kedaluwarsa |
| 403 | Tidak berhak (peran/tenant salah, serial dicabut) |
| 404 | Tidak ditemukan |
| 409 | Bentrok (mis. slot perangkat penuh) |
| 422 | Isi tidak valid |
| 426 | Aplikasi perlu diperbarui |
| 429 | Terlalu sering (rate limit) |
| 500 | Galat server |

### Healthcheck

`GET /health` (tanpa autentikasi, di luar `/api/v1`) → `200 {"data":{"status":"ok","db":"ok"}}`. Menjalankan satu kueri ringan ke database; bila database tidak terjangkau → `503 {"data":{"status":"error","db":"error"}}`; juga dipakai penjadwal agar layanan gratis tidak tidur atau database tidak ter-pause.

## Indeks modul

| Modul | Berkas | Pemanggil | Sifat |
| :--- | :--- | :--- | :--- |
| Lisensi & aktivasi | [docs/api/lisensi.md](docs/api/lisensi.md) | Perangkat | Lintas repo |
| Kredensial & sinkron laporan | [docs/api/kredensial-sinkron.md](docs/api/kredensial-sinkron.md) | Desktop dan web pemilik | Lintas repo / internal |
| Sinkron data | [docs/api/sinkron.md](docs/api/sinkron.md) | Perangkat | Lintas repo |
| Pemasang pertama kali | [docs/api/pasang.md](docs/api/pasang.md) | Halaman instalasi | Internal |
| Login web | [docs/api/auth.md](docs/api/auth.md) | Web | Internal |
| Foto produk dari penyimpanan kantor | [docs/api/media.md](docs/api/media.md) | Perangkat (kirim pengaturan) dan web (baca) | Lintas repo |
| Antrean OCR plat parkir (**rancangan**, belum diimplementasi) | [docs/api/ocr-plat.md](docs/api/ocr-plat.md) | Perangkat | Lintas repo |
| Laporan | [docs/api/laporan.md](docs/api/laporan.md) | Web (pemilik, manajer, superadmin via impersonate) | Internal |
| Admin | [docs/api/admin.md](docs/api/admin.md) | Web (superadmin) | Internal |
| Landing page | [docs/api/landing.md](docs/api/landing.md) | Publik (baca), superadmin (ubah) | Internal |
| Identitas aplikasi (nama, deskripsi, logo) | [docs/api/aplikasi.md](docs/api/aplikasi.md) | Publik (baca), superadmin (ubah) | Internal |
| Pembaruan aplikasi (unggah dan cek versi installer) | [docs/api/pembaruan.md](docs/api/pembaruan.md) | Publik (cek, unduh), superadmin (unggah) | Lintas repo |
| Pengguna | [docs/api/pengguna.md](docs/api/pengguna.md) | Web (pemilik) | Internal |
| Profil tenant | [docs/api/pengaturan.md](docs/api/pengaturan.md) | Web (pemilik) | Internal |

## API v2 untuk sinkron desktop

Lihat [Kontrak Secret Key dan Personal Token](docs/api/kredensial-sinkron.md) untuk sinkron laporan opsional serta pengelolaan kredensial oleh pemilik.
