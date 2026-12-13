# Rencana (planning.md) — UsahaCentrall

Rencana induk server pusat UsahaKu. Antrean kerja ada di [ROADMAP.md](../ROADMAP.md); kontrak antarmuka di [API-CONTRACT.md](../API-CONTRACT.md). Rencana sisi aplikasi ada di repo UsahaKu (`dokumen/planning.md` bagian 5.1, butir `M18`–`M22`).

## 1. Tujuan

1. Menerbitkan **serial key** untuk tiap aplikasi UsahaKu yang terjual.
2. Menerima **sinkron data** dari tiap database kantor (satu arah, kantor → pusat) tanpa mengganggu kasir.
3. Menampilkan **laporan online** per kantor atau gabungan bagi pemilik tenant.
4. Memberi **superadmin** (penjual) akses ke semua tenant lewat **impersonate** yang tercatat.

Bukan tujuan tahap ini: sinkron dua arah dari pusat ke kantor, pembayaran/langganan, penyimpanan gambar unggahan.

## 2. Istilah

| Istilah | Arti |
| :--- | :--- |
| Tenant | Satu pelanggan (pemilik usaha). Punya 1 atau lebih kantor. |
| Kantor | Satu database sumber UsahaKu (SQLite, atau MySQL bersama untuk beberapa perangkat). Lima kantor = lima sinkron terpisah. |
| Perangkat | Satu pemasangan aplikasi (exe/Android/Linux). |
| Serial key | Kunci aktivasi, terikat ke tenant, dengan batas jumlah perangkat. |
| Owner / superadmin | Peran pengguna web. |

## 3. Teknologi dan keputusan

| Hal | Keputusan | Alasan |
| :--- | :--- | :--- |
| Server | Node.js 22 + Express, **monolit** | Express juga menyajikan hasil build Vue. |
| Bahasa | **TypeScript** | Bentuk data kontrak terjaga. |
| Tampilan | **Vue 3 + Vite + shadcn-vue** (Tailwind) | Sesuai permintaan. |
| Database | **Supabase Postgres** | Laporan butuh agregasi/join; SQL cocok. |
| Login web | **Supabase Auth**; peran di tabel `profiles` | Tidak membuat sistem login sendiri. |
| Token perangkat | JWT buatan server (`DEVICE_JWT_SECRET`) | Perangkat bukan pengguna; tidak memakai Supabase Auth. |
| Akses data | Web **tidak** membaca Supabase langsung; semua lewat Express | Satu pintu untuk pengecekan tenant dan log. Tabel tetap diberi RLS sebagai pagar kedua. |
| Hosting | **Render** (web service gratis) | Express berjalan sebagai server biasa; Vercel serverless kurang cocok untuk tulis massal. |
| Repo | Satu repo: `server/` dan `web/` | Monolit, kontrak satu tempat. |
| Remote | GitLab `alfandy/usaha-tengah` | Sama seperti UsahaKu. |

### Catatan batas layanan gratis (verifikasi lagi saat deploy; syarat bisa berubah)
- **Supabase gratis:** proyek bisa **di-pause bila lama tidak aktif** (sekitar 7 hari) dan ruang database terbatas (±500 MB). Mitigasi: penjadwal memanggil `/health` (yang menyentuh database) berkala (`P10`). Pelanggan nyata → naik ke paket berbayar.
- **Render gratis:** layanan **tidur saat idle** dan butuh puluhan detik untuk bangun. Aman untuk sinkron latar belakang dan laporan; klien harus punya batas waktu (timeout) dan coba ulang.

## 4. Arsitektur

```
Aplikasi UsahaKu (per kantor, offline-first)
   │  HTTPS, token perangkat, bila ada internet
   ▼
Express (server/) ──── Supabase Postgres (data, RLS)
   ▲   └── menyajikan web/ (Vue build)
   │  token Supabase Auth
Browser pemilik / superadmin ── Supabase Auth (login)
```

Struktur repo (setelah `P1`):

```
server/   Express + TypeScript (routes, services, db, middleware)
web/      Vue 3 + Vite + shadcn-vue
supabase/ migrasi SQL (migrations/)
docs/api/ kontrak per modul
dokumen/  rencana
```

## 5. Skema database (Postgres) — rencana `P2`

| Tabel | Isi |
| :--- | :--- |
| `tenants` | `id`, `nama`, `dibuat_pada`, `aktif` |
| `profiles` | `user_id` → `auth.users`, `tenant_id` (null untuk superadmin), `role` (`owner`/`superadmin`) |
| `kantor` | `id`, `tenant_id`, `nama`, `dibuat_pada` |
| `serial_keys` | `id`, `tenant_id`, `hash_key`, `maks_perangkat` (bawaan 1), `status` (`aktif`/`dicabut`), `catatan` |
| `perangkat` | `id`, `serial_key_id`, `kantor_id`, `device_id`, `nama`, `platform`, `terakhir_terlihat` |
| `data_sinkron` | PK `(kantor_id, tabel, row_id)`; `updated_at`, `dihapus`, `data jsonb`, `diterima_pada` |
| `status_sinkron` | per kantor: `terakhir_sinkron`, `skema_versi` |
| `impersonate_log` | `aktor`, `tenant_id`, `path`, `waktu` |

**Keputusan penyimpanan data sinkron:** tahap awal memakai **satu tabel generik `data_sinkron` dengan kolom `jsonb`**, karena skema UsahaKu sering berubah (migrasi hingga v40+) dan pusat tidak boleh rusak tiap ada kolom baru. Laporan dibuat lewat **view/fungsi SQL** di atas `data_sinkron` dengan indeks ekspresi untuk tabel inti laporan (`transactions`, `payments`, `sale_items`, `stock_moves`). Bila laporan melambat, tabel inti dipindah ke tabel bertipe (butir terpisah, tanpa mengubah kontrak).

RLS: semua tabel aktif RLS, tanpa kebijakan untuk peran anon; Express memakai koneksi server. Kebijakan baca per tenant ditambahkan bila suatu hari web membaca langsung.

## 6. Alur utama

**Aktivasi:** admin membuat key → penjual memberikannya ke pelanggan → aplikasi: isi URL server + key → `POST /aktivasi` → token perangkat + kantor → tersimpan di aplikasi.

**Sinkron:** aplikasi mengantre baris `synced = 0` per tabel, mengirim bertahap (maks 500 baris) di latar belakang bila ada koneksi; server upsert idempoten (`updated_at` terbaru menang); aplikasi menandai terkirim. Gagal/timeout → coba lagi nanti; kasir tidak terganggu.

**Laporan:** pemilik login (Supabase Auth) → Vue memanggil `/laporan/*` → Express menentukan tenant dari akun → kueri gabungan atau per kantor.

**Impersonate:** superadmin memilih tenant → Vue mengirim `X-Impersonate-Tenant` → Express memperlakukannya sebagai owner tenant itu dan mencatat ke `impersonate_log`.

## 7. Menjaga dua repo tetap sejalan

1. Kontrak hanya ditulis di repo ini; UsahaKu mengikuti.
2. Perubahan kontrak = Issue di kedua repo, saling tertaut (ID butir pasangan: `P4`/`P5` ↔ `M19`, `P6` ↔ `M20`, `P7`/`P8` ↔ `M21`, `P9` ↔ `M22`).
3. Versi API di path; versi skema aplikasi di header `X-Skema-Versi`; server menolak yang di luar rentang dengan `426`.
4. Daftar tabel sinkron resmi dipegang `server/` dan disalin ke `docs/api/sinkron.md` saat berubah.
5. Tes kontrak: contoh permintaan/respons di `docs/api/` dijadikan fixture tes server; aplikasi memakai fixture yang sama untuk server tiruan.

## 8. Keputusan terbuka

| Hal | Usulan sementara |
| :--- | :--- |
| Batas waktu tanpa verifikasi key | Aplikasi tetap penuh (offline-first); tentukan lagi bersama model bisnis (`J16` di UsahaKu). |
| Key kedaluwarsa / langganan | Belum; hanya `aktif`/`dicabut`. |
| Privasi data pelanggan di pusat | Perlu kebijakan dan persetujuan sebelum rilis ke pelanggan (`P11`). |
| Sinkron dua arah (pusat → kantor) | Tidak termasuk v1.0. |
| Pindah dari JSONB ke tabel bertipe | Bila laporan lambat. |
