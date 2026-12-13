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

**Prinsip pemilihan:**
1. **Gratis dulu, tetapi tidak terkunci vendor.** Seluruh aplikasi = satu image Docker + satu PostgreSQL standar. Pindah dari hosting gratis ke server sendiri cukup mengganti variabel lingkungan dan domain.
2. **Ringan dan cepat.** Tanpa SSR dan tanpa kerangka berat; halaman laporan adalah SPA statis yang disajikan server yang sama.
3. **Tipe data dipakai bersama** oleh server dan web, supaya bagian-bagian aplikasi tidak saling salah paham.
4. **Mutakhir tetapi mapan**, bukan eksperimen.

| Hal | Pilihan | Alasan |
| :--- | :--- | :--- |
| Runtime | Node.js LTS | Ada di semua hosting dan mudah dikemas Docker. |
| Server | **Hono** (TypeScript) | Ringan; kode yang sama dapat berjalan di Node.js, Bun, Deno, Cloudflare Workers, Vercel, dan AWS Lambda; klien RPC bertipe otomatis untuk web. |
| Validasi & kontrak | **Zod** + OpenAPI otomatis (`@hono/zod-openapi`) | Spesifikasi API dibuat dari kode, jadi tidak bisa menyimpang dari kenyataan. |
| Database | **PostgreSQL standar** + **Drizzle ORM** (migrasi SQL di repo) | Hanya Postgres biasa, tanpa SDK khusus vendor; bisa di Neon, Supabase, atau Postgres di server sendiri. |
| Login web | **Better Auth** + plugin admin | Akun tersimpan di database sendiri (ikut pindah bersama datanya); plugin admin menyediakan peran dan **impersonate** bawaan. |
| Web | **Vue 3 + Vite + Tailwind CSS v4 + shadcn-vue** (Reka UI) | Tampilan modern dan ringan; grafik laporan memakai komponen chart shadcn-vue (Unovis). |
| Repo | Satu repo (monolit), pnpm workspace: `server/`, `web/` | Kontrak dan tipe di satu tempat. |
| Tes & mutu | Vitest, Biome | Ditetapkan final saat `P1`. |
| Kemasan | **Docker**: satu image (API + web) dan `docker-compose.yml` (app + Postgres) | Jalan di hosting mana pun dan di server sendiri. |
| Remote | GitLab `alfandy/usaha-tengah` | Sama seperti UsahaKu. |

**Perubahan dari rencana awal:** Express diganti Hono, Supabase Auth diganti Better Auth. Alasannya portabilitas: Supabase Auth hanya enak dipakai di Supabase, dan menjalankan Supabase sendiri di server lokal berat. Supabase tetap boleh dipakai sebagai **tempat Postgres gratis**.

### 3.1 Portabilitas (aturan wajib)

1. Semua konfigurasi lewat **variabel lingkungan** (`.env.example`); tidak ada alamat atau kunci di kode.
2. Hanya fitur PostgreSQL standar; tanpa SDK Supabase/Neon di kode.
3. Satu image Docker; tidak ada kode khusus platform (mis. fungsi serverless).
4. Migrasi database = berkas SQL di repo, jalan di Postgres mana pun.
5. **Pakai domain sendiri sejak hari pertama** (mis. `pusat.domainanda.com` diarahkan ke hosting). Aplikasi UsahaKu menyimpan *URL server pusat*; bila domain tetap, pindah hosting tidak mengubah apa pun di komputer pelanggan. Domain adalah satu-satunya biaya yang disarankan.

### 3.2 Tempat deploy (keadaan Desember 2026; syarat layanan bisa berubah, cek ulang sebelum dipakai)

| Tempat | Gratis? | Catatan |
| :--- | :--- | :--- |
| **Google Cloud Run** | Jatah bulanan besar (sekitar 2 juta permintaan), mati otomatis saat sepi | Butuh akun penagihan (kartu). Menerima image Docker apa adanya. |
| **Render** | Web service gratis | Tidur setelah ±15 menit sepi, bangun lambat. Mudah dipakai. |
| **Koyeb** | Satu layanan kecil (512 MB) | Laporan tentang perilaku tidur berbeda-beda; cek. |
| **Oracle Cloud (VM Always Free)** | VM selalu hidup | Daftar ketat; dikelola sendiri. |
| **Server sendiri** (mini PC, VPS, Raspberry Pi) | Biaya listrik/sewa | `docker compose up -d` + domain/tunnel. |
| Cloudflare Workers | Belum diuji | Batas CPU paket gratis perlu dicek untuk sinkron massal; bukan pilihan utama. |
| ~~Vercel Hobby~~ | **Tidak boleh** | Syarat Hobby hanya untuk pemakaian non-komersial; aplikasi ini komersial (jual lisensi). |
| Fly.io, Railway | Tidak lagi gratis penuh | Hanya kredit/uji coba. |

**Database gratis:** Neon (±1 GB per proyek, mati otomatis setelah 5 menit sepi, tidak di-pause mingguan) atau Supabase (±500 MB, bisa **di-pause** bila seminggu sepi). Saran awal: **Neon**; kode tidak berubah bila ganti. Kapasitas gratis habis bila pelanggan banyak; itulah saatnya pindah ke server sendiri atau paket berbayar.

### 3.3 Pindah dari hosting gratis ke server lokal

1. Siapkan mesin dengan Docker.
2. `pg_dump` dari database lama, lalu pulihkan ke Postgres di `docker-compose`.
3. Salin `.env` (ubah `DATABASE_URL` dan `BETTER_AUTH_URL`), jalankan `docker compose up -d`.
4. Arahkan domain ke server (A record atau tunnel); HTTPS lewat reverse proxy (dipilih saat `P10`).
5. Domain sama → aplikasi pelanggan tidak perlu diubah.

## 4. Arsitektur

```
Aplikasi UsahaKu (per kantor, offline-first)
   │  HTTPS + token perangkat, bila ada internet
   ▼
┌────────────── satu image Docker ──────────────┐
│ Hono (server/)  ─ Better Auth (/api/auth/*)   │──── PostgreSQL
│    └─ menyajikan web/ (build Vue)             │     (Neon / Supabase / lokal)
└────────────────────────────────────────────────┘
   ▲
   │ cookie sesi (satu domain dengan API)
Browser pemilik / superadmin
```

Struktur repo (setelah `P1`):

```
server/        Hono + TypeScript
web/           Vue 3 + Vite + shadcn-vue
drizzle/       migrasi SQL
Dockerfile, docker-compose.yml
docs/api/      kontrak per modul
dokumen/       rencana
```

## 5. Skema database (Postgres) — rencana `P2`

| Tabel | Isi |
| :--- | :--- |
| `user`, `session`, `account`, `verification` | Dikelola Better Auth. Plugin admin menambah `role`, status blokir, dan `impersonatedBy` di sesi. |
| `tenants` | `id`, `nama`, `dibuat_pada`, `aktif` |
| `tenant_anggota` | `user_id`, `tenant_id` (pemilik tenant); superadmin tidak terikat tenant |
| `kantor` | `id`, `tenant_id`, `nama`, `dibuat_pada` |
| `serial_keys` | `id`, `tenant_id`, `hash_key`, `maks_perangkat` (bawaan 1), `status` (`aktif`/`dicabut`), `catatan` |
| `perangkat` | `id`, `serial_key_id`, `kantor_id`, `device_id`, `nama`, `platform`, `terakhir_terlihat` |
| `data_sinkron` | PK `(kantor_id, tabel, row_id)`; `updated_at`, `dihapus`, `data jsonb`, `diterima_pada` |
| `status_sinkron` | per kantor: `terakhir_sinkron`, `skema_versi` |
| `impersonate_log` | `aktor`, `tenant_id`, `waktu` |

**Penyimpanan data sinkron:** tahap awal memakai **satu tabel generik `data_sinkron` dengan kolom `jsonb`**, karena skema UsahaKu sering berubah (migrasi hingga v40+) dan pusat tidak boleh rusak tiap ada kolom baru. Laporan dibuat lewat **view/fungsi SQL** di atas `data_sinkron` dengan indeks ekspresi untuk tabel inti laporan (`transactions`, `payments`, `sale_items`, `stock_moves`). Bila laporan melambat, tabel inti dipindah ke tabel bertipe tanpa mengubah kontrak.

**Keamanan akses:** klien (web maupun aplikasi) tidak pernah membaca database langsung; semua lewat server. Tiap kueri laporan **wajib** memakai `tenant_id` dari sesi, tidak pernah dari parameter, dan ada tes yang membuktikan tenant A tidak bisa membaca tenant B.

## 6. Alur utama

**Aktivasi:** admin membuat key → penjual memberikannya ke pelanggan → aplikasi: isi URL server + key → `POST /aktivasi` → token perangkat + kantor → tersimpan di aplikasi.

**Sinkron:** aplikasi mengantre baris `synced = 0` per tabel, mengirim bertahap (maks 500 baris) di latar belakang bila ada koneksi; server upsert idempoten (`updated_at` terbaru menang); aplikasi menandai terkirim. Gagal/timeout → coba lagi nanti; kasir tidak terganggu.

**Laporan:** pemilik login (Better Auth, cookie sesi) → Vue memanggil `/laporan/*` → server menentukan tenant dari akun → kueri gabungan atau per kantor.

**Impersonate:** superadmin memilih pemilik sebuah tenant → Better Auth membuat sesi **sebagai pemilik itu** yang bertanda `impersonatedBy` (bawaan berlaku 1 jam) → web menampilkan spanduk "Anda melihat sebagai …" dengan tombol berhenti → setiap mulai impersonate dicatat di `impersonate_log`.

## 7. Menjaga dua repo tetap sejalan

1. **Kontrak lintas repo hanya endpoint perangkat** (`/aktivasi`, `/lisensi/*`, `/sinkron/*`). Endpoint web (laporan, admin) bersifat internal; tipenya dibagi lewat klien RPC Hono dalam satu repo.
2. Kontrak ditulis di repo ini; UsahaKu mengikuti. Setelah `P1`, berkas **`openapi.json` dibuat dari kode** (Zod) dan di-commit; CI gagal bila tidak mutakhir. Berkas `docs/api/` menjelaskan aturannya.
3. Perubahan kontrak = Issue di kedua repo, saling tertaut (ID butir pasangan: `P4`/`P5` ↔ `M19`, `P6` ↔ `M20`, `P7`/`P8` ↔ `M21`, `P9` ↔ `M22`).
4. Versi API di path; versi skema aplikasi di header `X-Skema-Versi`; server menolak yang di luar rentang dengan `426`.
5. Daftar tabel sinkron resmi dipegang `server/` dan disalin ke `docs/api/sinkron.md` saat berubah.
6. Tes kontrak: contoh permintaan/respons di `docs/api/` dijadikan fixture tes server; aplikasi memakai fixture yang sama untuk server tiruan.

## 8. Keputusan terbuka

| Hal | Usulan sementara |
| :--- | :--- |
| Batas waktu tanpa verifikasi key | Aplikasi tetap penuh (offline-first); tentukan lagi bersama model bisnis (`J16` di UsahaKu). |
| Key kedaluwarsa / langganan | Belum; hanya `aktif`/`dicabut`. |
| Email (undangan, lupa kata sandi) | Tahap awal tanpa email: superadmin membuat akun pemilik dengan kata sandi sementara. Layanan email gratis ditambah kemudian. |
| Privasi data pelanggan di pusat | Perlu kebijakan dan persetujuan sebelum rilis ke pelanggan (`P11`). |
| Sinkron dua arah (pusat → kantor) | Tidak termasuk v1.0. |
| Pindah dari JSONB ke tabel bertipe | Bila laporan lambat. |
| Kapasitas database gratis | Pantau; pindah server sendiri bila mendekati batas. |
