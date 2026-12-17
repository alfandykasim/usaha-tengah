# ADR 0001 — Tenant, kantor, dan cara server mengenali asal data sinkron

Status: diterima · Berlaku sejak P27/P35 (sinkron desktop API v2)

## Ringkas
- **Tenant** = satu pelanggan (pemilik usaha). **Kantor** = satu database UsahaKu desktop di bawah tenant itu.
- Satu tenant boleh punya **banyak kantor**. Satu akun pemilik boleh memegang **banyak tenant**.
- Asal data ditentukan oleh **Personal Token** (satu per kantor), bukan oleh Secret Key (satu per tenant).
- **Sumber** (`X-Sumber-Id`) hanya penjaga: satu kantor hanya boleh diisi satu database.

## Istilah
| Istilah | Artinya | Dibuat oleh |
| :--- | :--- | :--- |
| Tenant | Pelanggan/pemilik usaha | Superadmin |
| Kantor | Satu database sumber (satu toko/cabang) | Superadmin, di Detail Tenant → Sinkron |
| Secret Key | Bukti bahwa perangkat milik tenant ini. **Satu per tenant**, sama untuk semua kantornya | Server, otomatis |
| Personal Token | Menentukan **kantor mana** yang menerima data. **Satu per kantor**, punya masa berlaku (bawaan 365 hari) | Superadmin |
| X-Sumber-Id | Sidik jari database di komputer kantor | Aplikasi desktop, otomatis |

## Konteks
Satu pelanggan bisa punya beberapa cabang, dan tiap cabang punya database sendiri di komputernya. Pemilik ingin laporan **gabungan semua cabang** dan **per cabang**. Server harus tahu data yang masuk berasal dari cabang mana, tanpa mempercayai isi kiriman perangkat.

## Keputusan
1. **Tenant → banyak kantor.** Laporan gabungan = jumlah semua kantor tenant; laporan per kantor memfilter satu kantor. Satu kuota serial dan satu pemilik per tenant.
2. **Kantor ditentukan dari token.** Server mencari kantor dari Personal Token, bukan dari isi permintaan, sehingga perangkat tidak bisa mengaku sebagai kantor lain. Token hanya sah untuk satu tenant dan satu kantor; pasangan Secret Key dan token dari tenant berbeda ditolak `401`.
3. **Secret Key per tenant, token per kantor.** Tenant dengan 3 kantor punya 1 Secret Key dan 3 token. Tiap komputer kantor diisi Secret Key yang sama dan tokennya sendiri.
4. **Data disimpan per kantor.** Kunci baris `(kantor_id, tabel, id)`: baris ber-ID sama di dua kantor tidak saling menimpa.
5. **Sumber mengunci satu kantor ke satu database.** Desktop membuat `X-Sumber-Id` = HMAC-SHA256(ID database lokal, kunci instalasi di keyring OS). Sambungan pertama yang berhasil mengikat kantor; sumber lain untuk kantor itu ditolak `409 KANTOR_SUDAH_TERIKAT`. Salinan database di komputer lain menghasilkan sumber berbeda, jadi ditolak. Hanya superadmin yang bisa melepas ikatan (komputer rusak, diganti, atau aplikasi dipasang ulang).
6. **Token boleh diganti kapan saja tanpa memutus data.** Beberapa token aktif per kantor diperbolehkan. Ikatan ada pada sumber, bukan token. Token kedaluwarsa atau dicabut → `401`; data tetap aman di desktop dan terkirim setelah token baru dipasang.
7. **Nama kantor unik per tenant.** Tanpa membedakan huruf besar/kecil dan spasi pinggir (indeks unik di database). Superadmin yang membuat nama ganda mendapat `409`; perangkat yang diaktifkan dengan nama yang sudah ada otomatis diberi nomor ("Pusat (2)") supaya aktivasi tidak gagal. Tenant berbeda boleh memakai nama yang sama.
8. **Kantor bisa dinonaktifkan.** Kantor nonaktif tidak menerima sinkron (`push` → `403 KANTOR_NONAKTIF`, v1 dan v2). `hubungkan` tetap `200` dengan `kantor.aktif: false` sehingga desktop bisa "ping" statusnya dan berhenti mengirim tanpa mengganggu kasir (kerja lokal tidak terpengaruh); datanya tetap tersimpan dan tampil di laporan. Dinyalakan atau dimatikan superadmin di Detail Tenant → Sinkron.

## Cara mengganti token kantor
1. Superadmin membuat token baru untuk kantor itu.
2. Tempel token baru di desktop kantor itu. Secret Key tidak berubah.
3. Setelah sinkron berjalan, cabut token lama.
Token yang tinggal < 14 hari muncul di **Perlu perhatian** dan di email ringkasan harian.

## Satu database dikirim ke dua tenant
Server **mengizinkannya**: ikatan dicatat per kantor (`ikatan_sinkron.kantor_id` kunci utama), jadi satu sumber boleh terikat ke kantor di tenant 1 dan kantor di tenant 2. Konsekuensinya:
- Data tersimpan **dua salinan terpisah**, satu per kantor.
- Laporan gabungan akun yang memegang kedua tenant itu menghitung **dua kali** (data memang ada dua).
- Desktop menyimpan **satu set kredensial sinkron per database** (diperiksa di UsahaKu 0.7.16, `crates/core/src/central.rs`): menghubungkan ke tenant/kantor lain **menggantikan** sambungan lama dan mengosongkan kursor kirim, sehingga seluruh data dikirim ulang ke kantor baru. Jadi satu database tidak pernah mengirim ke dua tenant bersamaan; "dua salinan" hanya terjadi bila database itu dulu pernah terhubung ke tenant pertama. Belum diuji end-to-end.

Gunakan satu database per kantor fisik. Duplikat hanya bila disengaja.

## Alternatif yang ditolak
- **Satu tenant = satu kantor.** Memaksa pelanggan multi-cabang membuat banyak tenant dan akun, serta kehilangan kuota dan laporan gabungan tunggal. Model satu-kantor-per-tenant tetap bisa dicapai dengan membuat satu kantor per tenant dan akun yang sama menjadi anggota beberapa tenant (filter **Usaha** menjadi pemilih gabungan).
- **Asal data dari isi permintaan** (`kantor_id` di body): bisa dipalsukan, jadi ditolak.
- **Satu token untuk seluruh tenant:** tidak bisa membedakan kantor dan sulit dicabut per komputer.

## Perilaku desktop saat token ditolak
Diperiksa dari kode UsahaKu 0.7.16 (commit `c4fdaca`, `crates/core/src/central_push.rs`, `src-tauri/src/central.rs`, `ui/app.js`):
- Server menjawab `401` (token kedaluwarsa/dicabut, Secret Key salah, atau tenant nonaktif) → pengiriman berhenti **tanpa memajukan kursor**: tidak ada data yang hilang, semuanya terkirim setelah token diganti.
- Desktop mencoba lagi **tiap 30 detik** dengan token yang sama sampai diganti (server menerima satu `401` per putaran).
- Pesannya ("Token kantor ditolak server pusat… Minta Personal Token baru…") hanya tampil di kartu **Pengaturan → Server pusat** dengan label *Perlu diperiksa*. Kasir tidak mendapat pemberitahuan di layar kerja.
- Desktop **tidak tahu tanggal berakhir Personal Token** (yang disimpan `central_expires` adalah masa lisensi), jadi tidak ada peringatan sebelum token habis di sisi desktop. Peringatan dini hanya ada di server: **Perlu perhatian** dan email ringkasan harian (< 14 hari).
- `403 KANTOR_NONAKTIF` bukan galat di desktop: hanya ping `hubungkan` yang dikirim sampai kantor aktif lagi.

## Celah yang diketahui (belum dikerjakan)
- Tidak ada pengaman yang menolak **satu sumber di dua kantor dalam satu akun** (mencegah laporan ganda tanpa sengaja).
- Token habis tidak terlihat oleh kasir dan tidak diperingatkan sebelumnya di desktop (lihat bagian di atas). Server sudah mengirim `token_berakhir` di respons `GET /api/v2/sinkron/status` (aditif, sejak 0.0.11); tersisa di desktop: menampilkan spanduk di layar kerja saat < 14 hari atau saat `401` — Issue pasangan alfandy/usahaku#137.
- Pengiriman satu database ke dua tenant belum pernah diuji end-to-end.

## Rujukan
`docs/api/kredensial-sinkron.md` · `dokumen/planning.md` §2 (istilah) dan baris API v2 · `migrations/0008_kredensial_sinkron.sql`, `0009_ikatan_sinkron.sql` · `server/src/kredensial.rs` · UsahaKu `crates/core/src/central.rs`.
