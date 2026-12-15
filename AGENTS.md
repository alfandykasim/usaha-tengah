# AGENTS.md — Panduan Agen AI di Repositori UsahaCentrall

UsahaCentrall: server pusat untuk aplikasi **UsahaKu** (kasir & usaha kecil, offline-first). Mengaktifkan perangkat dengan serial, menerima sinkron data dari tiap database kantor, dan menampilkan laporan online per tenant. **Rust (Axum, SQLx) + PostgreSQL**, web Vue 3 + IDDS (@idds/vue), dikemas **Docker** supaya bisa jalan di hosting gratis maupun server sendiri.

Aplikasi dan server memakai crate bersama **`usahaku-protocol`**; jangan menulis ulang tipe protokol di sini.

## Repo terkait
| Repo | Peran | Baca di sana bila pekerjaan menyentuh |
| :--- | :--- | :--- |
| [UsahaKu](https://gitlab.com/alfandy/usahaku) (Rust/Tauri) | Aplikasi kasir; klien yang mengaktifkan serial dan mengirim sinkron | lisensi → `crates/core/src/license.rs`; sinkron → `crates/core/src/sync.rs` dan daftar `SYNC_TABLES` di `crates/core/src/schema.rs`; rencana sisi aplikasi → `dokumen/planning.md` bagian 5.1 (butir `M18`–`M23`) |

Bila dokumen UsahaKu berbeda soal protokol, **kontrak di repo ini yang benar**. Pekerjaan yang menyentuh protokol → Issue pasangan di UsahaKu, saling sebut dengan `alfandy/usahaku#<no>`. Repo baru yang terhubung ditambahkan ke tabel ini di semua repo terkait.

## Aturan kerja
1. **Ikuti alur [CONTRIBUTING.md](CONTRIBUTING.md): Issue dulu.** Setiap pekerjaan → buat Issue GitLab, lalu branch `<jenis>/<no-issue>-<slug>` dari `main` terbaru. Jangan commit langsung ke `main`.
2. **Ambil pekerjaan dari [ROADMAP.md](ROADMAP.md)** (milestone aktif, butir teratas). Rincian di [dokumen/planning.md](dokumen/planning.md).
3. **Ubah endpoint = ubah kontrak.** Edit `docs/api/<modul>.md` (dan indeks di [API-CONTRACT.md](API-CONTRACT.md) bila modul baru) **di MR yang sama**. Perubahan yang merusak harus menaikkan versi API (`/api/v2`). Endpoint perangkat (`/aktivasi`, `/lisensi/*`, `/sinkron/*`) menyentuh aplikasi UsahaKu: buat Issue pasangan di sana.
4. Setiap fitur/perbaikan dicatat di `CHANGELOG.md` (`## Belum dirilis`).
5. Teks UI, pesan error, commit, dan dokumen dalam bahasa Indonesia. Kode (nama variabel/fungsi) bahasa Inggris.
6. **Rahasia** (`DATABASE_URL` dan sejenisnya) hanya di variabel lingkungan; jangan di-commit. Nama variabel ada di `.env.example`.
7. **Portabel:** ikuti aturan di [dokumen/planning.md](dokumen/planning.md) bagian 3.1 (hanya Postgres standar, tanpa SDK vendor, satu image Docker, konfigurasi lewat variabel lingkungan).
8. **Login adalah bagian paling sensitif** (dibuat sendiri): perubahan di `auth`/sesi wajib disertai tes keamanan (kata sandi salah, sesi kedaluwarsa, tenant A tidak bisa membaca tenant B, impersonate).

## Peta dokumen
- Rencana, teknologi, arsitektur, skema database → [dokumen/planning.md](dokumen/planning.md)
- Kontrak API → [API-CONTRACT.md](API-CONTRACT.md), `docs/api/`
- Keputusan arsitektur (ADR) → [docs/adr/](docs/adr/) — mulai dari `0001` (tenant, kantor, identitas sinkron)
- Alur Git → [CONTRIBUTING.md](CONTRIBUTING.md)
