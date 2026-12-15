# Rencana (planning.md) — UsahaCentrall

Rencana induk server pusat UsahaKu. Antrean kerja ada di [ROADMAP.md](../ROADMAP.md); kontrak antarmuka di [API-CONTRACT.md](../API-CONTRACT.md). Rencana sisi aplikasi ada di repo UsahaKu (`dokumen/planning.md` bagian 5.1, butir `M18`–`M23`).

## 1. Tujuan

1. Menerima **serial** UsahaKu yang terjual, mengikatnya ke tenant, dan mengaktifkan perangkat untuk sinkron.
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
| Serial | Kunci lisensi UsahaKu (`UK1.…`, bertanda tangan Ed25519). Sudah ada di aplikasi; server pusat menambah aktivasi online di atasnya. |
| Crate protokol | `usahaku-protocol`: kode Rust yang dipakai bersama oleh aplikasi dan server (tipe data, daftar tabel sinkron, aturan konflik, pemeriksaan serial). |
| Pemilik / manajer / superadmin | Peran pengguna web. |

## 3. Teknologi dan keputusan

**Prinsip pemilihan:**
1. **Satu bahasa dengan aplikasi.** UsahaKu sudah Rust. Server memakai kode dan tipe yang sama, sehingga perbedaan pemahaman ketahuan saat *compile*, bukan di komputer pelanggan (aplikasi terpasang paling sulit diperbarui).
2. **Gratis dulu, tetapi tidak terkunci vendor.** Satu biner di satu image Docker + satu PostgreSQL standar. Pindah dari hosting gratis ke server sendiri cukup mengganti variabel lingkungan dan domain.
3. **Ringan dan cepat.** Satu biner kecil dan hemat memori; web berupa berkas statis yang disajikan biner yang sama.
4. **Mutakhir tetapi mapan**, bukan eksperimen.

| Hal | Pilihan | Alasan |
| :--- | :--- | :--- |
| Bahasa & server | **Rust** + **Axum** (Tokio) | Sama dengan aplikasi; satu biner; hemat memori. |
| Kontrak bersama | Crate **`usahaku-protocol`** (di workspace UsahaKu, `M23`) | Tipe permintaan/respons, daftar tabel sinkron, aturan konflik, dan pemeriksaan serial dipakai aplikasi dan server. Server mengambilnya lewat git dependency yang dikunci ke tag. |
| Database | **PostgreSQL standar** + **SQLx** | Migrasi SQL tertanam (`sqlx::migrate!`), kolom `jsonb` lewat `Json<T>`, metadata kueri disimpan di `.sqlx` agar build tanpa database. |
| Dokumentasi API & tipe web | **utoipa** + `utoipa-axum` → `openapi.json` → tipe TypeScript untuk web | Spesifikasi dibuat dari kode Rust, jadi tidak bisa menyimpang. |
| Login web | **Dibuat sendiri**: hash argon2 (sama dengan aplikasi), sesi di tabel Postgres, cookie HttpOnly | Kebutuhan kecil: tanpa login sosial dan tanpa email di tahap awal. Bagian paling sensitif; wajib tes keamanan. |
| Token perangkat | Token acak (string buram), disimpan ter-hash, bisa dicabut | Sederhana dan bisa dicabut. |
| Web | **Vue 3 + Vite + Tailwind CSS v4 + INA Digital Design System (@idds/vue)** | Memakai tema ungu dan komponen yang dipakai Layanan. Disajikan Axum (`ServeDir`, fallback ke `index.html`). |
| Repo | Satu repo (monolit): `server/` (Cargo) dan `web/` (pnpm) | Kontrak dan tipe di satu tempat. |
| Tes & mutu | `cargo test`, `cargo clippy`, `cargo fmt`; web: Vitest + Biome | Web: pnpm, Vitest, Biome (hanya berkas `.ts`). |
| Kemasan | **Docker** multi-stage: satu image (biner + berkas web) dan `docker/docker-compose.yml` (app + Postgres) | Jalan di hosting mana pun dan di server sendiri. |
| Remote | GitLab `alfandy/usaha-tengah` | Sama seperti UsahaKu. |

**Riwayat keputusan** (agar tidak diperdebatkan ulang):
1. Rencana awal: Express + Vue + Supabase Auth.
2. Diganti Hono + Better Auth demi portabilitas (Supabase Auth hanya enak di Supabase).
3. **Final: Rust + Axum + auth sendiri**, karena aplikasi sudah Rust dan sudah memiliki kode lisensi (`license.rs`), daftar tabel sinkron (`SYNC_TABLES`), dan aturan konflik (`sync.rs`) yang bisa dipakai bersama. Go dipertimbangkan dan tidak dipilih: tidak berbagi kode dengan aplikasi. Kecepatan bahasa **bukan** alasan utama; beban server ini kecil dan penentu kecepatan adalah database.

### 3.1 Portabilitas (aturan wajib)

1. Semua konfigurasi lewat **variabel lingkungan** (`.env.example`); tidak ada alamat atau kunci di kode.
2. Hanya fitur PostgreSQL standar; tanpa SDK Supabase/Neon di kode.
3. Satu image Docker; tidak ada kode khusus platform.
4. Migrasi database = berkas SQL di `migrations/`, dijalankan server saat start.
5. **Pakai domain sendiri sejak hari pertama** (mis. `pusat.domainanda.com` diarahkan ke hosting). Aplikasi UsahaKu menyimpan *URL server pusat*; bila domain tetap, pindah hosting tidak mengubah apa pun di komputer pelanggan. Domain adalah satu-satunya biaya yang disarankan.
6. **Image dibangun di CI GitLab**, bukan di hosting gratis (build Rust lama dan boros memori); hosting hanya menjalankan image jadi. Dukungan tiap hosting untuk menarik image dipastikan di `P10`.

### 3.2 Tempat deploy (keadaan Desember 2026; syarat layanan bisa berubah, cek ulang sebelum dipakai)

| Tempat | Gratis? | Catatan |
| :--- | :--- | :--- |
| **Google Cloud Run** | Jatah bulanan besar (sekitar 2 juta permintaan), mati otomatis saat sepi | Butuh akun penagihan (kartu). Menerima image Docker apa adanya. |
| **Render** | Web service gratis | Tidur setelah ±15 menit sepi, bangun lambat. Mudah dipakai. |
| **Koyeb** | Satu layanan kecil (512 MB) | Laporan tentang perilaku tidur berbeda-beda; cek. |
| **Oracle Cloud (VM Always Free)** | VM selalu hidup | Daftar ketat; dikelola sendiri. |
| **Server sendiri** (mini PC, VPS, Raspberry Pi) | Biaya listrik/sewa | `docker compose -p container-usahaku up -d` + domain/tunnel. |
| ~~Vercel Hobby~~ | **Tidak boleh** | Syarat Hobby hanya untuk pemakaian non-komersial; aplikasi ini komersial (jual lisensi). Vercel juga tidak cocok untuk biner Rust yang berjalan terus. |
| Fly.io, Railway | Tidak lagi gratis penuh | Hanya kredit/uji coba. |

**Database gratis:** Neon (±1 GB per proyek, mati otomatis setelah 5 menit sepi, tidak di-pause mingguan) atau Supabase (±500 MB, bisa **di-pause** bila seminggu sepi). Saran awal: **Neon**; kode tidak berubah bila ganti. Kapasitas gratis habis bila pelanggan banyak; itulah saatnya pindah ke server sendiri atau paket berbayar.

### 3.3 Pindah dari hosting gratis ke server lokal

1. Siapkan mesin dengan Docker.
2. `pg_dump` dari database lama, lalu pulihkan ke Postgres di `docker-compose`.
3. Salin `.env` (ubah `DATABASE_URL` dan `PUBLIC_URL`), jalankan `docker compose -p container-usahaku up -d`.
4. Arahkan domain ke server (A record atau tunnel); HTTPS lewat reverse proxy (dipilih saat `P10`).
5. Domain sama → aplikasi pelanggan tidak perlu diubah.

## 4. Arsitektur

```
Aplikasi UsahaKu (Rust/Tauri, offline-first)        Browser pemilik / superadmin
   │  HTTPS + token perangkat, bila ada internet         │  cookie sesi
   ▼                                                     ▼
┌─────────────────── satu biner Rust (Docker) ───────────────────┐
│ Axum: /api/v1/…  ·  login & sesi  ·  menyajikan web/ (Vue)     │──── PostgreSQL
│ memakai crate usahaku-protocol (sama dengan aplikasi)          │     (Neon / Supabase / lokal)
└─────────────────────────────────────────────────────────────────┘
```

Struktur repo (setelah `P1`):

```
Cargo.toml     workspace Rust
server/        crate Axum
web/           Vue 3 + Vite + IDDS (@idds/vue)
migrations/    migrasi SQL (SQLx)
.sqlx/         metadata kueri (di-commit)
docker/ (Dockerfile, docker-compose.yml, docker-compose.prod.yml, build.sh, README.md)
docs/api/      kontrak per modul
dokumen/       rencana
```

### 4.1 Halaman depan (landing page, `P16`)

- **Siapa:** pengunjung tanpa sesi (calon pelanggan atau pemilik yang belum masuk). Pengguna yang sudah punya sesi langsung ke aplikasi (laporan atau admin); halaman depan tidak ditampilkan.
- **Isi:** (1) judul dan satu kalimat nilai UsahaKu: kasir dan usaha kecil yang tetap jalan tanpa internet; (2) fitur: kasir offline-first, sinkron otomatis ke pusat, laporan online per kantor atau gabungan, banyak kantor dalam satu akun; (3) cara kerja tiga langkah: pasang aplikasi, aktifkan dengan serial, lihat laporan di web; (4) tombol **Masuk** yang membuka form login.
- **Konfigurasi (`P17`):** isi bisa diatur superadmin dari web tanpa deploy ulang: judul, fitur, langkah, **paket harga**, FAQ, kontak (WhatsApp, email), dan footer. Disimpan sebagai satu dokumen JSON di tabel `landing` (satu baris); `GET /landing` publik, `PUT /admin/landing` superadmin dan dicatat di audit log. Kontrak: [docs/api/landing.md](../docs/api/landing.md).
- **Harga tidak diisi sendiri:** harga adalah teks bebas yang diisi pemilik produk; tanpa paket, bagian harga disembunyikan. Pembayaran/langganan online tetap di luar tujuan (bagian 1); tombol paket mengarah ke kontak (WhatsApp/email).
- **Sengaja tidak ada:** pendaftaran mandiri dan formulir kontak (akun pemilik dibuat superadmin, keputusan terbuka 4).
- **Teknis:** `P16` hanya `web/`; `P17` menambah satu tabel, dua endpoint, dan form di halaman admin. Tanpa pustaka routing baru. Satu alamat (`/`): `App.vue` memilih tampilan: belum tahu sesi → kosong, ada sesi → aplikasi, tanpa sesi → landing, tombol Masuk → `Login`. Tautan langsung ke `/masuk` belum ada (tambahkan routing bila perlu).
- **Tampilan:** teks UI bahasa Indonesia. Gunakan layout adaptif desktop dan mobile sesuai [bagian 4.3](#43-rancangan-tampilan-adaptif-p28).

### 4.2 Menu dasbor (`P21`)

Sidebar dasbor dipecah per tugas, memakai API yang sudah ada (tanpa endpoint baru). Filter tanggal dan kantor sama di semua halaman laporan.

| Peran | Menu | Isi | Sumber data |
| :--- | :--- | :--- | :--- |
| Pemilik | **Dasbor** | Kartu omzet, transaksi, kas masuk/keluar; tren omzet per hari; 5 barang terlaris; barang menipis; status sinkron | `/laporan/ringkasan`, `/laporan/penjualan?per=barang`, `/laporan/stok` |
| Pemilik | **Penjualan** | Per hari / per barang / per kantor (pilihan tampilan), penjualan, retur, laba barang | `/laporan/penjualan` |
| Pemilik | **Kas** | Total masuk, keluar, saldo; per metode bayar; per periode | `/laporan/kas` |
| Pemilik | **Stok** | Semua barang, cari nama, filter hanya yang menipis | `/laporan/stok` |
| Pemilik | **Pengaturan usaha** | Nama usaha, email kontak, dan nomor telepon | `/tenant/profil` |
| Pemilik | **Kantor** | Daftar kantor dan waktu sinkron terakhir; tanda "usang" bila lebih dari 24 jam atau belum pernah | `/kantor` |
| Superadmin | **Tenant & serial** | Seperti halaman superadmin sekarang | `/admin/tenant`, `/admin/serial` |
| Superadmin | **Monitor sinkron** | Waktu sinkron terakhir, versi skema, dan status kantor pada tenant aktif | `/admin/monitor-sinkron` |
| Superadmin | **Audit log** | Catatan aksi + filter | `/admin/audit-log` |
| Superadmin | **Pengguna** | Cari pemilik dan manajer lintas tenant, lihat status, serta reset kata sandi | `/admin/pengguna` |
| Superadmin | **Landing page** | Pengaturan isi landing (`P17`) | `/landing`, `/admin/landing` |
| Semua | **Panduan**, **Ganti kata sandi** | Tetap | - |

Sesi impersonate memakai menu pemilik (tanpa Ganti kata sandi). Belum ada (butuh endpoint baru): daftar perangkat per tenant untuk pemilik, ekspor CSV/PDF, grafik interaktif.

### 4.3 Rancangan tampilan adaptif (P28)

**Status:** keputusan desain untuk implementasi berikutnya. P26 memakai pola responsif. P28 menetapkan dua template halaman khusus dengan susunan konten, navigasi, dan interaksi masing-masing.

#### Aturan pemilihan layout

- Lebar viewport di bawah **1024 piksel CSS** memakai layout **Mobile**, termasuk tablet sempit. Mulai **1024 piksel CSS** memakai layout **Desktop**.
- **Navigasi mobile bergaya PWA:** menu utama berupa bilah tab di bawah layar (empat menu pertama sesuai peran, ikon di atas label, area sentuh minimal 44 px, hormati safe-area) dan tab **Lainnya** membuka laci berisi sisa menu, Panduan, Ganti kata sandi, dan Keluar. Bilah atas mobile hanya memuat judul dan peran. Bilah simpan dan panel menyesuaikan tinggi bilah bawah.
- Pilih satu template aktif berdasarkan viewport. Perubahan ukuran jendela atau orientasi harus memperbarui pilihan layout. Gunakan media query sebagai pemilih template dan hentikan penggunaan satu template responsif yang hanya mengubah jumlah kolom atau menyembunyikan elemen.
- Bagikan komponen IDDS, konten landing, data laporan, aturan peran, dan aksi antar-template. Saat layout berpindah, pertahankan halaman aktif, filter, serta isian yang belum disimpan. Tutup panel sementara yang tidak ada di layout tujuan dan pindahkan fokus ke kontrol yang relevan. Satu halaman hanya memuat satu salinan navigasi aktif dan satu siklus pengambilan data.
- Satu URL tetap berlaku untuk kedua layout. Lebar layar tidak menentukan akses. Pemilik, manajer, superadmin, dan sesi **Lihat sebagai** mengikuti izin yang sama pada kedua layout.

#### Susunan layar

| Halaman | Desktop | Mobile |
| :--- | :--- | :--- |
| **Landing page** | Header dengan navigasi bagian dan tombol **Masuk**. Hero memuat judul, penjelasan singkat, aksi masuk, ciri utama, dan pratinjau laporan (grafik batang dan kartu ringkas) berdampingan. Fitur tampil sebagai kisi tak seragam dengan satu fitur disorot, cara kerja berupa langkah dengan garis penghubung, dan kontak berupa pita ajakan. Fitur, cara kerja, harga, FAQ, dan kontak tampil sebagai bagian tersendiri. | Header ringkas dengan identitas aplikasi dan **Masuk**. Navigasi berupa bilah tab bawah (Beranda, tiga bagian utama, **Menu**) dengan penanda bagian yang sedang dibaca. **Menu** membuka laci berisi semua bagian, tombol masuk, dan WhatsApp. Judul, penjelasan dan aksi masuk tampil sebelum pratinjau. Pratinjau berfungsi sebagai ringkasan singkat setelah hero. Harga memakai kartu paket vertikal dan FAQ memakai accordion. Harga dan kontak tetap mengikuti konfigurasi. |
| **Dasbor pemilik dan manajer** | Sidebar tetap dengan status halaman aktif. Bilah atas menampilkan lokasi halaman. Filter tampil di atas ringkasan. Kartu angka mendahului grafik dan tabel. | Bilah atas memberi judul halaman dan akses ke menu. Tampilkan periode serta kantor yang dipakai pada ringkasan. Buka pengaturan filter dari tombol **Filter** dalam panel tersendiri dengan pilihan **Terapkan** dan **Batal**. Setelah ringkasan dan tren, tampilkan barang, stok, dan status kantor sebagai daftar kartu dengan label nilai. |
| **Dasbor superadmin** | Sidebar administratif, daftar tenant atau akun dengan beberapa kolom, filter, dan aksi di baris terkait. Form pengelolaan memiliki ruang tersendiri. | Bilah atas membuka menu superadmin. Daftar tenant, akun, dan serial memakai kartu ringkas berisi identitas, status, serta akses ke detail dan aksi. Form edit, reset kata sandi, dan konfirmasi aksi membuka panel tersendiri. Audit log menampilkan waktu dan aksi pada daftar, serta aktor dan target di rincian. |
| **Halaman form** (Pengguna, Pengaturan usaha, Ganti kata sandi, Konfigurasi landing) | Formulir tampil di halaman dalam kartu, kolom ganda bila muat. Tambah pengguna dan reset kata sandi tampil sebaris dengan daftarnya. Matriks hak akses berupa tabel. Tombol simpan di akhir formulir. | Formulir satu kolom. **Tambah pengguna** dan **Reset kata sandi** membuka panel tersendiri. Matriks hak akses berupa kartu per hak dengan peran yang diizinkan. Bilah **Simpan** menempel di bawah layar selama ada perubahan. Tombol penuh lebar dengan area sentuh 44 px. Konfigurasi landing dibagi per bagian (Teks, Fitur, Paket, FAQ) yang dibuka di panel sendiri. |
| **Lihat sebagai** | Spanduk di atas konten menjelaskan tenant dan akun yang sedang dilihat. Tombol **Berhenti** mudah ditemukan. | Identitas akun dan tenant yang diwakili tampil di bawah bilah atas. Aksi **Berhenti** tersedia langsung di sana. |

#### Kriteria penerimaan implementasi

- Uji lebar **320, 375, 768, 1023, 1024, dan 1440 piksel CSS**. Verifikasi pemilihan template di 1023/1024, perubahan orientasi, serta perpindahan layout saat filter atau form sedang diisi.
- Semua tautan, isi konfigurasi landing, dan aksi yang diizinkan per peran dapat dicapai di kedua layout. Uji nama usaha panjang, data kosong, pemuatan, galat, serta nilai nol. Halaman mobile dapat dibaca tanpa menggulir halaman secara horizontal.
- Gunakan **Button IDDS** dengan ukuran bersama di `web/src/style.css`. Tombol biasa minimal 44 px dengan padding horizontal 16 px, aksi ringkas (`sm`) 36 px di desktop dan 44 px di ponsel dengan padding 12 px, aksi besar (`lg`) 48 px dengan padding 20 px. Gunakan ikon 16 px, teks 14 px dan `action-group` untuk jarak 8 px antartombol. Biarkan label panjang membungkus. Hindari pengaturan tinggi per halaman.
- Di mobile, sediakan area sentuh minimal **44 × 44 piksel CSS** untuk aksi utama. Menu dan panel dapat ditutup dengan Escape, mengembalikan fokus ke pemicu, dan bisa dipakai dengan keyboard. Uji juga tombol **Berhenti** pada sesi impersonate.
- Tinjau tangkapan layar landing, dasbor pemilik, dan panel superadmin pada kedua layout. Perbarui gambar Panduan setelah implementasi diverifikasi.

### 4.4 Pola daftar dan kartu panel (P30)

- Menu yang menampilkan koleksi rekaman memakai **TampilanData** dengan tombol IDDS **Daftar** dan **Kartu**. Mode awal Daftar pada desktop (mulai 1024 px) dan Kartu pada mobile. Pilihan eksplisit disimpan per koleksi di penyimpanan lokal peramban dan tetap berlaku saat ukuran berubah.
- Gunakan **DaftarRekaman** ketika setiap rekaman punya aksi atau isi khusus. Render tombol aksi pada slot rekaman yang sama untuk kedua mode. Gunakan **TabelRekaman** ketika data mempunyai kolom berlabel. Definisikan nilai dan label satu kali agar tabel dan kartu menyajikan data yang setara. Gunakan slot hanya untuk nilai khusus seperti lencana status.
- Simpan data, filter, pagination jika tersedia, serta operasi CRUD di halaman pemakai. Perpindahan tampilan tidak memicu permintaan ulang, mereset filter, atau mengubah hak akses. Tempatkan pemilih mode di area toolbar. Gunakan label dan ikon, status tombol aktif yang bisa dikenali pembaca layar, serta satu tampilan aktif di DOM.
- Untuk daftar baru, gunakan kontrak API Axum yang sesuai izin resource. Tentukan filter dan urutan yang diizinkan di server. Untuk daftar besar, desain pagination, filter server, dan agregat sebelum menambah grafik. Status pengambilan data, daftar kosong, dan galat disajikan di halaman pemakai. Nama endpoint dan tindakan berizin dicatat di kontrak modul.
- **Menu Tenant (P36):** daftar tenant hanya memuat nama, pemilik, **Kelola**, dan **Lihat sebagai**; **Tambah tenant** dibuka di panel. **Kelola** membuka halaman Detail Tenant dengan tab terpisah: **Ringkasan**, **Pengguna**, **Kantor**, **Serial** (buat, daftarkan, cabut; lencana Aktif, Berakhir N hari lagi, Kedaluwarsa, Dicabut), dan **Sinkron** (Secret Key, kantor dan ikatan database, Personal Token dengan masa berlaku). Formulir selalu dibuka di panel, di tengah layar pada desktop.
- **Pengaturan aplikasi (P40):** pemilik dan manajer punya menu **Pengaturan aplikasi** (akun, atur ulang pilihan Daftar/Kartu, tentang aplikasi). Superadmin memakai **Pengaturan sistem** (P38).
- **Validasi form (P36):** semua form memakai pola Layanan. Saat kirim, isian tidak sah diberi tanda merah (`aria-invalid`) dan pesan bahasa Indonesia di bawahnya (mis. "Email wajib diisi.", "Kata sandi minimal 8 karakter (sekarang 3)."), lalu fokus pindah ke isian salah pertama. Tanda hilang begitu isian diubah. Balon validasi bawaan peramban dimatikan. Implementasi di `web/src/lib/validasi.ts`.
- **Detail Tenant** dibuka dari **Tenant**. Satu layar menampilkan profil, pengguna, kantor, dan pemakaian kuota serial. Aksi **Lihat sebagai** memakai alur izin dan audit yang sudah ada. Rekaman konfigurasi landing yang sedang diedit dan matriks hak akses memakai struktur formulir atau matriks masing-masing.

### 4.5 Rute URL dan komponen halaman bersama (P48)

- **URL:** `/` landing, `/masuk` login, `/panel/<halaman>` panel (`dasbor`, `penjualan`, `kas`, `stok`, `keuangan`, `kantor`, `pengguna`, `pengaturan`, `aplikasi`, `tenant`, `monitor-sinkron`, `audit`, ...). Halaman `utama` bernama `dasbor` untuk pemilik/manajer dan `tenant` untuk superadmin. Tombol Kembali, muat ulang, dan tautan yang dibagikan memulihkan halaman. Implementasi `web/src/lib/rute.ts` (History API, tanpa pustaka).
- **Keadaan halaman ada di query string:** `?tab=` (tab, ditulis dengan push sehingga Kembali berfungsi), `?dari=&sampai=&kantor=` (filter laporan, `useFilterUrl`), `?tenant=` (detail tenant), `?per=`, `?aksi=`, `?cari=`, `?hal=` (halaman daftar). Nilai sama dengan bawaan tidak ditulis.
- **Kerangka tiap menu** memakai komponen yang sama: `HalamanPanel` (judul, deskripsi, aksi utama, pesan galat/info, lebar seragam), `TabHalaman` (tab dengan keyboard), `BilahAlat` (filter di kiri, ekspor di kanan) + `FilterLaporan` + `TombolEkspor`, `KartuStat` (angka ringkasan), `KartuData` (wadah tabel dengan status memuat/kosong), `TabelRekaman`/`DaftarRekaman` + `TampilanData` (Daftar/Kartu), dan `Paginasi` (bawaan 20 baris per halaman di `TabelRekaman`, `usePaginasi` untuk daftar lain). Menu baru wajib memakainya; jangan membuat varian per halaman.

### 4.6 Standar tampilan seragam (P50)

- **Urutan tiap halaman:** `HalamanPanel` (judul + deskripsi di kiri, aksi utama dan ekspor di slot `#aksi` di kanan) → `TabHalaman` bila ada → satu kartu filter `BilahAlat` berisi isian berlabel (`Bidang` + `.isian`) → data.
- **Data:** `TampilanData` menampilkan judul dan jumlah di kiri dan pilihan Daftar/Kartu di kanan. Mode daftar = satu kartu berbingkai dengan baris berpembatas (`DaftarRekaman`; item `<li>` polos tanpa border sendiri) atau tabel `.tabel` di dalam `.kartu` (`TabelRekaman`). Mode kartu = grid kartu `p-5`.
- **Angka ringkasan:** selalu `KartuStat` dengan ikon. Status memuat/kosong lewat `KartuData`. Padding kartu seragam `p-5`.
- **Daftar = tabel (P51):** semua daftar desktop berupa tabel berheader (`TabelRekaman`) dengan kolom **Aksi** di kanan (slot `#aksi`); ponsel/mode Kartu menampilkan kartu berisi semua kolom. Paginasi seragam **10 baris** (`PER_HALAMAN` di `lib/paginasi.ts`). **Formulir, filter, konfirmasi memakai drawer kanan (`Lembar`)** seperti PeekDrawer aplikasi Layanan, bukan modal.
- **Filter seragam (P52, pola admin-crud):** `BilahAlat` = isian cepat (slot `cari`) + tombol **Filter** berlencana jumlah yang membuka drawer (isian lanjutan; footer **Bersihkan semua** / **Terapkan**) + chip filter aktif yang bisa dilepas satu per satu. `FilterLaporan` memasang periode, usaha, dan kantor di drawer yang sama; halaman menambah chip lewat prop `chip`.
- **Pemberitahuan = toast (IDDS Toast, tengah atas):** validasi form (`periksaForm`), galat server, dan keberhasilan memakai `lib/toast.ts`. Isian salah merah dengan pesan di bawahnya dan fokus ke isian salah pertama; toast menyebut pesan pertama. `api()` otomatis memunculkan toast untuk POST/PUT/PATCH/DELETE (galat selalu; berhasil dengan pesan bawaan, ganti/matikan lewat opsi `sukses`). GET tidak memunculkan toast; galat memuat halaman tetap tampil di dalam halaman.
- Halaman baru wajib memakai komponen ini; jangan membuat border, padding, atau judul sendiri.

## 5. Skema database (Postgres) — rencana `P2`

Pengaturan sistem (P38, migrasi 0011) memakai satu baris `pengaturan_sistem`. Pasangan `skema_min` dan `skema_maks` dapat dikosongkan bersama. Kolom `penerbit` menyimpan kunci privat terenkripsi AES-256-GCM dengan konteks khusus penerbit. Nilai NULL mengikuti lingkungan. Koneksi, port, URL publik, kepercayaan proksi, mode login dev dan kunci enkripsi tetap dikelola di server. Menu desktop tersedia di sidebar, ponsel melalui Lainnya. Setiap bagian memiliki aksi simpan dan konfirmasi kembali ke bawaan.

| Tabel | Isi |
| :--- | :--- |
| `users` | `id`, `email`, `password_hash` (argon2), `role` (`owner`/`manajer`/`superadmin`), `aktif`, `dibuat_pada` |
| `sesi` | `id_hash`, `user_id`, `kedaluwarsa`, `impersonated_by` (null bila sesi biasa), `dibuat_pada` |
| `tenants` | `id`, `nama`, `email_kontak`, `telepon`, `dibuat_pada`, `aktif`, `secret_sinkron` (terenkripsi) |
| `tenant_anggota` | `user_id`, `tenant_id` (pemilik tenant); superadmin tidak terikat tenant |
| `kantor` | `id`, `tenant_id`, `nama`, `dibuat_pada` |
| `serial_terdaftar` | `id`, `tenant_id`, `hash_serial`, `nama_di_serial`, `berakhir`, `maks_perangkat` (bawaan 1), `status` (`aktif`/`dicabut`), `catatan` |
| `perangkat` | `id`, `serial_id`, `kantor_id`, `device_id`, `nama`, `platform`, `token_hash`, `terakhir_terlihat` |
| `data_sinkron` | PK `(kantor_id, tabel, row_id)`; `updated_at`, `dihapus`, `data jsonb`, `diterima_pada` |
| `token_sinkron` | `id`, `kantor_id`, `nama`, hash token, waktu terbit dan pencabutan |
| `status_sinkron` | per kantor: `terakhir_sinkron`, `skema_versi` |
| `impersonate_log` | `aktor`, `tenant_id`, `waktu` |

**Penyimpanan data sinkron:** tahap awal memakai **satu tabel generik `data_sinkron` dengan kolom `jsonb`**, karena skema UsahaKu sering berubah (migrasi hingga v40+) dan pusat tidak boleh rusak tiap ada kolom baru. Laporan dibuat lewat **view/fungsi SQL** di atas `data_sinkron` dengan indeks ekspresi untuk tabel inti laporan (`transactions`, `payments`, `sale_items`, `stock_moves`). Bila laporan melambat, tabel inti dipindah ke tabel bertipe tanpa mengubah kontrak.

**Keamanan akses:** klien (web maupun aplikasi) tidak pernah membaca database langsung; semua lewat server. Tiap kueri laporan **wajib** memakai `tenant_id` dari sesi, tidak pernah dari parameter, dan ada tes yang membuktikan tenant A tidak bisa membaca tenant B.

## 6. Alur utama

**Aktivasi:** serial diterbitkan (lihat keputusan terbuka 1) → admin mendaftarkannya ke tenant → pelanggan mengisi *URL server pusat* dan serial di aplikasi → `POST /aktivasi` → server memeriksa tanda tangan serial dengan **kode yang sama** dengan aplikasi, memeriksa kuota perangkat → token perangkat + kantor tersimpan di aplikasi. Aplikasi tetap berjalan offline dengan pemeriksaan serial yang sudah ada; server hanya untuk sinkron.

**Sinkron laporan:** pemilik membuat token per kantor → desktop mengonfirmasi identitas usaha dan kantor melalui API v2 → pengirim memakai kursor pusat per tabel, dengan batch maksimal 500 baris di latar belakang. Server melakukan upsert idempoten berdasarkan `updated_at`. Kursor maju setelah server mengakui batch. Pembahasan detail ada di [kredensial sinkron](../docs/api/kredensial-sinkron.md).

**Laporan:** pemilik login → Vue memanggil `/laporan/*` → server menentukan tenant dari sesi → kueri gabungan atau per kantor.

**Impersonate:** superadmin memilih pemilik sebuah tenant → server membuat sesi **sebagai pemilik itu** dengan `impersonated_by` terisi (berlaku 1 jam) → web menampilkan spanduk "Anda melihat sebagai …" dengan tombol berhenti → setiap mulai impersonate dicatat di `impersonate_log`.

## 7. Menjaga dua repo tetap sejalan

1. **Sumber kebenaran = crate `usahaku-protocol`** (tipe, daftar tabel sinkron, aturan konflik, pemeriksaan serial). Aplikasi dan server sama-sama memakainya, jadi perbedaan menjadi galat compile.
2. Mengubah protokol = tag baru crate (`protocol-vX.Y.Z`) di repo UsahaKu; server menaikkan tag-nya di `Cargo.toml`. Keduanya harus compile dan lulus tes sebelum rilis. Karena repo UsahaKu privat, dependensi diambil lewat **SSH** (`ssh://git@gitlab.com/alfandy/usahaku.git`): build lokal memakai ssh-agent, build Docker memakai `docker build --ssh default` (compose sudah mengatur `ssh: [default]`). Saat CI GitLab diaktifkan nanti, tambahkan deploy key atau job token untuk repo UsahaKu.
3. `openapi.json` dibuat dari kode (utoipa) dan di-commit; CI gagal bila tidak mutakhir. Tipe TypeScript untuk web dibuat darinya.
4. **Lintas repo hanya endpoint perangkat** (`/aktivasi`, `/lisensi/*`, `/sinkron/*`). Endpoint web (`/auth/*`, `/laporan/*`, `/admin/*`) internal.
5. Versi API di path; versi skema aplikasi di header `X-Skema-Versi`; server menolak yang di luar rentang dengan `426`.
6. Perubahan kontrak = Issue di kedua repo, saling tertaut lewat referensi lintas proyek GitLab (`alfandy/usahaku#<no>` ↔ `alfandy/usaha-tengah#<no>`); pasangan ID: `P12` ↔ `M23`, `P4`/`P5` ↔ `M19`, `P6` ↔ `M20`, `P7`/`P8` ↔ `M21`, `P9` ↔ `M22`.
7. Tes kontrak: contoh permintaan/respons di `docs/api/` dijadikan fixture tes.
8. **Keterkaitan nyata, bukan hafalan:** tiap repo memuat tabel *Repo terkait* di `AGENTS.md` (tautan GitLab + apa yang dibaca di sana); kode dibagi lewat git dependency GitLab; pekerjaan diikat lewat Issue/MR pasangan. Repo baru yang terhubung (aplikasi lain di ekosistem ini) wajib ditambahkan ke tabel di semua repo terkait.

## 8. Keputusan terbuka

| # | Hal | Usulan sementara |
| :--- | :--- | :--- |
| 1 | **Siapa menerbitkan serial dan di mana kunci privatnya.** Sekarang: alat `buat-serial` di komputer pemilik; kunci privat tidak pernah di internet. Pemilik ingin tombol "buat serial" di website. | **Opsi B (usulan):** web menerbitkan serial dengan **kunci penerbit terpisah** yang disimpan sebagai rahasia server; aplikasi menerima **daftar** beberapa kunci publik (kunci lama + kunci web), sehingga kunci web bisa dicabut lewat pembaruan aplikasi dan kunci lama tetap offline. **Opsi A:** kunci tetap offline; web hanya **mendaftarkan** serial yang dibuat dengan `buat-serial` (paling aman, kurang nyaman). **Diputuskan untuk v0.2 (`P4`): opsi A**; opsi B bisa dibahas lagi nanti. |
| 2 | **Format serial.** `UK1.` hanya memuat nama usaha dan tanggal berakhir, dan boleh dipakai banyak perangkat. Pemilik ingin batas perangkat atau key kelompok. | Format baru `UK2.` memuat juga batas perangkat; **batas ditegakkan server saat aktivasi** (aplikasi offline tidak bisa menegakkannya). Serial `UK1.` tetap diterima; batasnya diatur admin saat mendaftarkan (bawaan 1). **Diputuskan untuk v0.2: `UK1.` tetap, batas diatur admin; `UK2.` ditunda.** |
| 3 | Setelah lisensi berakhir | Sinkron ke pusat berhenti; aplikasi mengikuti aturan lisensi offline yang sudah ada. |
| 4 | Email (undangan, lupa kata sandi) | Tahap awal tanpa email: superadmin membuat akun pemilik dengan kata sandi sementara. |
| 5 | Privasi data pelanggan di pusat | Perlu kebijakan dan persetujuan sebelum rilis ke pelanggan (`P11`). |
| 6 | Sinkron dua arah (pusat → kantor) | Tidak termasuk v1.0. |
| 7 | Pindah dari JSONB ke tabel bertipe | Bila laporan lambat. |
| 8 | Kapasitas database gratis | Pantau; pindah server sendiri bila mendekati batas. |
