# Catatan Perubahan — UsahaCentrall

## Belum dirilis

- **Filter usaha dan kantor (#96):** dua dropdown (Usaha, Kantor) diganti satu dropdown pencarian: **Semua usaha dan kantor (gabungan)**, **<Usaha> (semua kantor)**, dan **<Usaha> › <Kantor>**. Tidak tampil bila hanya ada satu kantor. Parameter URL dan endpoint tidak berubah.
- **Dokumen (ADR 0001, #95):** `docs/adr/0001-tenant-kantor-dan-identitas-sinkron.md` menjelaskan tenant vs kantor, Secret Key vs Personal Token vs `X-Sumber-Id`, cara mengganti token, dan satu database ke dua tenant, termasuk celah yang diketahui.
- **Perbaikan filter usaha (#94):** akun yang memegang dua usaha, satu di antaranya belum punya kantor, hanya melihat satu usaha di filter (daftar usaha diturunkan dari kantor). Kini pilihan **Usaha** memuat semua usaha akun, yang belum punya kantor diberi keterangan "(belum ada kantor)". Endpoint baru `GET /usaha`.
- **Ringkasan harian lewat email (#93):** opsi di tab Email (SMTP). Sekitar 07.00 WIB pemilik menerima barang yang menipis dan kantor yang belum mengirim data lebih dari 24 jam; superadmin menerima daftar Perlu perhatian. Satu email per akun per hari, tanpa isi tidak dikirim. Migrasi `0015`.
- **Semua data dirapikan, halaman bertema (#92):** nama kolom berbahasa Indonesia, kolom uang berformat rupiah, dan judul tabel menampilkan total (bukan jumlah baris di halaman). Lima menu baru memakai penjelajah yang sama, dibatasi ke tabel terkait dan tetap hanya baca: **Data keuangan**, **Pembelian**, **Laundry**, **Kos dan sewa**, **Booking**.
- **Atur ulang kata sandi lewat email (#91):** halaman Masuk punya tautan **Atur ulang lewat email** (`/lupa-sandi`, lalu `/atur-ulang?token=`). Tautan berlaku 60 menit dan sekali pakai (hanya hash token disimpan), semua sesi akun dicabut setelah berhasil, jawaban permintaan selalu sama agar akun tidak bisa ditebak, dan permintaan dibatasi per email dan per IP. Menu **Pengaturan sistem** punya tab **Email (SMTP)** (host, port, STARTTLS/SSL/tanpa enkripsi, akun, pengirim, alamat web aplikasi, kata sandi terenkripsi, email uji). Migrasi `0014`, endpoint `/auth/lupa-sandi`, `/auth/atur-ulang`, `/admin/smtp`, `/admin/smtp/uji`.
- **Dropdown pencarian (#90):** pilihan Usaha dan Kantor (filter laporan), Tenant (Monitor sinkron), Aksi (Audit log), Kantor (Personal Token), dan pemilih Usaha memakai dropdown yang bisa dicari. Pilihan 2–3 opsi (peran, status, tampilkan per) tetap pilihan biasa.
- **Semua data (#89):** pilihan tabel memakai dropdown yang bisa dicari (SelectDropdown IDDS).
- **Semua data aplikasi desktop (#88):** menu **Semua data** menjelajahi seluruh 47 tabel sinkron secara hanya-baca, per halaman dari server (tanpa batas jumlah baris), dengan cari di semua kolom, filter kantor, dan pemilih kolom. Kolom rahasia (kata sandi/hash/token/PIN) tidak dikirim. Endpoint `GET /data` dan `/data/{tabel}`. Batas 500/2000 baris pada Stok, Produk, dan Pelanggan dihapus.
- **Menu Produk dan Pelanggan (#87):** dua menu baru untuk pemilik, hanya baca (tanpa ubah data dari web): daftar barang (SKU, kategori, satuan, harga jual/modal, stok) dan daftar pelanggan/member, dengan cari, filter kantor, pemilih kolom, tampilan kartu, dan ekspor CSV/cetak. Endpoint baru `GET /laporan/produk` dan `/laporan/pelanggan`.
- **Cetak laporan (#86):** hasil Cetak / simpan PDF kini diawali kop berisi nama usaha dan waktu cetak (hanya tampil saat dicetak).
- **Landing page (#85):** bagian muncul pelan saat digulir, parallax pada pratinjau dan latar hero (desktop), header mengecil dengan bayangan saat digulir, kartu fitur/harga terangkat saat disorot, bagian baru **Untuk usaha apa saja** (kasir, laundry, kos, booking), dan tombol WhatsApp melayang bila nomor diisi. Semua gerak hanya memakai transform/opacity dan mati bila pengguna memilih gerak dikurangi.
- **Web (#84):** nomor versi (dari `web/package.json`) tampil di halaman Masuk, footer Landing page, dan footer sidebar panel.
- **Uji browser (#83):** `scripts/uji-e2e.sh` membersihkan container dan file sementara dengan benar (jalur absolut; sebelumnya container uji tertinggal).
- **Uji browser (#82):** `scripts/uji-e2e.sh` membangun image produksi, menjalankan compose sementara, dan menjalankan `web/e2e/uji.mjs` (Playwright, 22 pemeriksaan: superadmin, pemilik, Landing page termasuk seret mouse dan sentuh, ponsel) lalu membersihkan. `pnpm --dir web panduan:gambar` membuat ulang gambar Panduan dari tampilan terbaru.
- **Sisa pola admin-crud (#81):** tombol **Muat ulang** di bilah filter (laporan, Tenant, Pengguna, Audit log); filter admin tersimpan di URL (`?cari=`, `?peran=`, `?status=`, `?tenant=`, `?aksi=`); **pemilih kolom** pada tabel dengan lebih dari 5 kolom (disimpan per tabel di peramban, dengan 5 kolom utama, pilih semua, kosongkan semua); tab **Grafik** untuk Audit log (per jenis aksi) dan Monitor sinkron (per status), `?tab=grafik`. Grafik dihitung dari data yang sudah dimuat di peramban dan digambar tanpa pustaka grafik.
- **Landing page admin (#80):** seret baris kini juga bekerja di layar sentuh (pegangan menangkap gerakan jari, baris di bawah jari ditandai, gulir otomatis dekat tepi layar); mouse tetap memakai drag-drop peramban dan panah tetap ada. Perbaikan: memindahkan isi paket ke paket lain kini benar-benar bekerja (keadaan seret sebelumnya terpisah per daftar). Diuji di browser dengan sentuhan dan mouse.
- **Uji (#79):** tes laporan gabungan dua kantor (gabungan = dua kali satu kantor, kantor terpisah sama) untuk laba rugi, arus kas, dasbor, laundry, kos, booking, kas, penjualan per kantor, dan stok. Dokumentasi zona waktu (waktu perangkat tanpa zona; hanya "hari ini" memakai WIB) di `docs/api/laporan.md`.
- **Akun banyak usaha (P56, #78):** menu Pengguna dan Pengaturan usaha kini bisa memilih usaha (`?usaha=<id>`, hanya usaha yang menjadi keanggotaan akun; di luar itu `403`). Pemilih Usaha tampil bila akun memegang lebih dari satu usaha.
- **Perbaikan dari uji compose produksi dan browser (#77):** `PORT` di `docker/.env` hanya mengatur port di host; port di dalam container dipaksa 3000 (sebelumnya `PORT=3100` membuat aplikasi mendengarkan di 3100 sementara compose memetakan ke 3000, sehingga tidak terhubung). Menyeret baris ke baris tepat di bawahnya kini memindahkan baris (sebelumnya tidak berpindah); baris yang diseret menempati posisi baris tujuan.
- **Docker (#76):** semua perintah `docker compose` di panduan memakai `-p container-usahaku` (nama proyek tetap). Catatan di `docker/README.md`: volume data bernama `container-usahaku_pgdata`, jadi data dari proyek lama dipindah lewat `pg_dump`.
- **Docker (#75):** semua konfigurasi Docker dipindah ke folder `docker/`: `Dockerfile`, `Dockerfile.dockerignore`, `docker-compose.yml`, `docker-compose.prod.yml`, `.env.example`, `build.sh`, dan `README.md`. Konteks build tetap root repo. Perintah compose kini `docker compose -f docker/docker-compose.yml ...`; compose produksi membaca `docker/.env`.
- **Docker (#74):** image produksi diperketat: cache build (pnpm, cargo), runtime berjalan sebagai pengguna biasa dengan `ca-certificates`, `.dockerignore` berupa daftar izin, dan skrip `docker/build.sh` yang membangun lalu memeriksa isi image (tanpa `.env`/`node_modules`, bukan root). Panduan di `docs/deploy.md` §0b.
- **Web (#73):** form Landing page admin dirapikan: tiap isian punya label dan petunjuk (bukan hanya placeholder), bagian dikelompokkan menjadi kartu Teks utama, Kontak, Fitur, Paket harga, dan Pertanyaan umum, judul ganda dihapus, dan tombol Simpan landing menempel di bawah layar.
- **Web (#72):** perbaikan visual dari cek browser: halaman sempit (Pengaturan usaha/aplikasi, Ganti kata sandi) rata kiri sejajar halaman lain; Ganti kata sandi memakai header halaman seperti menu lain; tombol aksi Pengaturan sistem sejajar; tombol tanpa bingkai diganti tombol sekunder; isi sel tabel rata tengah vertikal; judul ganda di Kredensial sinkron dihapus.
- **Panduan (#71):** gambar Panduan dibuat ulang dari tampilan terbaru (Masuk tanpa blok khusus dev, Ganti kata sandi, Dasbor, daftar Tenant, Lihat sebagai) dan teksnya diperbarui: kartu Dasbor, filter berchip dan drawer, daftar tab Laporan keuangan lengkap, serta langkah superadmin lewat menu Tenant. Kartu stat Kas lebih ringkas di ponsel.
- **Web (#70):** perbaikan dari cek browser: chip filter sebaris dengan tombol Filter, angka kartu statistik tidak terpotong di ponsel, nilai nol negatif tidak tampil "Rp -0", dan periode awal memakai tanggal setempat (sebelumnya UTC sehingga jam 00.00–07.00 WIB berhenti sehari lebih awal).
- **Laporan (P55, #69):** Dasbor, Penjualan per hari, Kas, dan Stok diuji sama dengan aplikasi desktop (data golden). Dasbor kini memakai `/laporan/dasbor` (pemasukan, pengeluaran, laba kotor, piutang, pemasukan per modul, barang terlaris, stok menipis) persis seperti ringkasan aplikasi. Stok memakai kolom stok barang, bukan jumlah mutasi; Kas per metode diurutkan dari terbesar.
- **Laporan (P54, #68):** laporan **Laundry**, **Sewa kos**, dan **Booking** sama dengan laporan di aplikasi desktop: `/laporan/laundry` (termasuk upah borongan), `/laporan/kos` (penerimaan, ditagih, sisa, per kamar), `/laporan/booking` (per kapster, per layanan, jam ramai). Diuji dengan data golden hasil kode inti UsahaKu. Tab baru di Laporan keuangan.
- **Web (P53, #67):** baris yang dipindah saat menyusun urutan landing juga beranimasi: pratinjau seret berupa salinan baris yang terangkat dan miring, lalu baris mendarat dengan efek membesar-mengecil dan sorotan sesaat di posisi barunya.
- **Web (P53, #67):** susun urutan landing kini beranimasi: baris bergeser halus saat dipindah, baris yang diseret memudar, dan tujuan ditandai. Animasi mengikuti pengaturan kurangi gerak.
- **Web (P53, #67):** Landing page admin: fitur, paket, isi paket, dan FAQ bisa disusun ulang dengan pegangan seret atau panah naik/turun; isi paket bisa dipindah antarpaket. Urutan hanya mengubah draf dan tersimpan bersama Simpan landing. Seret memakai HTML5 drag-drop (tidak jalan di layar sentuh; di ponsel pakai panah).
- **Web (P52, #66):** filter semua menu seragam: isian cepat di bilah, tombol Filter dengan lencana jumlah membuka drawer (Bersihkan semua / Terapkan), dan chip filter aktif yang bisa dilepas satu per satu.
- **Web (P51, #65):** semua daftar (tenant, pengguna, kantor, perangkat, audit, serial, token, dll.) memakai tabel berheader yang sama dengan kolom Aksi dan paginasi 10 baris; ponsel menampilkan kartu. Formulir dan konfirmasi memakai drawer kanan yang bisa diseret lebarnya (seperti aplikasi Layanan), bukan modal.
- **Web (P50, #64):** tampilan semua menu diseragamkan: header dengan aksi di kanan, satu kartu filter, daftar berpembatas dalam satu kartu atau tabel seragam, kartu statistik berikon, padding kartu sama. Standar tercatat di `dokumen/planning.md` §4.6.
- **Web (P49, #63):** semua menu memakai kerangka dan komponen yang sama (HalamanPanel, TabHalaman, BilahAlat, KartuStat, KartuData, Paginasi). Setiap halaman punya URL sendiri (`/panel/<halaman>`, `/masuk`), tab dan filter ada di query (`?tab=`, `?dari=&sampai=&kantor=`, `?tenant=`), dan daftar panjang dipaginasi 20 baris. Tombol Kembali dan muat ulang memulihkan halaman.
- **Akun banyak usaha (P48, #62):** satu akun pemilik bisa memegang beberapa usaha. Laporan menggabungkan semua usaha atau memilih satu lewat filter **Usaha** (`tenant_id`). Serial, sambungan sinkron, dan konfigurasi tetap per usaha. Superadmin menghubungkan akun yang sudah ada saat membuat tenant atau lewat Detail Tenant → Pengguna. `/auth/saya` menambah `usaha`. Menu Pengguna dan Pengaturan usaha masih memakai usaha pertama akun.
- **Laporan (P47, #60):** angka laporan keuangan sekarang sama dengan laporan aplikasi desktop dan dibuktikan tes golden yang memakai kode inti UsahaKu. Laba rugi memuat HPP retur, kerugian dan kelebihan barang, penyusutan aset, serta pos pendapatan lain per modul. Ditambah saldo kas, penjualan per barang dan per kategori (retur dikurangkan), per kasir dan shift, pajak dan biaya layanan, perbandingan dengan periode sebelumnya, serta posisi piutang dan utang per tanggal.
- **Superadmin (P46, #61):** tab Ringkasan Detail Tenant menampilkan **Laporan bulan ini** (omzet, transaksi, kas masuk dan keluar) tanpa impersonate.
- **Superadmin (P45, #58):** kartu **Perlu perhatian** di Dasbor: serial kedaluwarsa atau berakhir ≤30 hari, kantor tidak sinkron >24 jam, dan token berakhir ≤14 hari.
- **Laporan (P44, #59):** enam laporan setara desktop di menu Laporan keuangan: arus kas, jam ramai, penjualan per kategori, kasir dan shift, pajak (PPN, pembulatan, DPP), serta kerugian barang dan riwayat opname. Endpoint baru `/laporan/arus-kas|jam-ramai|kategori|kasir|pajak|kerugian`.
- **Laporan (P43, #57):** tab Laundry, kos, booking di Laporan keuangan: total dan status pesanan laundry, kamar terisi dan tagihan sewa kos, serta booking dan pendapatan yang selesai.
- **Web (P42, #56):** laporan Penjualan dan Laporan keuangan punya tombol **Unduh CSV (Excel)** dan **Cetak / simpan PDF**. Sisi klien; tanpa perubahan API.
- **Laporan pemilik (P41, #54):** menu Laporan keuangan dengan Laba rugi, Transaksi, Pembelian, Piutang pelanggan, dan Utang supplier dari data sinkron. Laba bersih berupa perkiraan (HPP retur dan selisih stok belum dihitung).
- **Web (P40, #55):** pemilik dan manajer punya menu **Pengaturan aplikasi**: akun (email, peran, usaha, ganti kata sandi), atur ulang pilihan tampilan Daftar/Kartu, dan tentang aplikasi.
- **Pengaturan sistem (P38, #52)** — Superadmin dapat menyimpan rentang skema sinkron dan kunci penerbit terenkripsi di database, lalu kembali ke bawaan server. Migrasi `0011` berjalan saat server dimulai.
- **Web (P37, #51):** tombol memakai ukuran dan jarak yang sama di seluruh aplikasi. Daftar tenant, pemilih tampilan, panel formulir dan aksi sinkron lebih mudah digunakan di ponsel.

- **Superadmin (P39, #53):** menu Dasbor (ringkasan tenant, lisensi, sinkron), Riwayat sinkron (jumlah diterima/dilewati/ditolak per batch), dan Perangkat sinkron (database desktop terikat, lepas ikatan). Migrasi `0012` membuat tabel `riwayat_sinkron`.
- **Web (P36, #50):** menu Tenant superadmin dirombak: daftar ringkas dengan pencarian, lalu halaman Detail bertab (Ringkasan, Pengguna, Kantor, Serial, Sinkron). Serial dan Personal Token menampilkan masa berlaku dan peringatan hampir berakhir. Semua form memakai validasi bahasa Indonesia dengan isian salah berwarna merah dan fokus otomatis ke isian pertama yang salah.
- **Sinkron (P35, #49):** Personal Token punya batas kedaluwarsa (`berlaku_hari`, bawaan 365 hari, maksimal 3650). Token yang lewat batas ditolak seperti token dicabut. Migrasi `0010`.
- **Serial (P34, #48):** superadmin bisa membuat serial UK1 langsung di web (nama, tanggal berakhir, maksimum perangkat). Serial tampil sekali dan otomatis terdaftar. Aktifkan dengan `KUNCI_PENERBIT_SERIAL`.
- **Sinkron (P33, #47):** pengelolaan kredensial pindah ke Detail Tenant (tanpa dropdown usaha), Secret Key bisa dibuat ulang, dan tombol **Unduh panduan PDF** mencetak lembar serah terima beserta langkah di desktop.
- **Web (P32):** landing page didesain ulang: hero dengan pratinjau laporan, fitur berpola kisi, langkah berpenghubung, harga dengan paket sorotan, dan pita kontak. Di mobile navigasi pindah ke bilah tab bawah dengan laci Menu dan penanda bagian aktif.
- **Web (P32):** di mobile menu utama pindah ke bilah tab di bawah layar (gaya PWA) dengan tab Lainnya untuk menu sisanya.
- **Web (P32):** halaman form (Pengguna, Pengaturan usaha, Ganti kata sandi, Konfigurasi landing) punya template mobile sendiri: formulir di panel, matriks hak sebagai kartu, bilah simpan menempel di bawah.
- **Web (P28):** landing page, dasbor pemilik, filter laporan, dan halaman superadmin memakai layout adaptif. Di bawah 1024 px panel memakai bilah atas dengan menu laci, tabel ringkas berubah menjadi kartu, dan filter serta formulir dibuka di panel bawah. Desktop tetap memakai sidebar dan tabel. Filter dan isian formulir bertahan saat lebar layar berubah, dan halaman tidak dimuat ulang.
- **Web (P30):** panel menggunakan komponen Daftar/Kartu bersama dengan pilihan tersimpan per daftar. Superadmin bisa membuka Detail Tenant dari Tenant & serial untuk melihat profil, pengguna, kantor, dan pemakaian kuota serial.
- Kredensial sinkron dipindah ke Superadmin (cetak lembar serah terima, token tampil sekali), satu kantor hanya menerima satu database sampai ikatan dilepas (P31, #45). Desktop wajib mengirim `X-Sumber-Id`; pasangan UsahaKu menyusul.
- **Superadmin (P29):** menu Monitor sinkron menampilkan status dan versi skema kantor pada tenant aktif, dengan filter tenant, status, dan pencarian. Desktop memakai tabel dan mobile memakai kartu.

- Pemilik dapat mengelola Secret Key dan Personal Token per kantor untuk sinkron laporan desktop melalui API v2 (P27, #39). Isi `KUNCI_ENKRIPSI_SINKRON` untuk mengaktifkan fitur. Migrasi dan pengisian kunci lama berjalan saat server dimulai.

- **Dokumen (P28):** menetapkan layout adaptif desktop dan mobile untuk landing page serta dasbor, termasuk ambang pemilihan template dan kriteria penerimaan.

- **Web (P26):** landing, Masuk, laporan, dan panel pengelolaan memakai komponen INA Digital dari tema Layanan (IDDS Vue 1.6.70) dan font Inter lokal. Panel memiliki sidebar yang dapat diciutkan, bilah atas, dan navigasi seluler. Baris barang pada tampilan gabungan menampilkan nama kantor. Tangkapan layar Panduan diperbarui. Isi konfigurasi landing dan kontrak API tetap kompatibel.

- **Sinkron desktop:** rancangan API v2 memakai Secret Key usaha dan Personal Token kantor. Serial tetap khusus lisensi.


- **Superadmin (P25):** menu Pengguna menampilkan email, peran, status, dan nama usaha. Superadmin dapat mereset kata sandi akun tenant dengan pencabutan sesi dan audit. Daftar pemilik di Tenant & serial hanya memuat pemilik.

- **Pengaturan usaha (P24):** pemilik dapat mengubah nama usaha, email kontak, dan nomor telepon. Perubahan profil dicatat di audit dan nama usaha di sidebar diperbarui setelah disimpan. Server menerapkan migrasi `0007_kontak_tenant.sql` saat mulai.

- **Pengguna (P23):** pemilik dapat menambah akun, mengubah peran dan status, serta mereset kata sandi pengguna tenant. Halaman Pengguna menampilkan matriks hak akses. Manajer dapat membaca laporan tenant. Perubahan akun dicatat dan mencabut sesi aktif. Migrasi `0006_peran_manajer.sql` diterapkan saat server dimulai.

- **Web (P22):** lebih ramah pengguna: isian berlabel dengan petunjuk (Masuk, Ganti sandi, Tenant, Serial), pesan validasi berbahasa Indonesia, filter laporan berlabel dengan pintasan periode (Hari ini / 7 hari / Bulan ini), grafik omzet bertanggal dengan nilai tertinggi, stok menipis memakai ikon dan penjelasan (bukan hanya warna), pesan berhasil setelah aksi admin, dan keterangan saat daftar kosong.
- **Auth (P20):** login dev tanpa kata sandi seperti aplikasi Layanan: `DEV_LOGIN=1` mengaktifkan `GET /auth/dev/akun` dan `POST /auth/dev/masuk` (hanya akun seed `*@contoh.id`, mati bila `PUBLIC_URL` https, tercatat `login.dev`); tombol "Masuk sebagai" di halaman login.

- **Dokumen:** butir `P20` (login dev tanpa kata sandi, `DEV_LOGIN=1`) dan kontraknya di `docs/api/auth.md`.

- **Web (P21):** menu dasbor lengkap. Pemilik: Dasbor (kartu, tren omzet, barang terlaris, stok menipis), Penjualan (per hari/barang/kantor), Kas (total, per metode, per hari), Stok (cari, filter menipis), Kantor (status sinkron, tanda usang). Superadmin: Tenant & serial, Audit log, Landing page. Memakai API yang ada, tanpa endpoint baru.

- **Dokumen:** butir `P21` (menu dasbor lengkap) dan rancangannya di `dokumen/planning.md` bagian 4.2.

- **Landing (P17):** isi landing diatur superadmin dari web: judul, fitur, langkah, paket harga, FAQ, WhatsApp/email, footer. `GET /landing` (publik), `PUT /admin/landing` (superadmin, audit `landing.ubah`), migrasi 0005; landing menyembunyikan harga/FAQ/kontak bila kosong. `seed-dev` mengisi paket contoh.

- **Dokumen:** butir `P17` (landing page berkonfigurasi: harga, FAQ, kontak) dan kontrak `docs/api/landing.md` ditambahkan.

- **Web (P19):** redesain mengikuti desain Layanan (INA Mohuyula): tema ungu, font Inter, kartu berborder; dasbor memakai layout sidebar (Laporan/Superadmin, Panduan, Ganti kata sandi, Keluar; laci di HP); landing page dan halaman Masuk didesain ulang. Tanpa perubahan API.
- **Web (P16):** landing page publik untuk pengunjung tanpa sesi (fitur, cara kerja, tombol Masuk); pengguna yang sudah login langsung ke aplikasi.

- **Dokumen:** butir `P16` (landing page publik) ditambahkan ke ROADMAP dan rancangannya ke `dokumen/planning.md` bagian 4.1.

- **Pengembangan:** perintah `usaha-pusat seed-dev` mengisi data contoh (superadmin, pemilik, tenant, 2 kantor, data laporan 3 hari); idempoten, ditolak bila `PUBLIC_URL` https.

- **Dokumen:** README menjelaskan langkah membuat superadmin, tenant, dan login untuk pengembangan (belum ada seeder).

- **Web (P9):** spanduk "Anda melihat sebagai …" dengan tombol Berhenti saat sesi impersonate; akun superadmin tanpa impersonate melihat halaman info. Pemilihan tenant belum ada antarmukanya: `GET /admin/tenant` hanya mengembalikan email pemilik, belum id.

- **Pengerasan (P11, sebagian):** `scripts/backup.sh` (pg_dump + retensi), `docs/operasi.md` (cadangan, pulihkan, pemantauan), dan draf `docs/kebijakan-privasi.md`. Rate limit (#14) dan audit log menyusul.

- **Dokumen:** README berisi panduan menjalankan, tes, dan deploy untuk pengembangan.

- **Web (P8):** halaman login dan laporan pemilik (ringkasan, barang terlaris, stok menipis; filter tanggal dan kantor atau gabungan; waktu sinkron terakhir). Mengikuti kontrak `docs/api/laporan.md` dari P7; belum dicoba terhadap server sungguhan.

- **Deploy (P10):** `docker-compose.prod.yml` (image jadi dari CI, tanpa build di server) dan `docs/deploy.md` (hosting gratis Neon + Cloud Run/Render, server sendiri, pindah hosting, pembaruan).

- **Dokumen:** rencana, kontrak API, dan alur kerja awal ditulis.
- **Dokumen:** teknologi ditetapkan: Rust (Axum, SQLx) + PostgreSQL, web Vue 3/shadcn-vue, dikemas Docker agar bisa pindah dari hosting gratis ke server sendiri; crate protokol bersama dengan aplikasi UsahaKu.
- **Server (P1):** kerangka monorepo: `server/` Rust (Axum) dengan `GET /health` dan penyajian web, `web/` Vue 3 + Vite + Tailwind v4 + shadcn-vue, Dockerfile, docker-compose, dan CI GitLab (tes, clippy, build image).
- **Database (P2):** skema PostgreSQL awal (users, sesi, tenant, kantor, serial, perangkat, data sinkron, log impersonate) di `migrations/`; server membaca `DATABASE_URL` dan menjalankan migrasi saat start.
- **Login (P3):** `POST /auth/login`, `POST /auth/logout`, `GET /auth/saya` (argon2, sesi di Postgres disimpan sebagai hash, cookie HttpOnly, batas 5 percobaan gagal per 15 menit); perintah `usaha-pusat buat-superadmin`; `GET /health` kini sesuai kontrak (JSON + cek database, 503 bila database mati).
- **CI/CD:** ditunda; `.gitlab-ci.yml` diganti nama menjadi `.gitlab-ci.yml.nonaktif` (isinya tetap, ganti nama lagi untuk mengaktifkan).
- **Protokol (P12):** server memakai crate bersama `usahaku-protocol` (git dependency, terkunci tag `protocol-v0.2.0`); awalan `/api/v1` kini berasal dari crate itu. Build Docker perlu `--ssh default` karena repo UsahaKu privat.
- **Admin (P4):** `GET/POST /admin/tenant` (buat tenant + akun pemilik), `GET/POST /admin/serial` (daftarkan serial UK1, hanya hash disimpan), `POST /admin/serial/{id}/cabut`; hanya superadmin. Migrasi 0002: `serial_terdaftar.berakhir` jadi `date`. Keputusan terbuka 1–2 diputuskan: kunci penerbit tetap offline (opsi A), batas perangkat diatur admin.
- **Aktivasi (P5):** `POST /aktivasi` (tipe dari `usahaku-protocol`; batas perangkat tanpa balapan; perangkat sama dapat token baru), `GET /lisensi/status`, `POST /lisensi/lepas`; token perangkat acak dengan hash tersimpan.
- **Sinkron masuk (P6):** `POST /sinkron/push` (idempoten, `updated_at` terbaru menang, soft delete, tabel dan kolom gambar divalidasi, boleh gzip, `X-Skema-Versi`) dan `GET /sinkron/status`; hanya serial aktif; kantor selalu dari token perangkat.
- **Laporan (P7):** `GET /kantor`, `/laporan/ringkasan`, `/laporan/penjualan` (per hari/barang/kantor), `/laporan/kas`, `/laporan/stok` dari data tersinkron; tenant selalu dari sesi; respons memuat `data_per`. Migrasi 0003: fungsi `angka()` dan `tanggal()` agar data rusak dari perangkat tidak menggagalkan laporan.
- **Impersonate (P9):** `POST /admin/impersonate` (sesi pemilik 1 jam bertanda `impersonated_by`, tercatat satu transaksi), `POST /admin/impersonate/berhenti`, `GET /admin/impersonate-log`; sesi impersonate tidak bisa memakai admin atau impersonate lagi.
- **Pengerasan (P11, bagian 1):** batas permintaan per alamat IP untuk `/auth/login` (20/menit) dan `/aktivasi` (10/menit) → 429; `PROXY_TERPERCAYA` untuk membaca alamat klien di belakang reverse proxy.
- **Pengerasan (P11, bagian 3):** audit log aksi penting (login, logout, tenant, serial, impersonate, perangkat) di tabel `audit_log` dan `GET /admin/audit-log`; tanpa rahasia. Migrasi 0004.
- **Web superadmin (P13):** halaman superadmin: daftar dan buat tenant (+ akun pemilik), daftarkan dan cabut serial, tombol "Lihat sebagai" untuk impersonate. `GET /admin/tenant` kini memuat `pemilik: [{id, email}]`.
- **Dokumen:** README menjelaskan bahwa server membaca variabel lingkungan (bukan `.env`) dan memperbarui langkah akun superadmin.
- **Web superadmin (P14):** tampilan audit log (waktu, aktor, aksi, target, IP) dengan filter aksi di halaman superadmin.
- **Server:** `.env` dimuat otomatis saat start (variabel lingkungan yang sudah ada tidak ditimpa); `WEB_DIR` bawaan menjadi `web/dist` dan `.env.example` tidak lagi menimpa `WEB_DIR` image Docker.
- **Login (P15):** `POST /auth/ganti-kata-sandi` (kata sandi lama diverifikasi dan dibatasi 5 kali salah per 15 menit, sesi lain dicabut, tercatat di audit log, ditolak untuk sesi impersonate) dan form "Ganti kata sandi" di web.
- **Web:** saat server mati atau proxy membalas 5xx tanpa pesan, login dan halaman lain menampilkan "Server tidak terjangkau…", bukan "Terjadi kesalahan".
- **Web (P18):** menu **Panduan** dengan tangkapan layar (masuk, ganti kata sandi, laporan, tenant/serial, lihat sebagai); bagian superadmin hanya untuk superadmin. Perbaikan: panel "Ganti kata sandi"/"Panduan" tidak lagi terbawa ke akun berikutnya setelah keluar.
