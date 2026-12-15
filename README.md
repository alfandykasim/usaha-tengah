# UsahaCentrall

Server pusat untuk aplikasi kasir **UsahaKu**: mengaktifkan perangkat dengan serial, menerima sinkron data dari tiap kantor, dan menampilkan laporan online per tenant. Rust (Axum, SQLx) + PostgreSQL, web Vue 3 + IDDS (@idds/vue), dikemas Docker.

```
server/      Rust (Axum + SQLx), biner `usaha-pusat`
web/         Vue 3 + Vite + Tailwind v4 + IDDS (@idds/vue)
migrations/  Migrasi SQL (dijalankan server saat start)
docs/api/    Kontrak API per modul
dokumen/     Rencana dan arsitektur
```

## Persyaratan
Rust (stable), Node 22 + pnpm (`corepack enable`), Docker, dan **ssh-agent aktif** dengan akses ke repo [UsahaKu](https://gitlab.com/alfandy/usahaku) (dependensi `usahaku-protocol` ada di repo privat).

## Menjalankan untuk pengembangan

**Cara cepat** (seperti UsahaKu: dari root repo, dua perintah):
```bash
pnpm install   # memasang dependensi root dan web
pnpm dev       # .env, Postgres (Docker), data contoh, server :3000, dan web :5173 sekaligus
```
`pnpm dev` membuat `.env` dari `.env.example` bila belum ada (database lokal dan `DEV_LOGIN=1`), menyalakan atau membuat container `usaha-db` mengikuti port di `DATABASE_URL`, mengisi data contoh (`seed-dev`, aman diulang), lalu menjalankan server Rust dan web Vite dengan log berawalan `[server]` dan `[web]`. Bila port 3000 atau 5173 sudah terpakai, otomatis dipakai port kosong berikutnya (3001, 5174, …) dan alamat sebenarnya dicetak di log; proxy web ke server ikut menyesuaikan. Buka alamat web itu dan pakai tombol **Masuk sebagai …**. Ctrl+C menghentikan keduanya. Perintah lain: `pnpm dev:server`, `pnpm dev:web`, `pnpm seed`, `pnpm test`, `pnpm lint`, `pnpm build`, `pnpm e2e`.

**Langkah manual** (bila ingin mengatur sendiri):

**1. Database** (compose bawaan tidak membuka port 5432, jadi pakai container terpisah):
```bash
docker run -d --name usaha-db -p 5432:5432 \
  -e POSTGRES_USER=usaha -e POSTGRES_PASSWORD=usaha -e POSTGRES_DB=usaha postgres:17
cp .env.example .env
```
Lalu isi `.env`: `DATABASE_URL=postgresql://usaha:usaha@localhost:5432/usaha`. Bila port 5432 sudah dipakai Postgres lain, ganti `-p 5432:5432` dan port di `DATABASE_URL` (mis. 5434); jangan sampai migrasi berjalan di database proyek lain.

**2. Server** (port 3000, migrasi jalan otomatis). Server memuat `.env` dari folder kerja (atau induknya) sendiri; variabel yang sudah ada di shell tidak ditimpa. Jalankan dari root repo:
```bash
cargo run --locked
```
Web hasil build disajikan dari `web/dist` (ubah dengan `WEB_DIR`); tanpa build, API tetap jalan. Bila muncul `DATABASE_URL belum diisi`, `.env` tidak ditemukan dari folder tempat perintah dijalankan: pindah ke root repo atau `export DATABASE_URL=…`.

**3. Web** (hot reload; `/api` dan `/health` diteruskan ke server):
```bash
cd web && pnpm install && pnpm dev
```

**4. Akun dan login.** Cara cepat: isi data contoh (hanya untuk pengembangan; ditolak bila `PUBLIC_URL` berawalan `https://`, aman diulang):

```bash
cargo run --locked -- seed-dev
```
Hasilnya: superadmin `admin@contoh.id` / `katasandi123`, pemilik `pemilik@contoh.id` / `sementara-1`, tenant "Warung Contoh" dengan 2 kantor, data penjualan 3 hari supaya laporan terisi, dan paket harga contoh di landing page (ubah dari halaman superadmin → Landing page). Lewati langkah a–c di bawah bila memakai seed.

**Login tanpa kata sandi (khusus dev):** isi `DEV_LOGIN=1` di `.env`, jalankan ulang server, lalu di halaman login muncul tombol **Masuk sebagai …** untuk akun seed (`*@contoh.id`). Mati otomatis bila `PUBLIC_URL` berawalan `https://`, dan hanya berlaku untuk akun seed (akun asli tidak bisa dimasuki).

Cara manual:

```bash
# a. Superadmin (kata sandi minimal 8 karakter, dibaca dari stdin)
printf '%s\n' 'katasandi123' | cargo run --locked -- buat-superadmin admin@contoh.id

# b. Login superadmin; cookie sesi disimpan di berkas cj.txt
curl -s -c cj.txt -H 'Content-Type: application/json' localhost:3000/api/v1/auth/login \
  -d '{"email":"admin@contoh.id","kata_sandi":"katasandi123"}'

# c. Buat tenant + akun pemilik (kata sandi sementara)
curl -s -b cj.txt -H 'Content-Type: application/json' localhost:3000/api/v1/admin/tenant \
  -d '{"nama":"Warung Contoh","email":"pemilik@contoh.id","kata_sandi":"sementara-1"}'
```
Lalu buka web dan masuk dengan `pemilik@contoh.id` / `sementara-1`. Superadmin yang login di web melihat halaman superadmin (tenant, serial, dan tombol "Lihat sebagai" untuk membuka laporan tenant lewat impersonate); langkah b dan c di atas juga bisa dilakukan di sana. Detail endpoint: [docs/api/](docs/api/).

Laporan butuh data sinkron (sudah ada bila memakai `seed-dev`). Kirim lewat `POST /api/v1/sinkron/push` dengan token perangkat (hasil `POST /api/v1/aktivasi`), atau isi tabel `data_sinkron` langsung dengan SQL.

## Tes dan pemeriksaan
```bash
export DATABASE_URL=postgresql://usaha:usaha@localhost:5432/usaha
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cd web && pnpm lint && pnpm test && pnpm build
```
Tes server memakai `#[sqlx::test]`: tiap tes membuat database sementara sendiri, jadi data dev tidak tersentuh.

## Docker
```bash
docker compose -p container-usahaku -f docker/docker-compose.yml up --build   # pengembangan: build lokal, butuh ssh-agent
docker/build.sh                                          # membangun image produksi (lihat docker/README.md)
```
Panduan deploy dan pindah hosting: [docs/deploy.md](docs/deploy.md).

## Konfigurasi
Semua lewat variabel lingkungan; daftar dan artinya ada di [.env.example](.env.example). Jangan commit `.env`.

### Aktifkan sinkron laporan UsahaKu desktop

`KUNCI_ENKRIPSI_SINKRON` adalah kunci internal UsahaCentrall untuk mengenkripsi dan membaca kembali Secret Key setiap usaha di PostgreSQL. Jika variabel ini kosong, sinkron laporan melalui API v2 belum aktif.

1. Buat kunci sekali dengan perintah berikut. Hasilnya terdiri dari 64 karakter heksadesimal.

   ```bash
   openssl rand -hex 32
   ```

2. Isi `KUNCI_ENKRIPSI_SINKRON` di `.env` server dengan hasil tersebut. Siapkan alamat HTTPS dan isi `PUBLIC_URL` dengan alamat itu. Jalankan ulang server agar migrasi dan pengisian Secret Key untuk usaha lama berjalan. Jika memakai Docker Compose, buat ulang kontainer `app` agar membaca variabel yang baru.
3. Masuk sebagai Superadmin. Di **Admin → Tenant & serial → Detail**, bagian **Sinkron laporan UsahaKu**: tampilkan Secret Key (bisa dibuat ulang), buat Personal Token untuk kantor, lalu tekan **Unduh panduan PDF** untuk lembar serah terima beserta langkah di desktop. Satu kantor hanya terhubung ke satu database; lepas ikatan di halaman yang sama bila komputer diganti.
4. Di UsahaKu desktop, buka **Pengaturan → Backup & sinkron → Server pusat**. Isi URL HTTPS, Secret Key usaha, dan Personal Token kantor, lalu **Hubungkan**.
5. Periksa di web: **Monitor sinkron** (Superadmin) atau kartu *Data terakhir tersinkron* di dasbor pemilik menunjukkan kapan kantor terakhir mengirim.

**Aturan sambungan**

- Sinkron opsional; kasir tetap jalan tanpa pusat. Serial hanya untuk lisensi, bukan sinkron.
- Personal Token tampil sekali saat dibuat (bisa dicetak). Lupa token: cabut lalu buat baru kapan saja.
- Satu kantor hanya menerima satu database. Sambungan pertama mengikat kantor; database lain (termasuk salinan di mesin lain) ditolak sampai Superadmin menekan **Lepas ikatan**. Mengganti token tidak melepas ikatan.
- Desktop wajib mengirim `X-Sumber-Id` (lihat kontrak); aplikasi yang belum memperbarui ditolak 422.

**Pemecahan masalah**

| Gejala | Penyebab dan tindakan |
| --- | --- |
| Kartu sinkron menampilkan "belum diaktifkan" (503) | `KUNCI_ENKRIPSI_SINKRON` kosong atau server belum dijalankan ulang. |
| 401 `TOKEN_TIDAK_VALID` | Token dicabut, Secret Key atau token salah, atau usaha nonaktif. |
| 409 `KANTOR_SUDAH_TERIKAT` | Kantor terikat ke database lain. Superadmin: **Lepas ikatan**. |
| 422 `SUMBER_TIDAK_VALID` | Versi UsahaKu belum mengirim identitas sumber; perbarui aplikasi. |
| 429 | Lebih dari 600 permintaan per menit per IP; tunggu sebentar. |

Cadangkan kunci enkripsi di penyimpanan rahasia di luar database. Gunakan nilai yang sama di seluruh instance dan saat memindahkan server atau memulihkan database. Jika kunci diganti atau hilang, server tidak dapat membaca Secret Key yang dienkripsi sebelumnya. Lihat [kontrak kredensial sinkron](docs/api/kredensial-sinkron.md).

## Berkontribusi
Alur Issue → branch → commit → MR ada di [CONTRIBUTING.md](CONTRIBUTING.md). Pekerjaan berikutnya di [ROADMAP.md](ROADMAP.md); riwayat di [CHANGELOG.md](CHANGELOG.md). Panduan untuk agen AI: [AGENTS.md](AGENTS.md).

## Dokumen
- Rencana, arsitektur, skema database: [dokumen/planning.md](dokumen/planning.md)
- Kontrak API: [API-CONTRACT.md](API-CONTRACT.md)

### Pengaturan sistem

Buka **Superadmin → Pengaturan sistem** atau **Lainnya → Pengaturan sistem** di ponsel. Nilai database menggantikan bawaan server sampai Anda memilih **Gunakan bawaan**. Perubahan dari menu langsung berlaku. Perubahan berkas `.env` memerlukan restart backend.

- **Penerbitan serial** memakai kunci privat Ed25519 dari alat `buat-serial` UsahaKu. Gunakan isi berkas `~/.usahaku/serial-signing.key` atau berkas yang ditunjuk `USAHAKU_SERIAL_KEY` di komputer penerbit. Harus cocok dengan kunci publik aplikasi. Jangan membuat pasangan baru untuk aplikasi yang sudah beredar.
- Untuk menyimpan kunci lewat menu, pasang `KUNCI_ENKRIPSI_SINKRON` tetap di server dan gunakan HTTPS di produksi. Cadangkan kunci enkripsi terpisah dari database. Jangan mengganti kunci yang sudah dipakai karena kredensial lama tidak akan terbaca. Pilihan lain adalah memasang `KUNCI_PENERBIT_SERIAL` langsung di lingkungan server atau tetap menerbitkan secara luring dan memilih **Daftarkan serial**.
- **Versi skema sinkron** mengikuti `SKEMA_VERSI_MIN` dan `SKEMA_VERSI_MAKS` (bawaan 1 sampai 1000). Pastikan rentang mencakup semua versi kantor yang masih digunakan.

## Uji end-to-end di browser

```bash
scripts/uji-e2e.sh              # membangun image produksi, menjalankannya di compose sementara (port 3100), lalu menjalankan web/e2e/uji.mjs
SKIP_BUILD=1 scripts/uji-e2e.sh # memakai image usaha-pusat:production yang sudah ada
```
Uji memakai Chromium (Playwright) terhadap database kosong dan membersihkan semuanya setelah selesai (`docker/.env` Anda tidak disentuh). Mencakup login, tenant, kantor dan token, reset sandi lewat drawer, audit log, Landing page (panah, seret mouse, seret sentuh, pindah isi antarpaket), Lihat sebagai, ganti kata sandi, semua tab laporan, dan tampilan ponsel. Gambar Panduan dibuat ulang dengan `pnpm --dir web panduan:gambar` (server dev dengan data contoh).
