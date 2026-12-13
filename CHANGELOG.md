# Catatan Perubahan — UsahaCentrall

## Belum dirilis

- **Dokumen:** rencana, kontrak API, dan alur kerja awal ditulis.
- **Dokumen:** teknologi ditetapkan: Rust (Axum, SQLx) + PostgreSQL, web Vue 3/shadcn-vue, dikemas Docker agar bisa pindah dari hosting gratis ke server sendiri; crate protokol bersama dengan aplikasi UsahaKu.
- **Server (P1):** kerangka monorepo: `server/` Rust (Axum) dengan `GET /health` dan penyajian web, `web/` Vue 3 + Vite + Tailwind v4 + shadcn-vue, Dockerfile, docker-compose, dan CI GitLab (tes, clippy, build image).
- **Database (P2):** skema PostgreSQL awal (users, sesi, tenant, kantor, serial, perangkat, data sinkron, log impersonate) di `migrations/`; server membaca `DATABASE_URL` dan menjalankan migrasi saat start.
- **Login (P3):** `POST /auth/login`, `POST /auth/logout`, `GET /auth/saya` (argon2, sesi di Postgres disimpan sebagai hash, cookie HttpOnly, batas 5 percobaan gagal per 15 menit); perintah `usaha-pusat buat-superadmin`; `GET /health` kini sesuai kontrak (JSON + cek database, 503 bila database mati).
- **CI/CD:** ditunda; `.gitlab-ci.yml` diganti nama menjadi `.gitlab-ci.yml.nonaktif` (isinya tetap, ganti nama lagi untuk mengaktifkan).
