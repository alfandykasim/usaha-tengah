# Login web (P3)

Internal (web ↔ server); UsahaKu tidak memakainya. Login dibuat sendiri: hash argon2, sesi di tabel Postgres, cookie HttpOnly.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| POST | `/auth/login` | Publik (rate limit ketat) | Body `email` + `kata_sandi`; sukses → cookie sesi + isi seperti `/auth/saya`. Akun dengan verifikasi dua langkah → `200 {"perlu_2fa":true,"tantangan":"…"}` **tanpa** cookie. `P3` |
| POST | `/auth/login/2fa` | Publik (rate limit ketat) | Body `tantangan` + `kode` (6 digit, atau kode cadangan `ABCD-EFGH`). Sukses → cookie sesi + isi seperti `/auth/saya`. Lihat [Verifikasi dua langkah](#verifikasi-dua-langkah-2fa). |
| POST | `/auth/2fa/mulai` | Sesi (bukan impersonate) | Membuat rahasia baru (belum aktif) → `rahasia` (base32), `uri` (`otpauth://`), `qr_svg`. |
| POST | `/auth/2fa/aktifkan` | Sesi (bukan impersonate) | Body `kode`. Menyalakan 2FA dan mengakhiri sesi lain. |
| POST | `/auth/2fa/nonaktifkan` | Sesi (bukan impersonate) | Body `kode`. Mematikan 2FA dan menghapus rahasianya. |
| POST | `/auth/2fa/kode-cadangan` | Sesi (bukan impersonate) | Body `kode` (6 digit). Mengganti semua kode cadangan → `kode_cadangan` (10 kode). |
| GET | `/auth/awal` | Publik | `{ perlu }`: `true` bila server belum punya superadmin (web menampilkan form **Pengaturan awal**). |
| POST | `/auth/awal` | Publik (rate limit login) | Body `email` + `kata_sandi` (8–1024). Membuat superadmin pertama lalu langsung masuk (cookie + profil). Hanya selama belum ada superadmin: sesudahnya `409 SUDAH_DIATUR`; email yang sudah dipakai akun lain → `409 EMAIL_DIPAKAI` (tidak diambil alih). Audit `superadmin.awal`. |
| POST | `/auth/logout` | Sesi | Menghapus sesi. `P3` |
| POST | `/auth/lupa-sandi` | Publik | Body `email`. Mengirim tautan atur ulang lewat SMTP. Jawaban selalu `200 {"diproses":true}` (akun ada atau tidak, SMTP aktif atau tidak). Dibatasi 3 permintaan/jam per email dan 10/jam per IP (`429 TERLALU_SERING`). |
| POST | `/auth/atur-ulang` | Publik | Body `token` + `kata_sandi_baru` (8–1024). Token sekali pakai, berlaku 60 menit; berhasil → semua sesi akun dicabut. Token salah/kedaluwarsa/terpakai → `422 TOKEN_TIDAK_VALID`. |
| POST | `/auth/ganti-kata-sandi` | Sesi (bukan impersonate) | Body `kata_sandi_lama` + `kata_sandi_baru`. `P15` |
| GET | `/auth/dev/akun` | **Hanya dev** (`DEV_LOGIN=1`) | Daftar akun seed (`*@contoh.id`): `email`, `role`. `P20` |
| POST | `/auth/dev/masuk` | **Hanya dev** (`DEV_LOGIN=1`) | Body `email` akun seed → cookie sesi + isi seperti `/auth/saya`, tanpa kata sandi. `P20` |
| GET | `/auth/saya` | Sesi | Pengguna aktif: `id`, `email`, `role`, `tenant` (usaha pertama), `usaha` (daftar `{id,nama}` semua usaha aktif akun, `P47`), `impersonated_by`, `dua_langkah` (2FA aktif), `kode_cadangan_sisa`. `P3` |

## Aturan

- Kata sandi disimpan sebagai hash **argon2**; teks aslinya tidak pernah disimpan atau dicatat di log.
- Email tidak ada atau kata sandi salah → galat yang sama, `KREDENSIAL_SALAH` (`401`), agar tidak membocorkan akun mana yang ada.
- Percobaan login dibatasi per email: **5 kali gagal dalam 15 menit** → `429` `TERLALU_SERING`; selama terkunci, kata sandi yang benar pun ditolak. Penghitung ada di memori server (hilang saat restart). Selain itu **per alamat IP: 20 permintaan login per menit** (semua percobaan, berhasil atau tidak) → `429` `TERLALU_SERING`, supaya satu alamat tidak bisa menebak banyak akun.
- Cookie: `HttpOnly`, `Secure` di produksi, `SameSite` ketat; sesi berlaku **7 hari**, cookie bernama `sesi`. Sesi disimpan sebagai hash di server sehingga bisa dicabut.
- `/auth/saya` memuat `impersonated_by` bila sesi adalah sesi impersonate, supaya web menampilkan spanduk "Anda melihat sebagai …".
- Tahap awal tanpa email (undangan, lupa kata sandi): akun pemilik dibuat superadmin. Bila pengguna tenant lupa kata sandi, superadmin dapat meresetnya dan mengakhiri sesi aktif (lihat [admin.md](admin.md)).
- Body login tidak terbaca → `400` `PERMINTAAN_SALAH`; email/kata sandi kosong atau kata sandi lebih dari 1024 karakter → `422` `DATA_TIDAK_VALID`. Tanpa sesi atau sesi kedaluwarsa/dicabut/akun nonaktif → `401` `SESI_TIDAK_VALID`.
- Akun nonaktif dan email tak dikenal mendapat `KREDENSIAL_SALAH` yang sama dengan kata sandi salah.
- **Akun superadmin pertama** dibuat dari server: `printf '%s\n' "$KATA_SANDI" | usaha-pusat buat-superadmin email@contoh.id` (kata sandi minimal 8 karakter, dibaca dari stdin).

## Verifikasi dua langkah (2FA)

Opsional per akun (semua peran). Kode TOTP RFC 6238: 6 digit, langkah 30 detik, HMAC-SHA1, cocok dengan Google Authenticator, Microsoft Authenticator, Aegis, dan sejenisnya.

- **Menyalakan:** `POST /auth/2fa/mulai` → `200 {"data":{"rahasia","uri","qr_svg"}}`. Rahasia 160 bit disimpan **terenkripsi** dengan `KUNCI_ENKRIPSI_SINKRON` (terikat ke akun); tanpa kunci → `503 ENKRIPSI_BELUM_AKTIF`. Memanggil `mulai` lagi sebelum aktif mengganti rahasia. Lalu `POST /auth/2fa/aktifkan` body `{"kode":"123456"}` → `200 {"data":{"dua_langkah":true}}`; semua sesi lain akun itu dicabut (sesi ini tetap). Audit `dua_langkah.aktif`.
- **Login:** kata sandi benar pada akun ber-2FA → `200 {"data":{"perlu_2fa":true,"tantangan":"…"}}` tanpa cookie. Tantangan berlaku **5 menit**, sekali pakai, disimpan sebagai hash, dan batal bila kata sandi diganti, akun dinonaktifkan, 2FA dimatikan, atau **5 kode salah**. `POST /auth/login/2fa` body `{"tantangan","kode"}` → cookie sesi + profil; audit `login.berhasil` dengan detail `dua_langkah: true`.
- **Kode:** diterima satu langkah sebelum/sesudah (jam ponsel meleset), spasi diabaikan. Kode yang sudah dipakai (termasuk saat mengaktifkan) **tidak bisa dipakai lagi**. Salah → `422 KODE_SALAH` (audit `login.2fa_gagal`); **5 kali salah dalam 15 menit per akun** → `429 TERLALU_SERING` walau lewat tantangan baru. Tantangan tidak dikenal/habis → `401 TANTANGAN_TIDAK_VALID` (web kembali ke isian kata sandi). Batas 20 permintaan/menit per IP sama dengan login.
- **Kode cadangan:** `aktifkan` juga mengembalikan `kode_cadangan`: 10 kode sekali pakai (8 huruf base32, ditampilkan `ABCD-EFGH`), hanya hash SHA-256-nya yang tersimpan. Di `/auth/login/2fa` kode cadangan dipakai di isian `kode` (tanda hubung, spasi, huruf kecil diabaikan); salahnya dihitung sama dengan kode 6 digit. Kode yang dipakai dihapus; audit `login.berhasil` detail `kode_cadangan: true`. `POST /auth/2fa/kode-cadangan` body `{"kode":"123456"}` mengganti semuanya (yang lama tidak berlaku; audit `dua_langkah.kode_cadangan_baru`). `/auth/saya` memuat `kode_cadangan_sisa`. Mematikan/mereset 2FA menghapus kode cadangan.
- **Mematikan:** `POST /auth/2fa/nonaktifkan` body `{"kode"}` → `200 {"data":{"dua_langkah":false}}`; rahasia dihapus. Audit `dua_langkah.nonaktif`.
- Galat lain: `409 DUA_LANGKAH_SUDAH_AKTIF` (mulai/aktifkan saat sudah aktif), `409 DUA_LANGKAH_BELUM_DIMULAI` (aktifkan sebelum mulai), `409 DUA_LANGKAH_BELUM_AKTIF` (nonaktifkan saat belum aktif). Sesi impersonate → `403 DILARANG` untuk ketiga endpoint pengaturan.
- **Kehilangan ponsel:** superadmin mereset 2FA pemilik/manajer lewat `DELETE /admin/pengguna/{id}/2fa` ([admin.md](admin.md)). 2FA akun superadmin direset dari server: `usaha-pusat reset-2fa email@contoh.id` (audit `pengguna.2fa_reset`, detail `lewat: cli`). Atur ulang kata sandi lewat email **tidak** mematikan 2FA.
- Login dev (`DEV_LOGIN=1`, hanya akun seed) tidak meminta kode.

## Ganti kata sandi (P15)

- `POST /auth/ganti-kata-sandi` → `200 {"data":{}}`. Kata sandi baru 8–1024 karakter dan berbeda dari yang lama; kata sandi lama kosong, terlalu panjang, atau yang baru tidak memenuhi syarat → `422` `DATA_TIDAK_VALID`.
- Kata sandi lama salah → `403` `SANDI_LAMA_SALAH` (bukan `401`, supaya web tidak mengira sesinya habis). **5 kali salah dalam 15 menit per akun** → `429` `TERLALU_SERING`; selama terkunci kata sandi lama yang benar pun ditolak.
- Sesi impersonate → `403` `DILARANG`: superadmin tidak boleh mengubah kredensial pemilik.
- Setelah berhasil, **semua sesi lain** akun itu dicabut (perangkat lain, atau pihak yang memegang sesi lama); sesi yang dipakai tetap. Dicatat di audit log sebagai `kata_sandi.ganti` (detail: jumlah sesi dicabut; kata sandi tidak dicatat).

## Login dev (P20)

Seperti aplikasi Layanan: masuk tanpa kata sandi untuk mencoba tiap peran saat pengembangan.

- Aktif hanya bila **`DEV_LOGIN=1`** di lingkungan **dan** `PUBLIC_URL` bukan `https://`. Selain itu kedua endpoint menjawab `404` `TIDAK_DITEMUKAN` seolah tidak ada, dan server mencatat peringatan saat start bila `DEV_LOGIN=1` ditolak karena https.
- Hanya akun seed: email berakhiran `@contoh.id` (dibuat `usaha-pusat seed-dev`). Email lain, akun nonaktif, atau akun yang tidak ada → `404`. Akun asli pelanggan tidak bisa dimasuki walau flag menyala.
- Sesi yang dibuat sama dengan login biasa (cookie `HttpOnly`, 7 hari) dan dicatat di audit log sebagai `login.dev`.
- Web menampilkan tombol "Masuk sebagai …" di halaman login bila `GET /auth/dev/akun` berhasil; bila `404`, bagian itu tidak tampil.
