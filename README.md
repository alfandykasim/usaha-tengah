# UsahaCentrall

Server pusat untuk aplikasi kasir **UsahaKu** (offline-first). Fungsinya:

1. **Lisensi**: mengaktifkan perangkat dengan serial.
2. **Sinkron**: menerima data dari tiap database kantor (satu arah, kantor → pusat).
3. **Laporan online**: pemilik usaha melihat penjualan, kas, stok, laba rugi, dan data lain dari mana saja, per kantor atau gabungan.

Rust (Axum, SQLx) + PostgreSQL di server, Vue 3 + Tailwind + IDDS di web, dikemas Docker.

## Mulai cepat (pengembangan)

```bash
pnpm install   # dependensi root dan web
pnpm dev       # semuanya sekaligus
```

`pnpm dev` menyiapkan `.env`, menyalakan Postgres lewat Docker (container `usaha-db`), mengisi data contoh, lalu menjalankan server dan web. Buka alamat web yang dicetak di log (biasanya **http://localhost:5173**) dan klik **Masuk sebagai …** (login tanpa kata sandi, khusus dev).

| Akun contoh | Kata sandi | Untuk |
| :--- | :--- | :--- |
| `admin@contoh.id` | `katasandi123` | Superadmin (tenant, serial, sinkron, pengaturan sistem) |
| `pemilik@contoh.id` | `sementara-1` | Pemilik usaha "Warung Contoh" (laporan) |

Ctrl+C menghentikan semuanya. Bila port 3000 atau 5173 terpakai, otomatis dipakai port kosong berikutnya.

**Syarat:** Node 22 + pnpm (`corepack enable`), Rust stable, Docker, dan **ssh-agent aktif** (`ssh-add`) dengan akses ke repo [UsahaKu](https://gitlab.com/alfandy/usahaku): dependensi `usahaku-protocol` ada di repo privat.

### Perintah

| Perintah | Fungsi |
| :--- | :--- |
| `pnpm dev` | Database + data contoh + server (:3000) + web (:5173) |
| `pnpm dev:server` / `pnpm dev:web` | Hanya salah satunya |
| `pnpm seed` | Isi ulang data contoh (aman diulang) |
| `pnpm test` | Tes server (`cargo test`) dan web (`vitest`) |
| `pnpm lint` / `pnpm build` | Biome / build web (`vue-tsc` + Vite) |
| `pnpm e2e` | Uji browser terhadap image produksi (lihat bagian Tes) |

<details>
<summary>Menjalankan manual (tanpa <code>pnpm dev</code>)</summary>

```bash
# 1. Database
docker run -d --name usaha-db -p 5432:5432 \
  -e POSTGRES_USER=usaha -e POSTGRES_PASSWORD=usaha -e POSTGRES_DB=usaha postgres:17
cp .env.example .env     # isi DATABASE_URL=postgresql://usaha:usaha@localhost:5432/usaha, DEV_LOGIN=1
# 2. Server (migrasi otomatis), dari root repo
cargo run --locked
cargo run --locked -- seed-dev          # data contoh
# 3. Web
cd web && pnpm install && pnpm dev
```

Tanpa data contoh: `printf '%s\n' 'katasandi123' | cargo run --locked -- buat-superadmin admin@contoh.id`, lalu buat tenant dari web (Superadmin → Tenant → Tambah tenant). Bila port 5432 dipakai Postgres lain, ganti port di perintah dan `DATABASE_URL` (mis. 5434) supaya migrasi tidak berjalan di database proyek lain.
</details>

## Isi repo

```
server/      Rust (Axum + SQLx), biner `usaha-pusat`
web/         Vue 3 + Vite + Tailwind v4 + IDDS (@idds/vue)
migrations/  Migrasi SQL (dijalankan server saat start)
docker/      Dockerfile, compose, skrip build (lihat docker/README.md)
scripts/     dev.mjs (pnpm dev), uji-e2e.sh, backup
docs/        api/ (kontrak per modul), adr/ (keputusan arsitektur), deploy.md, operasi.md
dokumen/     Rencana dan arsitektur
```

## Peran dan menu

| Peran | Menu |
| :--- | :--- |
| **Superadmin** | Dasbor (ringkasan + Perlu perhatian), Tenant (kelola, serial, sinkron, *Lihat sebagai*), Pengguna, Monitor sinkron, Perlu perhatian, Riwayat sinkron, Perangkat sinkron, Audit log, Landing page, Pengaturan sistem (Umum, Aplikasi, Email SMTP), Sistem & log (ringkasan, grafik metrik langsung, log dengan detail dan unduh .log, database, cadangan dan pemulihan). Detail tenant: paket langganan (batas kantor, berlaku sampai) dan unduh data usaha (.json) |
| **Pemilik** | Dasbor, Penjualan, Kas, Stok, Produk, Pelanggan, Data keuangan, Pembelian, Laundry, Kos dan sewa, Booking, Semua data, Laporan keuangan (cetak berkop), Analisis (antar kantor, pelanggan, prediksi stok habis), Kantor, Pengguna, Pengaturan usaha (termasuk unduh data usaha .json) |
| **Manajer** | Seperti pemilik, hanya melihat laporan (tanpa Pengguna dan Pengaturan usaha) |

Web **hanya membaca** data usaha; semua data berasal dari aplikasi UsahaKu desktop dan tidak bisa diubah dari web. Satu akun bisa memegang beberapa usaha (tenant); filter **Usaha dan kantor** memilih gabungan, satu usaha, atau satu kantor.

## Konsep singkat: tenant, kantor, token

- **Tenant** = satu pelanggan (pemilik usaha). Satu tenant boleh punya banyak **kantor**; nama kantor unik per tenant.
- **Kantor** = satu database UsahaKu desktop.
- **Secret Key** (satu per tenant) membuktikan perangkat milik tenant itu. **Personal Token** (satu per kantor) menentukan kantor mana yang menerima data. Penjelasan lengkap dan alasannya: [docs/adr/0001](docs/adr/0001-tenant-kantor-dan-identitas-sinkron.md).

## Konfigurasi

Semua lewat variabel lingkungan; berkas contoh: [.env.example](.env.example). Jangan commit `.env`.

| Variabel | Arti |
| :--- | :--- |
| `DATABASE_URL` | PostgreSQL standar (wajib) |
| `PORT` | Port server (bawaan 3000) |
| `PUBLIC_URL` | Alamat publik; `https://` mengaktifkan cookie `Secure` dan mematikan `DEV_LOGIN` |
| `KUNCI_ENKRIPSI_SINKRON` | 64 heksadesimal (`openssl rand -hex 32`). **Wajib** untuk sinkron desktop dan kata sandi SMTP. Cadangkan di luar database |
| `KUNCI_PENERBIT_SERIAL` | Opsional: kunci privat penerbit serial untuk tombol "Buat serial" |
| `SKEMA_VERSI_MIN` / `SKEMA_VERSI_MAKS` | Rentang versi skema UsahaKu yang diterima (di luar rentang → 426) |
| `PROXY_TERPERCAYA` | `true` bila ada reverse proxy di depan server |
| `DEV_LOGIN` | `1` = login cepat untuk akun `*@contoh.id` (hanya dev) |
| `WEB_DIR`, `RUST_LOG` | Folder web hasil build, tingkat log |

Pengaturan yang bisa diubah dari web (tanpa restart): **Pengaturan sistem** (superadmin). Nilai database menggantikan bawaan `.env` sampai dipilih **Gunakan bawaan**.

## Menyambungkan UsahaKu desktop

Prasyarat: `KUNCI_ENKRIPSI_SINKRON` terisi, `PUBLIC_URL` berupa alamat HTTPS, server dijalankan ulang.

1. Superadmin: **Tenant → Kelola → Sinkron**. Tambah kantor, tampilkan Secret Key, buat **Personal Token** untuk kantor itu (tampil sekali; bisa dicetak sebagai lembar serah terima lewat **Unduh panduan PDF**).
2. Desktop: **Pengaturan → Backup & sinkron → Server pusat**. Isi URL, Secret Key tenant, dan Personal Token kantor, lalu **Hubungkan**.
3. Periksa: **Monitor sinkron** atau kartu *Data terakhir tersinkron* di dasbor pemilik.

**Aturan penting**

- Satu kantor = satu database (sambungan pertama mengikat). Pindah komputer: Superadmin menekan **Lepas ikatan**.
- **Ganti token:** buat token baru, tempel di desktop, lalu cabut yang lama. Data tidak terputus. Token yang tinggal < 14 hari tampil di **Perlu perhatian**.
- **Kantor bisa dinonaktifkan** (Tenant → Sinkron). Kantor nonaktif tidak menerima sinkron; kasir dan data lokal di desktop tetap normal, desktop berhenti mengirim dan lanjut otomatis bila diaktifkan lagi. Data lama tetap tersimpan.
- Satu database yang dikirim ke dua tenant akan tersimpan dua salinan dan membuat laporan gabungan menghitung ganda. Gunakan satu database per kantor fisik.

| Gejala | Penyebab dan tindakan |
| :--- | :--- |
| 503 "belum diaktifkan" | `KUNCI_ENKRIPSI_SINKRON` kosong atau server belum dijalankan ulang |
| 401 `TOKEN_TIDAK_VALID` | Token dicabut atau kedaluwarsa, Secret Key salah, atau usaha nonaktif. Buat token baru |
| 403 `KANTOR_NONAKTIF` | Kantor dinonaktifkan di pusat (bukan galat; desktop berhenti mengirim) |
| 409 `KANTOR_SUDAH_TERIKAT` | Kantor terikat ke database lain: **Lepas ikatan** |
| 422 `SUMBER_TIDAK_VALID` | Perbarui UsahaKu desktop |
| 429 | Lebih dari 600 permintaan/menit per IP |

Kontrak lengkap: [docs/api/kredensial-sinkron.md](docs/api/kredensial-sinkron.md).

## Email: atur ulang kata sandi dan ringkasan harian

1. Superadmin: **Pengaturan sistem → Email (SMTP)**. Isi host, port, keamanan (STARTTLS 587 / SSL 465), akun, pengirim, dan **alamat web aplikasi** (dipakai pada tautan email), lalu **Simpan**. Kata sandi SMTP disimpan terenkripsi (butuh `KUNCI_ENKRIPSI_SINKRON`).
2. Tekan **Kirim email uji** ke alamat Anda.
3. Aktifkan **Aktifkan pengiriman email**. Halaman Masuk lalu menampilkan **Atur ulang lewat email** (tautan berlaku 60 menit, sekali pakai).
4. Opsional: **Kirim ringkasan harian** (sekitar 07.00 WIB): pemilik menerima barang menipis dan kantor yang lama tidak sinkron; superadmin menerima daftar Perlu perhatian.

## Keamanan akun: verifikasi dua langkah

Menu **Keamanan akun** (semua peran): ganti kata sandi dan **Siapkan verifikasi dua langkah** (pindai QR dengan Google Authenticator/Microsoft Authenticator/Aegis, masukkan kode 6 digit). Sejak itu login meminta kode setelah kata sandi. Butuh `KUNCI_ENKRIPSI_SINKRON` (rahasia disimpan terenkripsi). Ponsel hilang: superadmin menekan **Reset 2FA** di menu Pengguna untuk pemilik/manajer; akun superadmin direset dari server:

```bash
usaha-pusat reset-sandi admin@domainanda.com   # lupa kata sandi (diminta dua kali; semua sesi diakhiri)
usaha-pusat reset-2fa admin@domainanda.com    # Docker: docker compose ... exec app /app/usaha-pusat reset-2fa …; Fly: fly ssh console -C "/app/usaha-pusat reset-2fa …"
```

## Pengaturan sistem lain

- **Identitas aplikasi:** tab **Aplikasi** di Pengaturan sistem mengatur nama, deskripsi, dan logo (PNG/JPEG/WebP/SVG ≤ 512 KB) yang tampil di halaman Masuk, Landing page, sidebar, judul tab, dan ikon tab.
- **Penerbitan serial:** kunci privat dari alat `buat-serial` UsahaKu (`~/.usahaku/serial-signing.key`), harus cocok dengan kunci publik aplikasi. Jangan membuat pasangan baru untuk aplikasi yang sudah beredar. Alternatif: `KUNCI_PENERBIT_SERIAL` di lingkungan, atau terbitkan luring lalu **Daftarkan serial**.
- **Versi skema sinkron:** pastikan rentang mencakup semua versi kantor yang masih dipakai.

## Tes dan pemeriksaan

```bash
export DATABASE_URL=postgresql://usaha:usaha@localhost:5432/usaha   # sesuaikan port
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings
cargo test --locked          # tiap tes membuat database sementara sendiri (#[sqlx::test])
pnpm --dir web lint && pnpm --dir web test && pnpm --dir web build
```

**Uji browser end-to-end** (`pnpm e2e` atau `scripts/uji-e2e.sh`): membangun image produksi, menjalankannya di compose sementara (port 3100, database kosong), menjalankan Chromium (Playwright, `web/e2e/uji.mjs`), lalu membersihkan semuanya; `docker/.env` Anda tidak disentuh. `SKIP_BUILD=1` memakai image yang sudah ada. Gambar Panduan dibuat ulang dengan `pnpm --dir web panduan:gambar` dan gambar Landing page dengan `pnpm --dir web landing:gambar` (server dev dengan data contoh).

## Instalasi pertama tanpa database
Jalankan server **tanpa** `DATABASE_URL`: halaman instalasi muncul di `/`. Masukkan token (dicetak di log, atau `TOKEN_PASANG`), pilih **Supabase** (connection string, port 5432) atau **PostgreSQL sendiri**, uji koneksi, buat superadmin pertama, lalu Pasang. Migrasi berjalan otomatis dan server lanjut tanpa restart. Di Docker, alamat database disimpan di volume `/data/konfigurasi` (bertahan saat container di-restart atau image dibangun ulang; hilang hanya bila volume dihapus, mis. `down -v`). Pakai `docker/docker-compose.pasang.yml` (sudah memasang volumenya) atau `docker run -p 3000:3000 -v usaha-konfigurasi:/data/konfigurasi <IMAGE>`. Bila volume hilang, data tetap aman di database; pemasang muncul lagi, masukkan alamat yang sama, dan superadmin lama dipakai apa adanya. Untuk server yang dikelola ketat, isi `DATABASE_URL` sebagai variabel lingkungan (selalu didahulukan). Kontrak: [docs/api/pasang.md](docs/api/pasang.md).

## Produksi (Docker)

```bash
docker/build.sh                                   # membangun image usaha-pusat:production
cd docker && cp .env.example .env                 # isi IMAGE, POSTGRES_PASSWORD, PUBLIC_URL, KUNCI_ENKRIPSI_SINKRON
docker compose -p container-usahaku -f docker-compose.prod.yml up -d
curl localhost:3000/health
```

Panduan lengkap, cadangan, dan pembaruan: [docker/README.md](docker/README.md), [docs/deploy.md](docs/deploy.md), [docs/operasi.md](docs/operasi.md).

## Deploy ke Fly.io

**Cara tercepat (tanpa database di Fly, pakai Supabase atau Postgres sendiri lewat halaman pemasang):**

```bash
fly apps create <app> -o <org>                 # lalu ganti `app` di fly.toml dengan nama itu
fly volumes create konfigurasi -r sin -s 1 -a <app>   # menyimpan alamat database yang Anda masukkan di pemasang
fly secrets set -a <app> PUBLIC_URL=https://<app>.fly.dev PROXY_TERPERCAYA=true TOKEN_PASANG=<token-min-8-karakter> KUNCI_ENKRIPSI_SINKRON=<64-heks>
docker/build.sh                                 # image dibangun lokal (repo protokol privat)
fly deploy -a <app> --local-only --image usaha-pusat:production --ha=false
```

Buka `https://<app>.fly.dev`, masukkan `TOKEN_PASANG`, pilih Supabase (port 5432) atau PostgreSQL sendiri, buat superadmin (kata sandi diminta dua kali), lalu Pasang. Setelah selesai, `fly secrets unset TOKEN_PASANG -a <app>`. Akun Fly harus punya metode pembayaran (mesin percobaan berhenti setelah 5 menit). Lupa kata sandi: `fly ssh console -a <app> -C "/app/usaha-pusat reset-sandi <email>"` (di terminal interaktif diminta dua kali; tambahkan `-t`/`--pty` bila perlu). Cara berbasis Fly Postgres di bawah tetap berlaku bila Anda memilihnya.

Konfigurasi sudah ada di [`fly.toml`](fly.toml) (app `usaha-tengah`, wilayah Singapura `sin`, port 3000). Jalankan semua perintah dari root repo dan ganti:

- `<app>`: nama app (unik di seluruh Fly; `fly launch` menyimpannya di `fly.toml`),
- `<org>`: slug organisasi Fly Anda (lihat `fly orgs list`),
- `<email>`: email akun superadmin.

**1. Pasang flyctl dan masuk** (sekali per komputer)

```bash
curl -L https://fly.io/install.sh | sh
export PATH="$HOME/.fly/bin:$PATH"    # tambahkan juga baris ini ke ~/.zshrc atau ~/.bashrc
fly auth login
```

**2. Pertama kali: buat app dan database**

```bash
fly launch --no-deploy --copy-config --no-db --name <app> --org <org>   # app dari fly.toml, belum di-deploy
fly mpg create --plan dev-256 --name <app>-db --region sin --org <org>   # paket Developer (termurah); catat ID cluster
fly mpg attach <id-cluster> -a <app>                                     # mengisi rahasia DATABASE_URL
```

Keluaran `fly mpg create` memuat kata sandi database: jangan dibagikan. Daftar paket dan harganya: `fly mpg plans`.

**3. Isi rahasia**

```bash
KUNCI=$(openssl rand -hex 32); echo "$KUNCI"    # salin kunci ini ke pengelola kata sandi SEKARANG
fly secrets set -a <app> KUNCI_ENKRIPSI_SINKRON="$KUNCI" PUBLIC_URL=https://<app>.fly.dev PROXY_TERPERCAYA=true
unset KUNCI
```

> **Cadangkan kunci enkripsi di luar Fly** (pengelola kata sandi, atau kertas di tempat aman). Fly tidak bisa menampilkannya lagi. Kunci ini wajib untuk sinkron desktop, kata sandi SMTP, dan verifikasi dua langkah; bila hilang atau diganti, semua yang sudah terenkripsi dengannya tidak bisa dibaca lagi.

Opsional, untuk tombol **Buat serial** (isi berkas tidak tampil di layar; jangan ditampilkan atau di-commit):

```bash
fly secrets set -a <app> KUNCI_PENERBIT_SERIAL="$(cat ~/.usahaku/serial-signing.key)"
```

**4. Bangun dan deploy**

Image dibangun di komputer sendiri, bukan di server Fly, karena dependensi `usahaku-protocol` ada di repo privat dan butuh ssh-agent.

```bash
ssh-add                                         # kunci SSH yang punya akses ke repo UsahaKu
docker/build.sh                                 # membangun image usaha-pusat:production
fly deploy --local-only --image usaha-pusat:production --ha=false -a <app>
curl https://<app>.fly.dev/health               # sehat: {"data":{"status":"ok","db":"ok"}}
fly logs -a <app>                               # bila gagal; Ctrl+C untuk berhenti
```

**5. Akun superadmin pertama**

```bash
read -rs SANDI    # ketik kata sandi superadmin (minimal 8 karakter, tidak tampil), lalu Enter
printf '%s\n' "$SANDI" | fly ssh console -a <app> -C "/app/usaha-pusat buat-superadmin <email>"; unset SANDI
```

Buka `https://<app>.fly.dev`, masuk dengan akun itu, lalu nyalakan verifikasi dua langkah di **Keamanan akun**. Ponsel superadmin hilang:

```bash
fly ssh console -a <app> -C "/app/usaha-pusat reset-2fa <email>"
```

`fly ssh console` butuh mesin yang menyala. Bila mesin sedang tidur, bangunkan dulu dengan `curl https://<app>.fly.dev/health`.

**Memperbarui versi**

```bash
git switch main && git pull
fly mpg backup create <id-cluster>              # cadangan dulu; cek selesai dengan: fly mpg backup list <id-cluster>
docker/build.sh
fly deploy --local-only --image usaha-pusat:production --ha=false -a <app>
```

Migrasi database berjalan otomatis saat server mulai. Cadangan rutin dan pemulihan: [docs/operasi.md](docs/operasi.md) (dari komputer Anda, database Fly hanya bisa dijangkau lewat `fly mpg proxy <id-cluster>`).

**Biaya dan batas**

- `min_machines_running = 0` di `fly.toml` membuat mesin tidur saat sepi (lebih hemat; permintaan pertama sesudahnya lambat beberapa detik). Akibatnya **ringkasan harian 07.00 WIB bisa terlewat**. Bila email ringkasan dipakai, ubah ke `1` lalu deploy ulang.
- Kredit awal Fly tanpa kartu kredit menghentikan mesin 5 menit setelah menyala. Untuk pemakaian sungguhan, tambahkan kartu.
- Database Managed Postgres ditagih per bulan sesuai paket.
- Alamat server disimpan di setiap UsahaKu desktop. Bila ingin memakai domain sendiri, pasang sebelum menyambungkan kantor (lihat [docs/deploy.md](docs/deploy.md) bagian 0).

Hosting lain (Render, Cloud Run dengan Neon, server sendiri): [docs/deploy.md](docs/deploy.md).

## Pemecahan masalah pengembangan

| Gejala | Tindakan |
| :--- | :--- |
| `Address already in use` | `pnpm dev` otomatis memilih port lain. Bila menjalankan `cargo run` manual, hentikan proses lama atau ubah `PORT` |
| `DATABASE_URL belum diisi` | `.env` tidak ditemukan dari folder kerja: jalankan dari root repo atau `export DATABASE_URL=…` |
| `cargo` gagal mengunduh `usahaku-protocol` | Aktifkan ssh-agent (`eval $(ssh-agent) && ssh-add`) dengan akses ke repo UsahaKu |
| Database tidak menyala | `docker start usaha-db`; cek port di `DATABASE_URL` |
| "Alamat tidak ditemukan" dari API | Server dev lama belum memuat kode baru: hentikan lalu `pnpm dev` ulang |
| Tombol "Masuk sebagai …" tidak ada | `DEV_LOGIN=1` di `.env` (diabaikan bila `PUBLIC_URL` berawalan `https://`); mulai ulang server |

## Berkontribusi dan dokumen

Alur Issue → branch → commit → MR ada di [CONTRIBUTING.md](CONTRIBUTING.md); pekerjaan berikutnya di [ROADMAP.md](ROADMAP.md); riwayat di [CHANGELOG.md](CHANGELOG.md); panduan agen AI di [AGENTS.md](AGENTS.md).

- Rencana, arsitektur, skema database: [dokumen/planning.md](dokumen/planning.md)
- Kontrak API: [API-CONTRACT.md](API-CONTRACT.md) dan [docs/api/](docs/api/)
- Keputusan arsitektur: [docs/adr/](docs/adr/)
