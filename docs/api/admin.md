# Admin (P4, P9)

Pasangan di UsahaKu: `M19`, `M22`. Hanya peran `superadmin`. Berkas ini **internal** (web ↔ server); UsahaKu tidak memakainya.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/admin/tenant` | superadmin | Daftar tenant. `P4` |
| GET | `/admin/tenant/{id}` | superadmin | Detail profil, pengguna, kantor, dan serial satu tenant; juga `paket`, `maks_kantor`, `aktif_sampai` (juga di daftar `/admin/tenant`). `P30` |
| PUT | `/admin/tenant/{id}/paket` | superadmin | Body `{paket, maks_kantor?, aktif_sampai?}` (nama 1–60 karakter; `maks_kantor` ≥ 1 atau null = tanpa batas; `aktif_sampai` `YYYY-MM-DD` atau null). Salah → `422 PAKET_TIDAK_VALID`. Kantor baru (`POST /admin/tenant/{id}/sinkron/kantor` dan aktivasi perangkat yang membuat kantor) ditolak `403 BATAS_KANTOR` bila jumlah kantor = batas, `403 PAKET_BERAKHIR` bila `aktif_sampai` lewat. Sinkron kantor yang ada tetap diterima. Notifikasi `paket_segera` (14 hari) / `paket_berakhir`; pemilik mendapat catatan `paket` di `/laporan/perhatian`. Audit `tenant.paket`. |
| POST | `/admin/tenant` | superadmin | Buat tenant dan akun pemilik (email + kata sandi sementara). `P4` |
| GET | `/admin/pengguna` | superadmin | Daftar pemilik dan manajer lintas tenant. `P25` |
| POST | `/admin/pengguna/{id}/reset-kata-sandi` | superadmin | Reset kata sandi satu akun tenant dan akhiri sesinya. `P25` |
| DELETE | `/admin/pengguna/{id}/2fa` | superadmin | Mematikan verifikasi dua langkah pemilik/manajer yang kehilangan aplikasi autentikatornya. |
| GET | `/admin/sistem/status` | superadmin | Status server: versi, mulai, uptime, memori (MB), database (versi, ukuran, koneksi, migrasi, jumlah baris, galat/peringatan 24 jam, `koneksi_maks`, `kueri_lama`, `cache_hit`, `tabel_terbesar[{nama,ukuran,baris}]`). |
| GET | `/admin/sistem/metrik` | superadmin | `?sejak=<RFC3339>` (opsional, hanya sampel sesudahnya) → metrik host dicuplik tiap 5 detik, 1 jam terakhir (≤720) di memori: `{interval_detik, seri:[{kunci,label,satuan,maks,aman,bahaya}], info:{cpu_inti, memori_total_mb, disk_total_gb, disk_terpakai_gb, beban, os, arsitektur, region, mesin}, sampel:[{waktu,cpu,memori,disk,beban,proses_mb,koneksi_db}]}`. Ambang `aman`/`bahaya`: cpu 60/85 %, memori 70/90 %, disk 75/90 %, koneksi_db setengah/90 % batas pool. |
| GET, DELETE | `/admin/sistem/log` | superadmin | `?tingkat=ERROR\|WARN&cari=` → `{ tersimpan: [≤300 WARN/ERROR dari tabel log_sistem, 30 hari], terbaru: [≤500 log INFO+ di memori sejak server menyala] }`. DELETE menghapus log tersimpan (audit `sistem.log_hapus`). Panic ikut tercatat (sumber `panic`). Tiap entri punya `konteks` (field tracing + `lokasi` file:baris); di daftar `jejak` dibuang dan diganti `ada_jejak`. `cari` juga mencocokkan konteks. |
| GET | `/admin/sistem/log/{id}` | superadmin | Satu entri lengkap termasuk `konteks.jejak` (stack trace panic). Tidak ada → `404 TIDAK_DITEMUKAN`. |
| GET | `/admin/sistem/log/berkas` | superadmin | Unduh `usaha-pusat.log` (`text/plain`) format Laravel: `[Y-m-d H:i:s] production.LEVEL: pesan {konteks} {"sumber":...}`, diikuti `[stacktrace]` + jejak bila ada. |
| GET | `/admin/sistem/cadangan` | superadmin | Unduh cadangan penuh (`pg_dump --format=custom`, nama `usaha-YYYYMMDDHHMMSS.dump`, `no-store`). Gagal → `503 CADANGAN_GAGAL` (rincian di log). Audit `sistem.cadangan`. |
| GET | `/admin/sistem/cadangan/otomatis` | superadmin | Daftar cadangan harian otomatis: `{ cadangan: [{id, dibuat, ukuran}], simpan: 7 }`. Server membuat satu cadangan bila yang terakhir > 23 jam (diperiksa tiap jam dan 2 menit setelah menyala), menyimpan 7 terbaru di tabel `cadangan_otomatis`; dump > 100 MB dilewati (WARN). |
| GET | `/admin/sistem/cadangan/otomatis/{id}` | superadmin | Unduh satu cadangan otomatis (`usaha-otomatis-YYYYMMDDHHMMSS.dump`). Tidak ada → `404 TIDAK_DITEMUKAN`. Audit `sistem.cadangan` (`{otomatis: id}`). |
| POST | `/admin/sistem/pulihkan` | superadmin | Badan = isi file `.dump` (`application/octet-stream`, maks 1 GB, dialirkan), header `X-Konfirmasi: PULIHKAN` (tanpa → `400 KONFIRMASI_DIPERLUKAN`). Bukan dump `PGDMP` → `422 BUKAN_CADANGAN`. Satu transaksi: skema dikosongkan lalu dump diputar ulang; COMMIT hanya bila dump terbaca utuh, rusak/terpotong → `422 PEMULIHAN_GAGAL`, database tidak berubah. Lalu migrasi dijalankan (cadangan versi lama ikut skema terbaru). Sukses → `200 {"pulih":true,"byte":n}`; sesi dan audit ikut isi cadangan, lalu audit `sistem.pulihkan`. |
| GET | `/admin/monitor-sinkron` | superadmin | Status sinkron kantor pada semua tenant aktif. `P29` |
| GET | `/admin/serial` | superadmin | Daftar serial terdaftar (filter tenant/status). `P4` |
| POST | `/admin/serial` | superadmin | Daftarkan serial ke tenant: `tenant_id`, `serial`, `maks_perangkat` (bawaan 1), `catatan`. Bila penerbitan di web diputuskan (planning bagian 8, nomor 1), body boleh berisi `nama` + `berakhir` sebagai ganti `serial`. `P4` |
| POST | `/admin/serial/:id/cabut` | superadmin | Cabut serial (perangkat terikat tidak bisa aktivasi ulang). `P4` |
| GET | `/admin/audit-log` | superadmin | Catatan aksi penting; filter `aksi`. `P11` |
| POST | `/admin/impersonate` | superadmin | Body `user_id` (pemilik tenant) → sesi baru sebagai pemilik itu, bertanda `impersonated_by`, berlaku 1 jam. Dicatat. `P9` |
| POST | `/admin/impersonate/berhenti` | sesi impersonate | Kembali ke sesi superadmin. `P9` |
| GET | `/admin/impersonate-log` | superadmin | Riwayat impersonate: siapa, tenant, kapan. `P9` |

## Rincian P4

Semua respons memakai amplop `{"data": …}` / `{"error": …}`. Bukan superadmin → `403` `DILARANG`; tanpa sesi → `401` `SESI_TIDAK_VALID`. Sesi impersonate tidak boleh memakai endpoint ini.

- `POST /admin/tenant` — body `{ "nama", "email", "kata_sandi" }` (kata sandi sementara, 8–1024 karakter) → `201 { "tenant": {id, nama}, "pemilik": {id, email} }`. Email sudah ada → `409` `EMAIL_SUDAH_ADA`; isian tidak valid → `422` `DATA_TIDAK_VALID`. Tenant dan akun dibuat dalam satu transaksi.
- `GET /admin/tenant` → daftar `{ id, nama, aktif, dibuat_pada, pemilik: [{ id, email }] }`, terbaru dulu. Daftar `pemilik` memuat akun berperan `owner` (`id` pemilik dipakai untuk `POST /admin/impersonate`).
- `GET /admin/tenant/{id}` → `200` berisi `{ id, nama, aktif, email_kontak, telepon, pengguna, kantor, serial }`. Kontak opsional bernilai `null` bila belum diisi. Daftar kosong dikembalikan sebagai `[]`.
  - `pengguna`: `[{ id, email, role, aktif }]` untuk pemilik dan manajer.
  - `kantor`: `[{ id, nama, terakhir_sinkron }]` dengan waktu UTC atau `null`.
  - `serial`: `[{ id, nama, berakhir, status, maks_perangkat, perangkat_terpakai }]`. Nilai serial, hash, dan kredensial tidak disertakan.
  - Tenant yang tidak ditemukan atau ID tidak sah → `404` `TENANT_TIDAK_DITEMUKAN`. Sesi yang tidak sah → `401`. Hanya superadmin yang masuk langsung dapat mengaksesnya.
- `GET /admin/pengguna` → daftar `{ id, email, role, aktif, dua_langkah, tenants: [{ id, nama }] }` untuk akun `owner` dan `manajer` yang memiliki tenant. Urut menurut email. Akun nonaktif disertakan.
- `POST /admin/pengguna/{id}/reset-kata-sandi` — body `{ "kata_sandi": "..." }` (8–1024 byte) → `200 {"data":{"id":"..."}}`. ID akun superadmin, akun tanpa tenant, atau akun yang tidak ditemukan mendapat `404`. JSON salah bentuk mendapat `400` dan panjang kata sandi yang tidak sah mendapat `422`. Status akun tetap sama. Semua sesi akun, termasuk sesi **Lihat sebagai** untuk akun tersebut, dicabut bersama perubahan kata sandi dan audit. Sesi pemilik, manajer, dan **Lihat sebagai** tidak dapat memanggil endpoint ini.
- `GET /admin/monitor-sinkron` → `200` dengan `data` berupa daftar `{ tenant_id, tenant, kantor_id, kantor, terakhir_sinkron, skema_versi, status }`, urut nama tenant dan kantor. Nama tenant dan kantor ada pada `tenant` dan `kantor`. Tenant aktif tanpa kantor punya satu baris dengan `kantor_id` dan `kantor` bernilai `null`. `terakhir_sinkron` berupa waktu UTC, dan nilainya `null` bila belum ada. `skema_versi` berupa angka atau `null`. Status dihitung saat permintaan diterima:

  | Status | Kondisi |
  | --- | --- |
  | `terbaru` | Sinkron terakhir dalam 24 jam terakhir |
  | `terlambat` | Sinkron terakhir lebih dari 24 jam yang lalu |
  | `belum_sinkron` | Kantor terdaftar dan belum pernah sinkron |
  | `tanpa_kantor` | Tenant aktif belum memiliki kantor |
  | `nonaktif` | Kantor dinonaktifkan (sengaja tidak menerima sinkron); didahulukan dari status lain |

  Filter tenant, pencarian, dan status diterapkan di web. Endpoint menampilkan hasil sinkron terakhir yang tercatat. Riwayat kegagalan sinkron tidak tersedia. Sesi pemilik, manajer, atau **Lihat sebagai** mendapat `403`. Tanpa sesi yang sah mendapat `401`.

- `POST /admin/tenant/{id}/pemilik` — body `{ email }`: jadikan akun **pemilik** aktif yang sudah ada sebagai pemilik tenant ini juga (idempotent) → `200 { id, email }`. Superadmin, manajer, atau email tak dikenal → `404`. Audit `tenant.pemilik_tambah`.
- `POST /admin/tenant` menerima `akun_ada: true`: `kata_sandi` tidak diperlukan dan akun pemilik yang sudah ada dihubungkan ke tenant baru.
- `GET /admin/ringkasan` — `200 { tenant_aktif, tenant_nonaktif, serial_aktif, serial_hampir_habis (≤30 hari), serial_kedaluwarsa, serial_dicabut, kantor, kantor_terikat, sinkron_terlambat (>24 jam, kantor aktif), belum_sinkron (kantor aktif), serial_segera[{id,tenant,nama,berakhir}] (maks. 10) }`.
- `GET /admin/tenant/{id}/ekspor` — superadmin mengunduh seluruh data satu tenant, format sama dengan `GET /usaha/ekspor` ([pengaturan.md](pengaturan.md)). Tenant tak ada → `404`. Audit `usaha.ekspor`.
- `GET /admin/tenant/{id}/pratinjau` — ringkasan bulan berjalan (Asia/Jakarta) satu tenant, semua kantor: `{ dari, sampai, total{omzet,jumlah_transaksi,kas_masuk,kas_keluar}, data_per }`. Definisi angka sama dengan `/laporan/ringkasan`. Tenant tak ada → `404`.
- `GET /admin/notifikasi` — hal yang perlu ditindak, dihitung saat diminta (tanpa tabel): `[{ jenis, tenant, pesan }]`, jenis `serial_kedaluwarsa` | `serial_segera` (≤30 hari) | `sinkron_terlambat` (>24 jam) | `token_segera` (≤14 hari). Hanya tenant aktif; `sinkron_terlambat` dan `token_segera` hanya untuk kantor aktif (kantor nonaktif memang tidak mengirim data).
- `GET /admin/perangkat` — daftar ikatan database desktop: `[{ tenant_id, tenant, kantor_id, kantor, mesin, terhubung_pada, terakhir_pada }]`. Melepas ikatan memakai `DELETE /admin/tenant/{tenant}/sinkron/kantor/{kantor}/ikatan` ([kredensial sinkron](kredensial-sinkron.md)).
- `GET /admin/riwayat-sinkron?kantor_id=` — 200 batch terakhir (terbaru dulu): `[{ id, waktu, tenant, kantor, tabel, diterima, dilewati, ditolak, skema_versi }]`. Hanya jumlah, tanpa isi data. Dicatat tiap `push` (v1 dan v2) yang lolos validasi.
- `POST /admin/serial/buat` — body `{ tenant_id, nama_di_serial (1–80 karakter), berakhir (YYYY-MM-DD), maks_perangkat?, catatan? }` → `201` seperti pendaftaran ditambah `serial` (teks UK1, hanya tampil sekali; `Cache-Control: no-store`). Server menerbitkan dengan kunci database atau bawaan `KUNCI_PENERBIT_SERIAL` lalu mendaftarkannya (audit `serial.daftar`, tanpa teks serial). Kunci kosong → `503 PENERBIT_SERIAL_BELUM_DIAKTIFKAN`; tanggal salah → `422`/`400`.
- `POST /admin/serial` — body `{ "tenant_id", "serial", "maks_perangkat"?, "catatan"? }` → `201 { id, tenant_id, nama_di_serial, berakhir, maks_perangkat, status }`. Serial diperiksa dengan kode yang sama dengan aplikasi (spasi/baris baru dibuang). Tidak sah → `400` `SERIAL_TIDAK_VALID`; tenant tak ada → `404` `TENANT_TIDAK_DITEMUKAN`; sudah terdaftar → `409` `SERIAL_SUDAH_TERDAFTAR`; `maks_perangkat` di luar 1–1000 → `422`. Hanya serial **UK1** yang dibuat dengan `buat-serial` (kunci penerbit tetap offline; planning bagian 8, nomor 1 opsi A).
- `GET /admin/serial?tenant_id=&status=` → daftar `{ id, tenant_id, nama_di_serial, berakhir ("YYYY-MM-DD"), maks_perangkat, status, catatan, perangkat_terpakai }`. Hash dan teks serial tidak pernah dikembalikan.
- `POST /admin/serial/{id}/cabut` → `200 { id, status: "dicabut" }`; id tak ada → `404`. Mencabut berulang aman.

## Rincian P9 (impersonate)

- `POST /admin/impersonate` — body `{ "user_id" }` (akun `owner` aktif yang punya tenant aktif). Hanya sesi superadmin **asli**. Sukses → `200` berisi isi seperti `GET /auth/saya` (`role: owner`, `tenant`, `impersonated_by: <id superadmin>`) dan cookie sesi baru berumur **1 jam**. Sesi superadmin yang dipakai dicabut; kembalikan lewat `berhenti`. Catatan di `impersonate_log` dibuat dalam transaksi yang sama dengan sesinya.
  - Target superadmin → `403` `DILARANG`; tidak ada, nonaktif, bukan pemilik tenant, atau tenant nonaktif → `404` `PEMILIK_TIDAK_DITEMUKAN`; `user_id` bukan uuid → `400`. Gagal tidak meninggalkan catatan dan tidak mencabut sesi.
  - Sesi impersonate berperan `owner`: tidak bisa impersonate lagi, tidak bisa memakai `/admin/*`, dan hanya melihat data tenant targetnya (laporan, `/kantor`).
- `POST /admin/impersonate/berhenti` — hanya sesi impersonate (lainnya `403`). Sesi impersonate dicabut dan superadmin mendapat sesi biasa baru (7 hari); respons seperti `/auth/saya`. Bila superadmin sudah dinonaktifkan → `401` `SESI_TIDAK_VALID` dan tidak ada sesi baru. `POST /auth/logout` saat impersonate juga mengakhirinya.
- `GET /admin/impersonate-log` → `[{ "id", "aktor": {id, email}, "tenant": {id, nama}, "waktu": "…Z" }]`, terbaru dulu, maks 500 catatan.

## Audit log (P11)

`GET /admin/audit-log?aksi=` → `[{ "id", "waktu": "…Z", "aktor": {id, email} | null, "aksi", "target", "detail": {…}, "ip" }]`, terbaru dulu, maks 500.

Aksi yang dicatat (aksi dan catatannya satu transaksi, kecuali login/logout yang berurutan): `login.berhasil`, `login.gagal` (detail: email yang diketik; aktor kosong), `logout`, `tenant.buat`, `pengguna.reset_admin` (target: ID akun, detail: jumlah sesi dicabut), `tenant.profil_ubah` (target: ID tenant, tanpa data kontak), `aplikasi.ubah` / `aplikasi.logo_ubah` / `aplikasi.logo_hapus` (lihat [aplikasi.md](aplikasi.md)), `pengguna.aktif` / `pengguna.nonaktif` (target: ID akun; detail: sesi dicabut), `pengguna.2fa_reset` (target: ID akun; dari web atau CLI `reset-2fa`), `dua_langkah.aktif` (detail: sesi dicabut) / `dua_langkah.nonaktif` / `login.2fa_gagal`, `tenant.aktif` / `tenant.nonaktif` / `tenant.hapus` (target: ID tenant; mencatat nama dan jumlah akun yang dinonaktifkan), `serial.daftar`, `serial.cabut`, `impersonate.mulai`, `impersonate.berhenti`, `perangkat.aktivasi` (aktor kosong, target = `device_id`), `perangkat.lepas`, `login.dev` (login tanpa kata sandi, hanya dev), `landing.ubah` (detail: jumlah paket/faq, bukan isinya). Kata sandi, token, cookie, dan teks serial **tidak pernah** dicatat. Permintaan yang ditolak batas laju (429) tidak dicatat agar tabel tidak dibanjiri. Tabel tidak punya masa simpan otomatis; hapus yang lama bila membesar: `DELETE FROM audit_log WHERE waktu < now() - interval '1 year'`.

## Aturan

- Server hanya menyimpan **hash** serial dan metadatanya (nama di serial, tanggal berakhir); teks serial tidak disimpan setelah didaftarkan.
- Mencabut serial tidak menghapus data yang sudah tersinkron.
- Target impersonate hanya akun `owner`; superadmin tidak bisa meng-impersonate superadmin lain.
- Setiap awal impersonate dicatat otomatis (aktor, tenant, waktu).

## Pengaturan sistem (P38)

Hanya sesi superadmin asli. Tanpa sesi mendapat 401 dan pengguna tenant mendapat 403.

- `GET /admin/pengaturan` mengembalikan `data.skema` berisi `min`, `maks`, `database` (boolean), `bawaan` (pasangan angka) dan `data.penerbit` dengan boolean `database`, `aktif`, `bawaan` (kunci server tersedia), `enkripsi` (penyimpanan terenkripsi tersedia). Kunci tidak dikirim kembali.
- `PUT /admin/pengaturan` menerima satu aksi per permintaan. Contoh `{"aksi":"skema","min":1,"maks":1000}` dengan 1 ≤ min ≤ maks ≤ 9007199254740991 atau `{"aksi":"penerbit","kunci":"<64 karakter heksadesimal>"}` dengan pasangan kunci publik UsahaKu. Gunakan HTTPS di produksi.
- `{"aksi":"reset_skema"}` atau `{"aksi":"reset_penerbit"}` menghapus penggantian terkait. Hasil sukses `200 {"data":{"tersimpan":true}}`. Kesalahan format permintaan mendapat 400, rentang atau pasangan kunci salah 422, enkripsi belum aktif 503. Audit `sistem.ubah` hanya mencatat nama aksi sebagai target.
- Nilai database berlaku pada permintaan berikutnya di semua instans. Tanpa penggantian, gunakan `SKEMA_VERSI_MIN`, `SKEMA_VERSI_MAKS` dan `KUNCI_PENERBIT_SERIAL` saat proses dimulai. Kunci database yang gagal dibuka memblokir penerbitan sampai diperbaiki atau direset.

## Pengaturan SMTP
Hanya superadmin. SMTP global untuk email atur ulang kata sandi (`POST /auth/lupa-sandi`).
- `GET /admin/smtp` → `{ aktif, notifikasi, host, port, mode, username, ada_kata_sandi, dari_email, dari_nama, url_publik, enkripsi }`. Kata sandi tidak pernah dikembalikan.
- `PUT /admin/smtp` → body `{ aktif, notifikasi?, host, port, mode (starttls|ssl|none), username, kata_sandi?, dari_email, dari_nama, url_publik }`. `kata_sandi` tidak dikirim = tetap, `""` = hapus, selain itu diganti (disimpan terenkripsi dengan `KUNCI_ENKRIPSI_SINKRON`; tanpa kunci → `503 ENKRIPSI_BELUM_AKTIF`). `aktif: true` mensyaratkan host, email pengirim, dan `url_publik` (dipakai pada tautan email; sengaja tidak diambil dari header permintaan). Tercatat di audit log `smtp.ubah` tanpa kata sandi.
- `POST /admin/smtp/uji` body `{ ke }` → `{ terkirim, pesan }`: mengirim email uji dengan pengaturan tersimpan; galat SMTP dikembalikan sebagai `pesan` (status tetap 200).

### Ringkasan harian lewat email
Bila `aktif` dan `notifikasi` menyala, server memeriksa tiap 30 menit dan, mulai pukul 07.00 WIB, mengirim **satu email per akun per hari** (tabel `notifikasi_terkirim`): pemilik menerima barang yang menipis dan kantor yang belum mengirim data lebih dari 24 jam; superadmin menerima daftar Perlu perhatian (`/admin/notifikasi`). Tanpa isi tidak ada email; email yang gagal dicoba lagi pada pemeriksaan berikutnya.

### GET /admin/notifikasi
`[{ jenis, tenant, tenant_id, pesan }]` dengan `jenis` ∈ `serial_kedaluwarsa`, `serial_segera`, `sinkron_terlambat`, `token_segera`. `tenant_id` dipakai Dasbor untuk membuka tenant yang bermasalah.

## Nonaktifkan dan hapus tenant
- `PUT /admin/tenant/{id}/aktif` body `{ aktif }` → `200 { aktif }`. Tenant nonaktif tidak tampil bagi pemilik, tidak menerima sinkron, dan tidak ikut laporan; datanya tetap tersimpan dan bisa diaktifkan kembali. `404` bila tenant tidak ada.
- `DELETE /admin/tenant/{id}` → `200 { dihapus, akun_dinonaktifkan }`. **Hanya tenant yang belum berdata**: tidak punya baris sinkron **dan** (belum punya kantor **atau** belum punya serial). Selain itu `409 TENANT_PUNYA_DATA`: nonaktifkan saja. Akun pemilik/manajer yang tidak punya tenant lain **tidak dihapus**, hanya dinonaktifkan (`aktif = false`, sesi dicabut); superadmin tidak disentuh. Pemeriksaan dan penghapusan satu transaksi dengan kunci baris tenant.
- `GET /admin/tenant` kini memuat `aktif`, `kantor` (jumlah), `serial` (jumlah), dan `bisa_dihapus`.

## Aktifkan dan nonaktifkan akun
`PUT /admin/pengguna/{id}/aktif` body `{ aktif }` → `200 { aktif }`. Hanya akun pemilik dan manajer (superadmin tidak bisa diubah dari sini: `404`). Menonaktifkan mencabut semua sesi akun dan memblokir login; akun tidak dihapus. `GET /admin/pengguna` kini juga memuat akun **tanpa tenant** (mis. pemilik yang tenantnya sudah dihapus) dengan `tenants: []`, supaya bisa diaktifkan kembali.

## Reset verifikasi dua langkah

`DELETE /admin/pengguna/{id}/2fa` → `200 {"data":{"dua_langkah":false}}`. Hanya akun pemilik dan manajer (superadmin dan ID tak dikenal: `404`; superadmin memakai CLI `usaha-pusat reset-2fa <email>`). Rahasia dihapus sehingga akun masuk hanya dengan kata sandi sampai menyalakan 2FA lagi; sesi tidak dicabut. Dicatat `pengguna.2fa_reset`. Pastikan identitas pemilik akun sebelum mereset.

## Email peringatan (#144)

Tanpa endpoint. Bila SMTP aktif, server memeriksa tiap menit dan mengirim email ke semua superadmin aktif: (1) entri `ERROR` baru di `log_sistem` (termasuk panic), maks. 10 per email; (2) CPU, memori, atau disk di atas garis bahaya (85/90/90 %) selama 3 menit berturut-turut. Jeda 60 menit per jenis (`peringatan_terkirim`). Galat pengiriman dicatat sebagai WARN agar tidak memicu peringatan baru.
