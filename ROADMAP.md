# Peta Jalan (ROADMAP.md) — UsahaCentrall

Daftar pekerjaan **yang belum selesai**, per milestone. Rincian ada di [dokumen/planning.md](dokumen/planning.md). 1 butir = 1 Issue = 1 branch = 1 Merge Request (lihat [CONTRIBUTING.md](CONTRIBUTING.md)).

Butir `P*` punya pasangan di repo UsahaKu (`M18`–`M23`). Pasangan dikerjakan **setelah** kontrak di repo ini disetujui.

```
v0.1  Fondasi: kerangka, database, login      ← milestone aktif
v0.2  Lisensi & sinkron (inti)
v0.3  Laporan online + superadmin
v1.0  Rilis ke pelanggan pertama
```

## Milestone v0.1 — Fondasi (aktif)
**Tujuan:** proyek bisa dijalankan lokal lewat Docker, terhubung ke PostgreSQL, dan pemilik bisa login.

- [x] **`P1`** — Kerangka monorepo: `server/` Rust (Axum + SQLx), `web/` Vue 3 + Vite + Tailwind v4 + shadcn-vue, Dockerfile + docker-compose, CI GitLab (tes, clippy, build image), `GET /health` — pasangan UsahaKu: -
- [x] **`P2`** — Database PostgreSQL: migrasi SQLx, skema tenant/kantor/serial/perangkat/data sinkron/sesi
- [x] **`P3`** — Login web sendiri: argon2, sesi di Postgres, cookie HttpOnly, peran `owner` / `superadmin`, batas percobaan login

## Milestone v0.2 — Lisensi & Sinkron
**Tujuan:** aplikasi UsahaKu bisa diaktifkan dengan serial dan mengirim data.

- [x] **`P12`** — Pakai crate bersama `usahaku-protocol` di server (git dependency terkunci tag) — pasangan `M23`; **dikerjakan pertama di milestone ini**, syarat `P5` dan `P6`
- [x] **`P4`** — Admin: kelola tenant, daftarkan/terbitkan dan cabut serial (setelah keputusan terbuka 1–2) — pasangan `M19`
- [x] **`P5`** — Aktivasi perangkat dan token perangkat (`/api/v1/aktivasi`) — pasangan `M19`
- [x] **`P6`** — Sinkron masuk (`/api/v1/sinkron/push`), idempoten, per kantor — pasangan `M20`

## Milestone v0.3 — Laporan & Superadmin
- [x] **`P7`** — API laporan: ringkasan, penjualan, kas, stok; per kantor atau gabungan — pasangan `M21`
- [x] **`P8`** — Halaman laporan pemilik (Vue) — pasangan `M21`
- [x] **`P9`** — Superadmin: lihat semua tenant lewat impersonate + log — pasangan `M22`

## Milestone v1.0 — Rilis
- [ ] **`P10`** — Deploy gratis pertama dengan domain sendiri (image dari CI) + panduan pindah ke server lokal (`docker compose`) — **panduan dan compose produksi selesai (`docs/deploy.md`); tersisa: aktifkan CI dan deploy sungguhan (butuh akun + domain pemilik)**
- [x] **`P11`** — Pengerasan: rate limit, audit log, backup database, pemantauan galat, kebijakan privasi — **selesai; yang tersisa sebelum rilis: kebijakan privasi (`docs/kebijakan-privasi.md`) masih draf dan perlu ditinjau pemilik**
- [x] **`P13`** — Halaman superadmin (Vue): tenant, serial, "Lihat sebagai" (impersonate) — melengkapi `P4` dan `P9`
- [x] **`P14`** — Tampilan audit log di halaman superadmin (filter aksi) — melengkapi `P11`
- [x] **`P15`** — Ganti kata sandi sendiri (pemilik dan superadmin): endpoint, form web — akun pemilik dibuat dengan kata sandi sementara
- [x] **`P16`** — Landing page publik: halaman depan untuk pengunjung belum login (apa itu UsahaKu, fitur, cara kerja, tombol Masuk); lihat `dokumen/planning.md` bagian 4.1 — hanya web, tanpa endpoint baru
- [x] **`P18`** — Menu Panduan di web dengan tangkapan layar (masuk, ganti kata sandi, laporan, superadmin)
- [x] **`P19`** — Redesain landing page dan dasbor (layout sidebar) mengikuti desain proyek Layanan
- [x] **`P17`** — Landing page berkonfigurasi: harga (paket), FAQ, kontak, dan teks bisa diatur superadmin dari web; `GET /landing` publik + `PUT /admin/landing` — melengkapi `P16`; kontrak di `docs/api/landing.md`
- [x] **`P20`** — Login dev tanpa kata sandi (`DEV_LOGIN=1`), hanya akun seed `*@contoh.id`, mati di produksi — mengikuti aplikasi Layanan; kontrak di `docs/api/auth.md`
- [x] **`P21`** — Menu dasbor lengkap: pemilik (Dasbor, Penjualan, Kas, Stok, Kantor), superadmin (Tenant & serial, Audit log, Landing page); hanya web, memakai API yang ada; lihat `dokumen/planning.md` bagian 4.2
- [x] **`P22`** — Perbaikan keramahan pengguna di web (label isian, pesan Indonesia, filter dan grafik terbaca)
- [x] **`P23`** — Kelola pengguna tenant, peran Manajer, serta matriks hak akses di web. Kontrak di `docs/api/pengguna.md`.
- [x] **`P24`** — Pengaturan profil tenant oleh pemilik (nama usaha dan kontak), dengan audit; kontrak di `docs/api/pengaturan.md`.
- [x] **`P25`** — Menu Pengguna superadmin untuk mencari akun tenant dan mereset kata sandi dengan pencabutan sesi serta audit.
- [x] **`P26`** — Redesain landing, Masuk, dasbor, dan panel dengan komponen INA Digital yang dipakai Layanan.
- [x] **`P27`** — Kredensial sinkron desktop dan API v2 untuk laporan opsional, pasangan UsahaKu #59.
- [x] **`P31`** — Kredensial sinkron dikelola Superadmin dan satu database per kantor (#45).
- [x] **`P28`** — Terapkan layout adaptif desktop dan mobile untuk landing page serta dasbor. Rancangan ditetapkan di [bagian 4.3](dokumen/planning.md#43-rancangan-tampilan-adaptif-p28).
- [x] **`P29`** — Monitor sinkron superadmin untuk melihat status kantor lintas tenant aktif.
- [x] **`P32`** — Template mobile untuk halaman form: Pengguna, Pengaturan usaha, Ganti kata sandi, Konfigurasi landing (#46).
- [x] **`P35`** — Personal Token sinkron punya batas kedaluwarsa (#49).
- [x] **`P40`** — Menu Pengaturan aplikasi untuk pemilik dan manajer (#55).
- [x] **`P36`** — Menu Tenant superadmin per tab (Ringkasan, Pengguna, Kantor, Serial, Sinkron) dan validasi form berbahasa Indonesia dengan fokus ke isian salah (#50).
- [x] **`P37`** — Seragamkan tombol IDDS dan jarak aksi pada daftar serta formulir (#51).
- [ ] **`P57`** — Registri kesiapan sinkron `docs/api/tabel-sinkron.md`: Center menyiapkan tabel lebih dulu dari desktop; protokol 0.5.0 (`work_schedules`, `holidays`) lalu deploy (#154).
- [x] **`P56`** — Pengguna dan Pengaturan usaha untuk akun banyak usaha (pilih usaha lewat `?usaha=`) (#78).
- [x] **`P55`** — Dasbor, Penjualan per hari, Kas, dan Stok sama dengan aplikasi desktop (diuji dengan data golden) (#69).
- [x] **`P54`** — Laporan Laundry, Sewa kos, dan Booking sama dengan aplikasi desktop (diuji dengan data golden) (#68).
- [x] **`P53`** — Susun urutan fitur, paket, isi paket, dan FAQ landing dengan seret dan panah (#67).
- [x] **`P52`** — Filter seragam: isian cepat, tombol Filter berdrawer, chip filter aktif, Bersihkan semua (#66).
- [x] **`P51`** — Semua daftar jadi tabel berheader 10 baris per halaman; formulir memakai drawer kanan, bukan modal (#65).
- [x] **`P50`** — Desain seragam semua menu: header, kartu filter, daftar/tabel, kartu statistik berikon (#64).
- [x] **`P49`** — Komponen halaman bersama (HalamanPanel, TabHalaman, KartuStat, Paginasi) dan rute URL dengan tab/filter di query (#63).
- [x] **`P48`** — Satu akun banyak usaha: laporan digabung atau per usaha (#62).
- [x] **`P47`** — Paritas angka laporan keuangan Central dengan laporan desktop UsahaKu, dibuktikan tes golden (#60). Laundry, kos, booking menyusul.
- [x] **`P46`** — Pratinjau laporan bulan ini di Detail Tenant (#61).
- [x] **`P45`** — Notifikasi Superadmin di Dasbor (#58).
- [x] **`P44`** — Laporan lanjutan setara desktop: arus kas, jam ramai, kategori, kasir, pajak, kerugian barang (#59).
- [x] **`P43`** — Ringkasan laundry, kos, dan booking di laporan pemilik (#57).
- [x] **`P42`** — Ekspor CSV dan cetak PDF laporan pemilik (#56).
- [x] **`P41`** — Laporan keuangan pemilik: laba rugi, transaksi, pembelian, piutang, utang supplier (#54).
- [x] **`P39`** — Dasbor Superadmin, riwayat sinkron, dan perangkat sinkron (#53).
- [x] **`P30`** — Mode Daftar/Kartu yang dapat dipakai ulang pada panel dan menu Detail Tenant superadmin.
- [x] **`P38`** — Pengaturan sistem superadmin dengan bawaan lingkungan, enkripsi, reset dan audit (#52).
