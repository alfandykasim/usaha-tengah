# Panduan Deploy (P10)

Satu image Docker, konfigurasi lewat variabel lingkungan ([.env.example](../.env.example)). Pilihan tempat dan syaratnya: [dokumen/planning.md](../dokumen/planning.md) bagian 3.2 (cek ulang syarat layanan sebelum dipakai).

## 0. Syarat umum
1. **Domain sendiri** (mis. `pusat.domainanda.com`) diarahkan ke hosting. Aplikasi UsahaKu menyimpan URL ini; selama domain tetap, pindah hosting tidak mengubah apa pun di komputer pelanggan.
2. **Image dibangun di CI**, bukan di hosting. Aktifkan CI dulu: ganti nama `.gitlab-ci.yml.nonaktif` menjadi `.gitlab-ci.yml`, dan beri CI akses SSH ke repo UsahaKu (deploy key) karena `usahaku-protocol` ada di repo privat. Image masuk ke GitLab Container Registry: `registry.gitlab.com/alfandy/usaha-tengah:<sha>`.
3. Buat akun superadmin pertama: `usaha-pusat buat-superadmin` (jalankan di dalam container).

## 0b. Membangun image sendiri (tanpa CI)
```bash
ssh-add                      # kunci dengan akses ke repo UsahaKu (usahaku-protocol privat)
docker/build.sh              # membangun usaha-pusat:production lalu memeriksa isinya
docker/build.sh registry.gitlab.com/alfandy/usaha-tengah:v1   # tag lain, lalu: docker push <tag>
```
Image dibangun bertahap: web (Vite, `pnpm build`) → server (Rust, `cargo build --release --locked`) → runtime `debian:stable-slim` berisi hanya biner dan `web/dist`, berjalan sebagai pengguna biasa (`usaha`, uid 10001). `docker/Dockerfile.dockerignore` memakai daftar izin sehingga `.env`, `target`, `node_modules`, dan dokumen tidak ikut masuk context. Skrip memeriksa: biner dan aset web ada, tidak ada `.env` atau `node_modules`, bukan root. Ukuran sekitar 150 MB. Percobaan cepat: `docker run --rm --network host --env-file .env -e PORT=3999 usaha-pusat:production` lalu `curl localhost:3999/health`.

## 1. Hosting gratis (database Neon + app di Cloud Run/Render)
1. **Neon:** buat proyek, salin connection string → `DATABASE_URL` (tambah `?sslmode=require`).
2. **Cloud Run / Render:** buat layanan dari image di Registry (Registry privat: pakai deploy token GitLab dengan izin `read_registry`).
3. Isi variabel lingkungan: `DATABASE_URL`, `PUBLIC_URL` (domain Anda, `https://`), `PORT` (sesuai hosting), `SKEMA_VERSI_MIN/MAKS`. `WEB_DIR` sudah `/app/web` di image.
4. Arahkan domain ke layanan; HTTPS disediakan hosting.
5. Cek: `GET <PUBLIC_URL>/health` → 200 `{"data":{"status":"ok","db":"ok"}}` (503 bila database mati).
6. Migrasi dijalankan server saat start; tidak ada langkah manual.

Batas: hosting yang tidur saat sepi membuat permintaan pertama lambat; aplikasi UsahaKu offline-first jadi tetap aman, sinkron hanya tertunda.

## 1b. Fly.io (Fly Machines + Fly Managed Postgres)
Konfigurasi ada di `fly.toml` (app `usaha-tengah`, wilayah `sin`, port 3000). Build di server Fly tidak punya akses ke repo privat `usahaku-protocol`, jadi image dibangun di komputer sendiri lalu dikirim.
1. Pasang dan masuk: `curl -L https://fly.io/install.sh | sh`, lalu `fly auth login`.
2. Buat app dan database: `fly launch --no-deploy --copy-config` lalu `fly mpg create --plan developer --name <app>-db --region sin --org <org>` dan `fly mpg attach <id-cluster> -a <app>` (mengisi `DATABASE_URL`).
3. Isi rahasia: `fly secrets set KUNCI_ENKRIPSI_SINKRON=$(openssl rand -hex 32) PUBLIC_URL=https://<app>.fly.dev PROXY_TERPERCAYA=true`. **Cadangkan kunci enkripsi di luar Fly** (tidak bisa dibaca ulang).
4. Bangun dan deploy (butuh ssh-agent): `docker/build.sh && fly deploy --local-only --image usaha-pusat:production --ha=false`.
5. Superadmin pertama: `printf '%s\n' '<kata-sandi>' | fly ssh console -C "/app/usaha-pusat buat-superadmin <email>"`.
6. Tombol "Buat serial" butuh `fly secrets set KUNCI_PENERBIT_SERIAL=...`.

Catatan: `min_machines_running = 0` membuat mesin tidur saat sepi, sehingga ringkasan harian 07.00 WIB bisa terlewat; ubah ke `1` bila dipakai. Kredit awal tanpa kartu menghentikan mesin 5 menit setelah menyala.

## 2. Server sendiri (mini PC, VPS, Raspberry Pi)
```bash
cd docker && cp .env.example .env    # isi PUBLIC_URL, IMAGE, POSTGRES_PASSWORD
docker compose -p container-usahaku -f docker-compose.prod.yml up -d
curl localhost:3000/health
```
Domain: arahkan DNS ke IP server (atau pakai tunnel seperti Cloudflare Tunnel bila tanpa IP publik) dan pasang reverse proxy HTTPS (Caddy/nginx) ke port 3000.

## 3. Pindah dari hosting gratis ke server sendiri
1. Cadangkan data dari Neon: `pg_dump "$DATABASE_URL" -Fc -f usaha.dump`.
2. Jalankan compose produksi di server baru (bagian 2), tunggu `db` sehat, lalu pulihkan: `docker compose -p container-usahaku -f docker/docker-compose.prod.yml exec -T db pg_restore -U usaha -d usaha --clean --if-exists < usaha.dump`.
3. Cek `GET /health` di alamat server baru.
4. Pindahkan DNS domain ke server baru. Perangkat UsahaKu tidak perlu diubah; sinkron yang tertunda terkirim otomatis (idempoten).
5. Matikan layanan lama setelah beberapa hari tanpa lalu lintas.

## 4. Pembaruan
Ganti `IMAGE` ke tag baru, lalu `docker compose -p container-usahaku -f docker/docker-compose.prod.yml pull && docker compose -p container-usahaku -f docker/docker-compose.prod.yml up -d`. Cadangkan database sebelum rilis yang membawa migrasi baru.

## Alamat klien dan batas permintaan

Login (20/menit) dan aktivasi (10/menit) dibatasi per alamat IP. Tanpa reverse proxy server membaca alamat dari koneksi. **Di belakang reverse proxy atau hosting yang menambahkan `X-Forwarded-For`**, isi `PROXY_TERPERCAYA=true` supaya yang dipakai adalah entri paling kanan header itu; tanpa ini semua klien tampak berasal dari alamat proxy dan berbagi satu batas. Jangan aktifkan bila server bisa dijangkau langsung tanpa proxy, karena klien bisa memalsukan header.
