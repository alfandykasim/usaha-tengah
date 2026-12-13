# AGENTS.md — Panduan Agen AI di Repositori UsahaCentrall

UsahaCentrall: server pusat untuk aplikasi **UsahaKu** (kasir & usaha kecil, offline-first). Menerbitkan serial key, menerima sinkron data dari tiap database kantor, dan menampilkan laporan online per tenant. Node.js + **Hono** (TypeScript) + Vue 3 + shadcn-vue, **PostgreSQL** (Drizzle) + **Better Auth**, dikemas **Docker** supaya bisa jalan di hosting gratis maupun server sendiri.

Repo pasangan: **UsahaKu** (`gitlab.com/alfandy/usahaku`). Kontrak API di repo ini adalah **satu-satunya sumber kebenaran**; UsahaKu hanya mengikuti.

## Aturan kerja
1. **Ikuti alur [CONTRIBUTING.md](CONTRIBUTING.md): Issue dulu.** Setiap pekerjaan → buat Issue GitLab, lalu branch `<jenis>/<no-issue>-<slug>` dari `main` terbaru. Jangan commit langsung ke `main`.
2. **Ambil pekerjaan dari [ROADMAP.md](ROADMAP.md)** (milestone aktif, butir teratas). Rincian di [dokumen/planning.md](dokumen/planning.md).
3. **Ubah endpoint = ubah kontrak.** Edit `docs/api/<modul>.md` (dan indeks di [API-CONTRACT.md](API-CONTRACT.md) bila modul baru) **di MR yang sama**. Perubahan yang merusak harus menaikkan versi API (`/api/v2`).
4. Setiap fitur/perbaikan dicatat di `CHANGELOG.md` (`## Belum dirilis`).
5. Teks UI, pesan error, commit, dan dokumen dalam bahasa Indonesia. Kode (nama variabel/fungsi) bahasa Inggris.
6. **Rahasia** (`DATABASE_URL`, `BETTER_AUTH_SECRET`, `DEVICE_JWT_SECRET`) hanya di variabel lingkungan; jangan di-commit. Nama variabel ada di `.env.example`.
7. **Portabel:** ikuti aturan di [dokumen/planning.md](dokumen/planning.md) bagian 3.1 (hanya Postgres standar, tanpa SDK vendor, satu image Docker, konfigurasi lewat variabel lingkungan).

## Peta dokumen
- Rencana, teknologi, arsitektur, skema database → [dokumen/planning.md](dokumen/planning.md)
- Kontrak API → [API-CONTRACT.md](API-CONTRACT.md), `docs/api/`
- Alur Git → [CONTRIBUTING.md](CONTRIBUTING.md)
