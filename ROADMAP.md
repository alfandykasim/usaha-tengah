# Peta Jalan (ROADMAP.md) — UsahaCentrall

Daftar pekerjaan **yang belum selesai**, per milestone. Rincian ada di [dokumen/planning.md](dokumen/planning.md). 1 butir = 1 Issue = 1 branch = 1 Merge Request (lihat [CONTRIBUTING.md](CONTRIBUTING.md)).

Butir `P*` punya pasangan di repo UsahaKu (`M18`–`M22`). Pasangan dikerjakan **setelah** kontrak di repo ini disetujui.

```
v0.1  Fondasi: kerangka, database, login      ← milestone aktif
v0.2  Lisensi & sinkron (inti)
v0.3  Laporan online + superadmin
v1.0  Rilis ke pelanggan pertama
```

## Milestone v0.1 — Fondasi (aktif)
**Tujuan:** proyek bisa dijalankan lokal lewat Docker, terhubung ke PostgreSQL, dan pemilik bisa login.

- [ ] **`P1`** — Kerangka monorepo (pnpm): `server/` Hono + TypeScript, `web/` Vue 3 + Vite + Tailwind v4 + shadcn-vue, Dockerfile + docker-compose, lint, tes — pasangan UsahaKu: -
- [ ] **`P2`** — Database PostgreSQL: Drizzle + migrasi SQL, skema tenant/kantor/serial key/perangkat/data sinkron
- [ ] **`P3`** — Login web dengan Better Auth (plugin admin: peran `owner` / `superadmin`)

## Milestone v0.2 — Lisensi & Sinkron
**Tujuan:** aplikasi UsahaKu bisa diaktifkan dengan serial key dan mengirim data.

- [ ] **`P4`** — Admin: kelola tenant dan buat/cabut serial key — pasangan `M19`
- [ ] **`P5`** — Aktivasi perangkat dan token perangkat (`/api/v1/aktivasi`) — pasangan `M19`
- [ ] **`P6`** — Sinkron masuk (`/api/v1/sinkron/push`), idempoten, per kantor — pasangan `M20`

## Milestone v0.3 — Laporan & Superadmin
- [ ] **`P7`** — API laporan: ringkasan, penjualan, kas, stok; per kantor atau gabungan — pasangan `M21`
- [ ] **`P8`** — Halaman laporan pemilik (Vue) — pasangan `M21`
- [ ] **`P9`** — Superadmin: lihat semua tenant lewat impersonate + log — pasangan `M22`

## Milestone v1.0 — Rilis
- [ ] **`P10`** — Deploy gratis pertama dengan domain sendiri + CI GitLab + panduan pindah ke server lokal (`docker compose`)
- [ ] **`P11`** — Pengerasan: rate limit, audit log, backup database, pemantauan galat, kebijakan privasi
