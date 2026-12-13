# UsahaCentrall

Server pusat untuk aplikasi kasir **UsahaKu**: mengaktifkan perangkat dengan serial, menerima sinkron data dari tiap kantor, dan menampilkan laporan online per tenant. Rust (Axum, SQLx) + PostgreSQL, web Vue 3 + shadcn-vue, dikemas Docker.

```
server/      Rust (Axum + SQLx), biner `usaha-pusat`
web/         Vue 3 + Vite + Tailwind v4 + shadcn-vue
migrations/  Migrasi SQL (dijalankan server saat start)
docs/api/    Kontrak API per modul
dokumen/     Rencana dan arsitektur
```

## Persyaratan
Rust (stable), Node 22 + pnpm (`corepack enable`), Docker, dan **ssh-agent aktif** dengan akses ke repo [UsahaKu](https://gitlab.com/alfandy/usahaku) (dependensi `usahaku-protocol` ada di repo privat).

## Menjalankan untuk pengembangan

**1. Database** (compose bawaan tidak membuka port 5432, jadi pakai container terpisah):
```bash
docker run -d --name usaha-db -p 5432:5432 \
  -e POSTGRES_USER=usaha -e POSTGRES_PASSWORD=usaha -e POSTGRES_DB=usaha postgres:17
cp .env.example .env
```
Lalu isi `.env`: `DATABASE_URL=postgresql://usaha:usaha@localhost:5432/usaha`.

**2. Server** (port 3000, migrasi jalan otomatis):
```bash
cargo run --locked
```

**3. Web** (hot reload; `/api` dan `/health` diteruskan ke server):
```bash
cd web && pnpm install && pnpm dev
```

**4. Akun pertama:**
```bash
printf '%s\n' 'katasandi123' | cargo run --locked -- buat-superadmin admin@contoh.id
```
Login sebagai superadmin (`POST /api/v1/auth/login`), buat tenant dan pemilik lewat `POST /api/v1/admin/tenant`, lalu masuk di web dengan akun pemilik itu. Detail endpoint: [docs/api/](docs/api/).

Laporan butuh data sinkron. Kirim lewat `POST /api/v1/sinkron/push` dengan token perangkat (hasil `POST /api/v1/aktivasi`), atau isi tabel `data_sinkron` langsung dengan SQL.

## Tes dan pemeriksaan
```bash
export DATABASE_URL=postgresql://usaha:usaha@localhost:5432/usaha
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cd web && pnpm lint && pnpm test && pnpm build
```
Tes server memakai `#[sqlx::test]`: tiap tes membuat database sementara sendiri, jadi data dev tidak tersentuh.

## Docker
```bash
docker compose up --build        # pengembangan: build lokal, butuh ssh-agent
docker compose -f docker-compose.prod.yml up -d   # produksi: image jadi
```
Panduan deploy dan pindah hosting: [docs/deploy.md](docs/deploy.md).

## Konfigurasi
Semua lewat variabel lingkungan; daftar dan artinya ada di [.env.example](.env.example). Jangan commit `.env`.

## Berkontribusi
Alur Issue → branch → commit → MR ada di [CONTRIBUTING.md](CONTRIBUTING.md). Pekerjaan berikutnya di [ROADMAP.md](ROADMAP.md); riwayat di [CHANGELOG.md](CHANGELOG.md). Panduan untuk agen AI: [AGENTS.md](AGENTS.md).

## Dokumen
- Rencana, arsitektur, skema database: [dokumen/planning.md](dokumen/planning.md)
- Kontrak API: [API-CONTRACT.md](API-CONTRACT.md)
