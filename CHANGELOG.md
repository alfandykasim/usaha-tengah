# Catatan Perubahan — UsahaCentrall

## Belum dirilis

- **Dockerfile di akar repo** (#194): `Dockerfile` dan `Dockerfile.dockerignore` dipindah dari `docker/` ke akar, karena pembangun seperti Back4app memakai folder Dockerfile sebagai context build (galat `docker/web/package.json: no such file`). `fly.toml`, `docker/build.sh`, dan compose disesuaikan.

- **Build tanpa SSH** (#193): crate `usahaku-protocol` 0.13.0 disalin ke `crates/protocol` sebagai path dependency, sehingga image Docker bisa dibangun dari repo publik (mis. Back4app) tanpa akses ke repo privat UsahaKu. Setiap kenaikan protokol harus disalin lagi dari tag `protocol-v*` UsahaKu.

## 0.0.20 — 2026-12-24

- **Laporan Rental waktu, Loker, dan Warung & Kafe** (#191): menu baru di kelompok Layanan. Rental: sesi, menit pakai, paket, jualan tambahan, per unit. Loker: barang diambil, masih dititip, denda, iuran langganan, per jenis. Warung & Kafe ditambah bawa pulang/antar, waktu siap, per stasiun, dan jam ramai. Endpoint `GET /laporan/rental` dan `GET /laporan/loker`.

- **Protokol 0.13.0** (#189 dan #190, pasangan `alfandy/usahaku#346` dan `#351`): Center menerima tabel `rental_items` (jualan tambahan sesi Rental), `locker_subs` dan `locker_sub_bills` (langganan bulanan Loker); total 75 tabel. Protokol 0.12.0 tidak diberi tag sendiri; tag `protocol-v0.13.0` mencakup keduanya.
- **Protokol 0.11.0** (#188, pasangan `alfandy/usahaku#342`): Center menerima tabel Rental Waktu (`rental_rates`, `rental_units`, `rental_packages`, `rental_sessions`) dan Loker (`locker_types`, `locker_units`, `locker_items`); total 72 tabel.

## 0.0.19 — 2026-12-23

- **Protokol 0.10.0** (#185): Center menerima tabel `recipe_items` dan `fnb_line_payments` dari aplikasi desktop.

- **Resep dan pisah bayar Warung & Kafe** (#185, pasangan `alfandy/usahaku#320` dan `#321`): protokol 0.10.0, Center menerima `recipe_items` (resep menu) dan `fnb_line_payments` (pembayaran per porsi) (total 65 tabel). Penyimpanan generik, tanpa migrasi. Tag `protocol-v0.10.0` harus ada di repo UsahaKu sebelum Center dibangun; Center di-deploy **sebelum** aplikasi desktop yang mengirim tabel itu dirilis.

## 0.0.18 — 2026-12-23

- **Menu pemilik dikelompokkan** (#183): Dasbor dan Perlu perhatian di atas, lalu enam kelompok lipat (Penjualan & Kas, Stok & Pembelian, Layanan, Keuangan, Tim, Data & Sistem); hanya kelompok halaman aktif yang terbuka. Ada kotak Cari menu dan lencana jumlah di Perlu perhatian. Superadmin tetap satu daftar.

## 0.0.17 — 2026-12-23

- **Menu Parkiran dan foto kendaraan** (#181): menu Parkiran di sidebar; daftar karcis menampilkan foto masuk/keluar yang dibaca dari penyimpanan S3/WebDAV kantor lewat `GET /laporan/gambar/parkir/{id}` (id `<karcis>-<masuk|keluar>`), sama seperti foto produk. Kantor tanpa penyimpanan gambar tidak menampilkan foto.

## 0.0.16 — 2026-12-23

- **Jurnal umum, Buku besar, dan Neraca saldo** (#179): menu baru Jurnal umum (`GET /laporan/akuntansi`) dihitung dari data sinkron dengan aturan `ledger.rs` aplikasi desktop, termasuk PPN keluaran, selisih laci shift, dan jurnal penyesuaian. Daftar nota janggal belum ada.
- **Warung & Kafe** (#179, pasangan #177): protokol 0.8.0, Center menerima `fnb_orders` dan `fnb_order_lines` (total 63 tabel); tab Warung & Kafe di Laporan keuangan (`GET /laporan/fnb`).
- **Parkiran: daftar karcis** (#179): tab Parkiran memuat 200 karcis terbaru (plat, masuk, keluar, tarif, denda). Foto kendaraan belum ditampilkan.
## 0.0.15 — 2026-12-23

- **Laporan Parkiran dan Jurnal manual** (#176): dua tab baru di Laporan keuangan (`GET /laporan/parkir`, `/laporan/jurnal-manual`) dengan angka sama seperti aplikasi desktop; sebelumnya data ini hanya tampil sebagai tabel mentah di Semua data.
- **Protokol 0.7.0** (#174, pasangan `alfandy/usahaku#295`): pin `usahaku-protocol` naik dari 0.5.0 ke `protocol-v0.7.0`; Center menerima 7 tabel baru (`parking_types`, `parking_subs`, `parking_sub_bills`, `parking_sessions`, `manual_journals`, `manual_journal_lines`, `price_history`), total 61. Tanpa migrasi (penyimpanan generik). Registri `docs/api/tabel-sinkron.md` dibenahi. **Deploy Center sebelum merilis desktop dengan parkiran.**
- **Mode gelap dan bahasa di landing page** (#172): sakelar tema dan ID/EN kini ada di header landing (desktop dan ponsel), bukan hanya di halaman login. Teks bawaan landing diterjemahkan ke Inggris; konten yang diisi admin tampil apa adanya.

## 0.0.14 — 2026-12-20

- **`usaha-pusat reset-sandi <email>`** (#170): mengganti kata sandi akun mana pun dari terminal (kata sandi diminta dua kali), mengakhiri semua sesinya, dan mencatat audit. Untuk superadmin yang lupa kata sandi tanpa SMTP.
- **`buat-superadmin` meminta kata sandi dua kali** (#168): di terminal interaktif kata sandi diminta dua kali tanpa tampil di layar; lewat pipe tetap satu baris stdin.
- **Pemasang: ulangi kata sandi** (#167): halaman pemasang meminta kata sandi superadmin dua kali dan punya tombol Tampilkan, agar salah ketik tidak mengunci akun pertama.
- **Pemasang pertama kali tanpa database** (#165): bila `DATABASE_URL` kosong dan belum ada konfigurasi tersimpan, server membuka halaman instalasi di `/` untuk memilih database (Supabase atau PostgreSQL sendiri), menguji koneksi, menjalankan migrasi, membuat superadmin pertama, dan menyimpan alamat ke `KONFIGURASI_DIR/konfigurasi.json`; lalu server lanjut ke mode normal tanpa restart. Dijaga token (`TOKEN_PASANG` atau acak di log) dan terkunci setelah 10 token salah. Image Docker: volume `/data/konfigurasi`. Kontrak: `docs/api/pasang.md`.
- **Pemasang pertama kali tanpa database** (#165, volume Fly #166): bila `DATABASE_URL` kosong dan belum ada konfigurasi tersimpan, server membuka halaman instalasi di `/` untuk memilih database (Supabase atau PostgreSQL sendiri), menguji koneksi, menjalankan migrasi, membuat superadmin pertama, dan menyimpan alamat ke `KONFIGURASI_DIR/konfigurasi.json`; lalu server lanjut ke mode normal tanpa restart. Dijaga token (`TOKEN_PASANG` atau acak di log) dan terkunci setelah 10 token salah. Image Docker: volume `/data/konfigurasi`. Kontrak: `docs/api/pasang.md`.
- **Perbaikan tombol Detail/Aksi di tabel** (#164): teks tombol tidak lagi terpecah per huruf pada tabel sempit, dan tombol aksi tidak lagi punya kolom sendiri: ia melayang di atas baris, menempel di tepi kanan saat tabel digulir, dan muncul saat kursor ada di baris itu (selalu tampil di layar sentuh), hanya berupa ikon dengan tooltip di layar laptop ke atas, sedangkan di ponsel dan tablet tombol tampil biasa (ikon dan teks, tanpa hover); berlaku di semua halaman.
- **Rincian barang per pembelian dan per pesanan pembelian** (#163): `GET /api/v1/laporan/pembelian/{id}` dan `/laporan/pesanan-pembelian/{id}` (`?kantor_id=` wajib) dan tombol **Rincian** yang membuka drawer. Daftar pembelian kini menyertakan `kantor_id`. Kontrak: `docs/api/laporan.md`.
- **Rincian isi transaksi per struk** (#162): `GET /api/v1/laporan/transaksi/{id}?kantor_id=` (kasir, barang, pembayaran) dan tombol **Struk** di tab Transaksi yang membuka drawer. Daftar transaksi kini menyertakan `kantor_id`. Kontrak: `docs/api/laporan.md`.
- **Drawer rincian di semua tabel** (#161): tombol **Detail** pada tiap baris (kasir, transaksi, produk, dan lainnya) membuka drawer kanan berisi semua kolom, termasuk yang disembunyikan lewat pemilih kolom. Tanpa perubahan API.
- **Foto produk dari penyimpanan kantor** (#160): klien mengirim pengaturan S3/WebDAV-nya ke `PUT /api/v2/sinkron/penyimpanan` (disimpan terenkripsi per kantor), dan Center membaca `produk/indeks.json` serta `produk/<id>-<sidik>.img` untuk `GET /api/v1/laporan/gambar/produk/{id}`; halaman **Produk** menampilkan thumbnail. Gambar tidak disalin ke database atau disk Center; alamat jaringan dalam ditolak. Migrasi `0026`. Kontrak: `docs/api/media.md`. Perlu Issue pasangan di UsahaKu untuk mengirim pengaturan.
- **Laporan Pesanan pembelian, Promo, Member, dan Pinjaman dan aset** (#159): empat endpoint `GET /api/v1/laporan/{pesanan-pembelian,promo,member,pinjaman-aset}` dan menu barunya (hanya baca): pesanan ke pemasok dengan sisa yang belum diterima, aturan promo, saldo dan poin member, pinjaman dengan cicilan berikut, penyusutan aset, dan biaya berulang. Kontrak: `docs/api/laporan.md`.
- **Laporan absensi dan gaji** (#158): `GET /api/v1/laporan/absensi-gaji?bulan=YYYY-MM` dan halaman **Absensi dan gaji** (dengan pilih bulan) menampilkan per karyawan hari wajib, hadir, terlambat, tidak hadir, serta slip gaji (pokok, komisi, bonus, potongan, total, status dibayar). Angka kehadiran sama dengan ringkasan bulan desktop. Kontrak: `docs/api/laporan.md`.
- **Laporan jadwal kerja** (#157): `GET /api/v1/laporan/jadwal-kerja` dan halaman **Jadwal kerja** menampilkan nama karyawan, nama hari kerja, jam, toleransi, serta hari libur usaha. Menggantikan tampilan mentah dari #156. Kontrak: `docs/api/laporan.md`. Menu baru **Absensi dan gaji** (tabel `attendance`, `payslips`); tabel `promos`, `purchase_orders`, `purchase_order_items` kini punya nama dan tampil di **Semua data** (Pembelian memuat pesanan pembelian).
- **Protokol 0.5.0** (#156): pin `usahaku-protocol` naik ke `protocol-v0.5.0`; Center menerima tabel sinkron `work_schedules` dan `holidays` (54 tabel). Perlu deploy sebelum desktop dengan M13b-1 dirilis.
- **Menu Jadwal kerja** (#156): halaman baru untuk melihat tabel `work_schedules` (jam dan hari kerja karyawan) dan `holidays` (hari libur usaha), hanya baca, lewat penjelajah data yang sudah ada; tanpa endpoint baru.
- **Registri tabel sinkron** (#154, dokumen saja): `docs/api/tabel-sinkron.md` memetakan semua tabel dan kolom sinkron UsahaKu (52 diterima, 2 menunggu protokol 0.5.0, rencana lain) dan menetapkan aturan Center lebih dulu dari desktop.

## 0.0.13 — 2026-12-17

- Rilis pembaruan aplikasi bisa lewat **link luar** (GitLab Releases, R2, dan sejenisnya) selain unggah ke server, sehingga installer tidak hilang saat disk server dibersihkan; tanda tangan tetap disimpan di server (#152).

## 0.0.12 — 2026-12-17

- **Pembaruan aplikasi** (#150): superadmin mengunggah installer Linux, Windows, dan Android lewat menu **Pembaruan aplikasi**; endpoint publik `GET /api/v1/pembaruan/{target}/{arch}/{versi}` (format updater Tauri) dan unduhan berkas dilayani dari folder `PEMBARUAN_DIR` (volume `/data/pembaruan` di Docker). Kontrak: `docs/api/pembaruan.md`.

## 0.0.11 — 2026-12-17

- `GET /api/v2/sinkron/status` kini menyertakan `token_berakhir` (masa berlaku Personal Token yang dipakai, `null` bila tanpa batas) agar desktop bisa memperingatkan kasir sebelum token habis; aditif, klien lama tidak terpengaruh (#148, pasangan alfandy/usahaku#137).

- ADR 0001 diperbarui dari pemeriksaan kode UsahaKu 0.7.16: perilaku desktop saat token ditolak (`401`) dan saat kredensial diganti ke tenant/kantor lain; celah token habis yang tidak terlihat kasir dicatat dengan Issue pasangan alfandy/usahaku#137 (#147).

## 0.0.10 — 2026-12-17

- **Tabel absensi, gaji, dan purchase order diterima (#145):** dependensi `usahaku-protocol` naik ke 0.4.0 (52 tabel sinkron: `attendance`, `payslips`, `purchase_orders`, `purchase_order_items`). Data UsahaKu 0.7.16 tersinkron dan terlihat di menu **Semua data**. Pasangan alfandy/usahaku#134.
- Cadangan database otomatis harian (7 terakhir, bisa diunduh di tab Cadangan) dan email peringatan ke superadmin saat ada galat server atau CPU/memori/disk di atas garis bahaya selama 3 menit; jeda 1 jam per jenis (#144).

## 0.0.9 — 2026-12-17

- Klien Postgres untuk cadangan dan pemulihan mengikuti versi database yang tersambung: versi mayor yang sama (mis. server 17 → pg_dump 17), bila tidak ada versi terdekat yang lebih baru (#142).

## 0.0.8 — 2026-12-17

- Unduh cadangan tidak lagi gagal (503) bila `pg_dump` di PATH lebih tua dari server Postgres: server memakai klien versi tertinggi di `/usr/lib/postgresql/*/bin`. Unduhan cadangan dan `.log` lewat tombol sehingga galat tampil sebagai pesan, bukan halaman galat browser. Tab Log diberi paginasi 25 baris (#140).

## 0.0.7 — 2026-12-17

- **Tabel `promos` diterima (#138):** dependensi `usahaku-protocol` naik ke 0.3.0 (48 tabel sinkron). Promo & voucher dari UsahaKu 0.7.14 ikut tersinkron dan terlihat di menu **Semua data**. Pasangan alfandy/usahaku#128.
- Sistem & log dibagi tab Ringkasan, Grafik, Log, Database, dan Cadangan. Grafik metrik host (CPU, memori, disk, koneksi database) diperbarui langsung tiap 5 detik dengan tombol jeda/putar dan garis batas aman (hijau) serta bahaya (merah). Log bergaya Laravel: klik untuk detail konteks dan stack trace, unduh berkas `.log`. Tab Database menambah koneksi maks, kueri lama, cache hit, dan tabel terbesar (#137).

## 0.0.6 — 2026-12-17

- Sakelar tema (ikon matahari/bulan) dan bahasa (ID/EN) di bilah atas panel dan halaman Masuk (#135).

## 0.0.5 — 2026-12-17

- Panduan dan README diperbarui: menu Analisis, kop cetak dan Selisih kas per kasir di Laporan keuangan, unduh data usaha (.json), paket langganan, tampilan tema/bahasa, kode cadangan 2FA, dan pulihkan dari cadangan (#133).
- **Pengaturan tampilan (#126):** mode gelap (Terang / Gelap / Ikuti sistem) dan pilihan bahasa Indonesia / English, tersimpan per browser. Pilihannya ada di halaman Masuk dan di Keamanan akun; tema diterapkan sebelum tampilan pertama sehingga tidak berkedip. Bahasa English baru mencakup kerangka aplikasi (menu panel, header, halaman Masuk termasuk langkah 2FA dan pengaturan awal); halaman lain tetap bahasa Indonesia.
- Menu Analisis untuk pemilik: perbandingan antar kantor (penjualan, rata-rata nota, retur, shift selisih kas), pelanggan teratas dan yang lama tidak kembali, dan prediksi stok habis dari rata-rata penjualan (#127, #128, #129).
- Paket langganan per tenant (nama paket, batas kantor, berlaku sampai) diatur superadmin di detail tenant; kantor baru ditolak bila batas tercapai atau paket berakhir (sinkron kantor lama tetap jalan); superadmin dan pemilik diberi tahu 14 hari sebelum berakhir (#132, pasangan alfandy/usahaku#126).
- Unduh semua data satu usaha (JSON: kantor dan semua data sinkron) oleh pemilik di Pengaturan usaha dan oleh superadmin di detail tenant (#131).
- Laporan keuangan: kop laporan (usaha, kantor, periode) saat dicetak atau disimpan PDF, dan rekap selisih kas per kasir di tab Kasir & shift (#130).

## 0.0.4 — 2026-12-16

- Sistem & log: pulihkan database dari file cadangan `.dump` langsung dari menu (superadmin, konfirmasi ketik PULIHKAN). Satu transaksi, file rusak tidak mengubah data, cadangan versi lama otomatis dimigrasi (#124).
- Kode cadangan verifikasi dua langkah: 10 kode sekali pakai tampil saat 2FA diaktifkan, bisa dipakai di langkah kode login saat ponsel hilang, dan bisa dibuat ulang dari Keamanan akun (#123).
- Dasbor: grafik tren omzet bisa dikelompokkan Harian/Mingguan/Bulanan, dan grafik omzet kasir per kantor bila usaha punya lebih dari satu kantor (#122).

## 0.0.3 — 2026-12-16

- **Menu Sistem & log (#121):** superadmin memantau production tanpa terminal: status server (versi, lama menyala, memori, database, galat 24 jam), log galat/peringatan tersimpan 30 hari di database (termasuk panic) dan log terbaru sejak server menyala, dengan filter, pencarian, dan Unduh CSV; tombol **Unduh cadangan database** (`pg_dump`, image kini berisi `postgresql-client` 17). Endpoint `/admin/sistem/status|log|cadangan`; migrasi `0019`.
## 0.0.2 — 2026-12-16

- **Pengaturan awal (#120):** server tanpa superadmin menampilkan form **Pengaturan awal** di halaman Masuk untuk membuat superadmin pertama lalu langsung masuk; setelah ada superadmin, form dan endpoint tertutup. Endpoint `GET|POST /auth/awal`.
- **Dokumen: deploy ke Fly.io dan Panduan fitur baru (#117):** `README.md` punya bagian **Deploy ke Fly.io** langkah demi langkah (flyctl, app dan Fly Managed Postgres paket `dev-256`, rahasia dan cadangan kunci enkripsi, build lokal, superadmin pertama, reset 2FA, pembaruan dengan `fly mpg backup create`, biaya dan batas); `docs/deploy.md` bagian 1b kini merujuk ke sana (sebelumnya menyebut paket `developer` yang tidak dikenal flyctl). Menu **Panduan** di web: bagian Keamanan akun dirapikan menjadi langkah menyalakan, memakai, mematikan, dan mereset verifikasi dua langkah; bagian baru **Unduh CSV (Excel) dan cetak PDF**, **Perlu perhatian** (pemilik), **menu Pengguna** (Reset 2FA, nonaktifkan akun) dan **pengaturan sistem** (tab Aplikasi) untuk superadmin, serta nonaktifkan/hapus tenant. Gambar baru `dua-langkah.png` (QR disamarkan), `perhatian.png`, dan `aplikasi.png` dibuat oleh `pnpm --dir web panduan:gambar`.
- **Uji browser (#119):** pemeriksaan ganti kata sandi tidak lagi gagal karena teks keberhasilan kini tampil di halaman dan di toast.
- **Laporan: perbandingan periode dan kantor nonaktif (#118):** kartu Pemasukan, Pengeluaran, dan Laba kotor di Dasbor menampilkan naik/turun (%) dibanding periode sebelumnya yang sama panjang. Kantor nonaktif ditandai "(nonaktif)" di pilihan kantor filter dan "Nonaktif (tidak disinkron)" di tabel Sinkronisasi kantor; Monitor sinkron memberi status `nonaktif`, dan Perlu perhatian/ringkasan superadmin tidak lagi menghitungnya terlambat. Datanya tetap terbaca di laporan. Toast spesifik untuk ganti kata sandi dan reset kata sandi.
- **Landing page dan toast (#114):** pratinjau di hero Landing page kini tangkapan layar asli Dasbor berisi data contoh (versi desktop dan ponsel di `web/public/landing/`, dengan teks alternatif), menggantikan grafik tiruan; dibuat ulang dengan `pnpm --dir web landing:gambar` dan sengaja tanpa logo atau nama aplikasi. Teks bawaan Landing yang menyebut nama produk ("Pasang aplikasi …", "Siap mencoba …?") memakai nama aplikasi dari Pengaturan sistem → Aplikasi; isi yang diatur superadmin di menu Landing page tetap dipakai apa adanya. Toast berhasil kini menyebut apa yang terjadi (mis. "Kantor Cabang A ditambahkan.", "Token Kasir 1 dicabut.", "Landing page disimpan.", "Ikatan kantor Cabang A dilepas.") alih-alih pesan umum "Berhasil disimpan.", "Perubahan tersimpan.", atau "Berhasil dihapus.".
- **Perlu perhatian untuk pemilik (#116):** lonceng berangka di bilah atas panel pemilik/manajer dan menu **Perlu perhatian**: barang menipis per kantor, kantor aktif yang lebih dari 24 jam tidak mengirim data, dan selisih uang laci shift kasir 7 hari terakhir; tiap catatan membuka Stok, Kantor, atau Laporan keuangan → Kasir & shift. Email ringkasan harian pemilik memakai daftar yang sama (kini juga selisih kas, dan kantor nonaktif tidak ikut). Endpoint `GET /laporan/perhatian`.
- **Ekspor dan cadangan (#115):** tombol **Unduh CSV (Excel)** dan **Cetak / simpan PDF** kini juga ada di Semua data (dan halaman Data keuangan, Pembelian, Laundry, Kos, Booking), Perlu perhatian, Riwayat sinkron, dan Audit log. Di Semua data yang diunduh adalah **seluruh tabel** sesuai filter (1.000 baris per permintaan, maks 50.000) beserta kolom kantor, bukan hanya halaman yang tampil; `GET /data/{tabel}` kini menerima `per` sampai 1000. Compose produksi punya layanan **`cadangan`**: `pg_dump` harian otomatis ke folder host (`FOLDER_CADANGAN`, simpan `HARI_SIMPAN` = 14 hari).
- **Verifikasi dua langkah / 2FA (#113):** menu **Keamanan akun** (pengganti "Ganti kata sandi") kini juga menyalakan verifikasi dua langkah dengan aplikasi autentikator (TOTP, kode QR atau kunci teks). Login akun ber-2FA meminta kode 6 digit setelah kata sandi: tantangan 5 menit sekali pakai, batas 5 kode salah, kode tidak bisa dipakai ulang. Rahasia dienkripsi `KUNCI_ENKRIPSI_SINKRON`. Superadmin bisa **Reset 2FA** pemilik/manajer di menu Pengguna; superadmin sendiri direset lewat `usaha-pusat reset-2fa <email>`. Endpoint `POST /auth/login/2fa`, `POST /auth/2fa/mulai|aktifkan|nonaktifkan`, `DELETE /admin/pengguna/{id}/2fa`; migrasi `0018`.
- **Deploy ke Fly.io (#112):** `fly.toml` (app `usaha-tengah`, Singapura, port 3000) dan panduan langkah demi langkah di `docs/deploy.md` bagian 1b (Fly Managed Postgres, rahasia, build lokal karena dependensi privat, superadmin pertama).
- **Identitas aplikasi (#111):** tab baru **Aplikasi** di Pengaturan sistem untuk mengatur nama, deskripsi, dan logo. Dipakai di halaman Masuk, Atur ulang kata sandi, Landing page (header dan footer), sidebar panel, judul tab, deskripsi halaman, dan ikon tab. Logo (PNG/JPEG/WebP/SVG, maks 512 KB) disimpan di database; jenisnya diperiksa dari isi dan disajikan dengan `nosniff` dan CSP ketat. Endpoint `GET /aplikasi`, `GET /aplikasi/logo`, `PUT /admin/aplikasi`, `POST|DELETE /admin/aplikasi/logo`; migrasi `0017`.
- **Aktifkan akun di menu Pengguna (#110):** tiap akun punya tombol **Nonaktifkan** (dengan dialog konfirmasi; sesi diakhiri, akun tidak dihapus) atau **Aktifkan**. Akun tanpa tenant (mis. pemilik yang tenantnya dihapus) kini tampil dengan keterangan "Tanpa tenant" supaya bisa diaktifkan lagi. Endpoint `PUT /admin/pengguna/{id}/aktif`.
- **Perbaikan filter laporan (#109):** tombol **Terapkan** di filter (Penjualan, Kas, Stok, Produk, Pelanggan, Semua data, Laporan keuangan) tidak mengubah apa pun: periode tetap "Bulan ini" dan pilihan usaha/kantor tidak berlaku, karena filter memakai `Object.assign` pada nilai computed (`useFilterUrl`) yang hanya mengubah salinan sementara. Kini hasilnya ditulis kembali ke filter (dan URL). Tes regresi memakai `useFilterUrl` sungguhan.
- **Dialog konfirmasi (#108):** semua aksi yang perlu dikonfirmasi memakai satu dialog Vue (IDDS Modal lewat `useConfirmation`) yang dipanggil dengan `await konfirmasi({ judul, pesan, ok, bahaya })` dari `lib/konfirmasi.ts` (dipasang di `main.ts`), menggantikan konfirmasi di dalam baris dan panel: hapus dan nonaktifkan tenant, cabut serial, cabut token, lepas ikatan (Tenant dan Perangkat sinkron), nonaktifkan kantor, dan buat ulang Secret Key. Aksi merusak memakai tombol merah. Tanpa penyaji dialog, jawabannya `false` sehingga aksi berbahaya tidak jalan diam-diam.
- **Nonaktifkan dan hapus tenant (#107):** di daftar Tenant ada kolom Status dan tombol **Nonaktifkan/Aktifkan** (tenant nonaktif tidak tampil bagi pemilik, tidak menerima sinkron, dan tidak ikut laporan; data tetap tersimpan). Tombol **Hapus** (dengan konfirmasi) hanya untuk tenant yang belum berdata: tanpa data sinkron dan belum punya kantor atau belum punya serial; selain itu hanya bisa dinonaktifkan (`409 TENANT_PUNYA_DATA`). Akun pemilik yang tidak punya tenant lain tidak dihapus, hanya dinonaktifkan. Endpoint `PUT /admin/tenant/{id}/aktif`, `DELETE /admin/tenant/{id}`.
- **Dokumen (#106):** `README.md` dan `docker/README.md` ditulis ulang: mulai cepat `pnpm install && pnpm dev`, tabel perintah, peran dan menu, konsep tenant/kantor/token, konfigurasi, menyambungkan desktop (token, kantor nonaktif), SMTP dan ringkasan harian, tes dan uji browser, serta pemecahan masalah. Docker: pilih skenario, isi folder, build, pengembangan, produksi langkah demi langkah (superadmin pertama, HTTPS, perbarui versi dengan cadangan) dan pemecahan masalah.
- **`pnpm dev` memilih port kosong (#105):** bila port server (3000) atau web (5173) sudah terpakai, skrip otomatis memakai port kosong berikutnya dan mengarahkan proxy web ke port server yang baru (`API_TARGET` di `web/vite.config.ts`), alih-alih server berhenti dengan `Address already in use`.
- **Pengembangan lebih mudah (#104):** dari root repo cukup `pnpm install` lalu `pnpm dev` (seperti UsahaKu). `scripts/dev.mjs` menyiapkan `.env`, menyalakan Postgres lewat Docker (container `usaha-db`, port mengikuti `DATABASE_URL`), mengisi data contoh, lalu menjalankan server Rust dan web Vite bersamaan; Ctrl+C menghentikan semuanya. Skrip tambahan: `dev:server`, `dev:web`, `seed`, `test`, `lint`, `build`, `e2e`.
- **Ping kantor nonaktif (#103):** `POST /api/v2/sinkron/hubungkan` memuat `kantor.aktif`, dan kantor nonaktif tetap bisa memanggil `hubungkan`/`status` (sebelumnya `403`); hanya `push` yang ditolak `403 KANTOR_NONAKTIF`. Dengan begitu aplikasi desktop dapat memeriksa statusnya dan berhenti sinkron tanpa galat.
- **Uji browser (#102):** `web/e2e/uji.mjs` disesuaikan dengan toast (galat login), dropdown pencarian (filter aksi audit), dan pesan Tersimpan; ditambah pemeriksaan Produk, Pelanggan, Semua data, Laundry, Data keuangan, Perlu perhatian, tab SMTP, dan halaman Lupa kata sandi. Hasil: 28 pemeriksaan lulus terhadap image produksi yang dibangun ulang (dengan `lettre` dan migrasi 0014–0016).
- **Menu Perlu perhatian (#101):** menu baru untuk superadmin berisi semua catatan (serial kedaluwarsa/segera berakhir, sinkron terlambat, token segera berakhir) dalam tabel 10 baris per halaman, dengan cari, filter jenis, dan tombol Buka ke tenant dan tab yang bermasalah. Dasbor kini hanya menampilkan 10 catatan teratas dan tautan **Lihat semua** ke menu ini bila lebih.
- **Dasbor: Perlu perhatian (#100):** panel tertutup setiap Dasbor dibuka dan dibuka lewat tombol, dengan hitungan **mendesak** (serial kedaluwarsa, sinkron terlambat) dan **segera** (serial/token segera berakhir). Tiap baris berikon dan bisa diklik: membuka tenant yang bermasalah langsung di tab Serial atau Sinkron (`/panel/tenant?tenant=…&tab=…`). Tanpa masalah tampil "Semua aman". `GET /admin/notifikasi` kini memuat `tenant_id`.
- **Galat hanya sebagai toast (#99):** pesan galat di dalam form dihapus untuk permintaan yang mengubah data (simpan, tambah, ubah, hapus, login, ganti kata sandi, email uji SMTP) dan untuk pemeriksaan di sisi klien (mis. pengulangan kata sandi tidak sama); semuanya hanya tampil sebagai toast. Pesan galat memuat halaman (GET) tetap tampil di dalam halaman. Pada login, 401 kini juga di-toast.
- **Toast seragam (#98):** validasi form, galat server, dan keberhasilan ditampilkan sebagai toast di tengah atas (IDDS Toast). Isian yang salah tetap merah dengan pesan di bawahnya dan fokus pindah ke isian salah pertama; toast menyebut pesan pertama dan jumlah isian lain yang salah. Setiap permintaan yang mengubah data (POST/PUT/PATCH/DELETE) otomatis memunculkan toast berhasil (pesan bawaan menurut metode, bisa diganti atau dimatikan lewat opsi `sukses` pada `api()`) atau toast galat. Pembacaan data (GET) dan pesan galat di dalam halaman tidak berubah.
- **Nama kantor unik dan kantor aktif/nonaktif (#97):** nama kantor tidak boleh sama dalam satu tenant (tanpa membedakan huruf besar/kecil; ganda → `409 NAMA_KANTOR_SUDAH_ADA`; nama ganda lama diberi nomor oleh migrasi `0016`; aktivasi perangkat dengan nama yang sudah ada diberi nomor otomatis). Superadmin bisa **Nonaktifkan/Aktifkan** kantor di Detail Tenant → Sinkron; kantor nonaktif tidak menerima sinkron (`403 KANTOR_NONAKTIF`), data lama tetap tersimpan, dan di menu Kantor tampil sebagai Nonaktif.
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
