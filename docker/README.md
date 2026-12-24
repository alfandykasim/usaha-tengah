# Docker UsahaCentrall

Semua konfigurasi Docker ada di folder ini. Konteks build selalu **root repo** (`context: ..`). Satu image berisi server Rust **dan** web (Vite) yang sudah dibuild; database Postgres terpisah di container `db`.

## Pilih skenario

| Saya ingin… | Perintah |
| :--- | :--- |
| Mengembangkan (hot reload, tanpa Docker untuk app) | Dari root: `pnpm install && pnpm dev` (lihat [README](../README.md)) |
| Mencoba seluruh sistem di Docker (build lokal) | `docker compose -p container-usahaku -f docker/docker-compose.yml up --build` |
| Menjalankan di server sendiri | [Produksi](#produksi-server-sendiri) di bawah |
| Memastikan image produksi sehat | `pnpm e2e` (uji browser otomatis, membersihkan sendiri) |

## Isi folder

| File | Fungsi |
| :--- | :--- |
| `../Dockerfile` (di akar repo) | Image produksi: web (Vite) → server (Rust) → runtime `debian:stable-slim`, pengguna non-root |
| `../Dockerfile.dockerignore` (di akar repo) | Daftar izin context build (hanya `web`, `server`, `migrations`, Cargo) |
| `build.sh` | Membangun image lalu memeriksa isinya |
| `docker-compose.yml` | Pengembangan: build lokal + Postgres (membaca `.env` di root repo) |
| `docker-compose.prod.yml` | Produksi: image jadi + Postgres + cadangan harian otomatis (membaca `docker/.env`) |
| `.env.example` | Variabel compose produksi → salin ke `docker/.env` (jangan di-commit) |

Semua perintah compose memakai `-p container-usahaku` (nama proyek tetap): container, jaringan, dan volume bernama `container-usahaku-…` (mis. volume `container-usahaku_pgdata`), apa pun nama foldernya. **Bila sebelumnya menjalankan compose tanpa `-p`, volume datanya bernama lain** (`<nama-folder>_pgdata`): cadangkan dengan `pg_dump` dan pulihkan ke proyek baru, atau pakai nama proyek lama, supaya data tidak "hilang".

## Membangun image

```bash
ssh-add                                  # kunci dengan akses ke repo UsahaKu (usahaku-protocol privat)
docker/build.sh                          # → usaha-pusat:production
docker/build.sh registry.gitlab.com/alfandy/usaha-tengah:v1 \
  && docker push registry.gitlab.com/alfandy/usaha-tengah:v1
```

Build butuh ssh-agent (dependensi Git privat) dan memakai cache pnpm dan cargo, jadi build ulang jauh lebih cepat dari build pertama. Setelah build, skrip memeriksa isi image tanpa mount: biner dan aset web ada, tidak ada `.env` atau `node_modules`, dan tidak berjalan sebagai root.

## Pengembangan dengan Docker

```bash
cp .env.example .env        # di root repo (isi DEV_LOGIN=1 untuk login cepat)
docker compose -p container-usahaku -f docker/docker-compose.yml up --build
```

Buka http://localhost:3000. Isi data contoh: `docker compose -p container-usahaku -f docker/docker-compose.yml exec app /app/usaha-pusat seed-dev`.

## Produksi (server sendiri)

**1. Siapkan konfigurasi**

```bash
cd docker && cp .env.example .env
```

Isi di `docker/.env`:

| Variabel | Isi |
| :--- | :--- |
| `IMAGE` | Hasil `docker/build.sh` atau dari registry |
| `POSTGRES_PASSWORD` | Kata sandi kuat (database hanya dapat dijangkau dari jaringan compose) |
| `PUBLIC_URL` | Alamat HTTPS publik, mis. `https://pusat.domainanda.com` |
| `KUNCI_ENKRIPSI_SINKRON` | `openssl rand -hex 32`. **Wajib** untuk sinkron desktop dan SMTP; cadangkan di luar server |
| `PORT` | Port di **host** (di dalam container tetap 3000) |
| `PROXY_TERPERCAYA` | `true` bila ada reverse proxy (Caddy/Nginx) di depan |
| `KUNCI_PENERBIT_SERIAL` | Opsional, untuk tombol "Buat serial" |
| `FOLDER_CADANGAN`, `HARI_SIMPAN` | Folder cadangan harian di host (bawaan `docker/cadangan`) dan lama simpan (bawaan 14 hari) |

`DATABASE_URL` tidak diisi: compose mengarahkannya ke container `db`.

**2. Jalankan**

```bash
docker compose -p container-usahaku -f docker-compose.prod.yml up -d
curl localhost:3000/health                     # 200 {"data":{"db":"ok","status":"ok"}} bila sehat (503 bila database tidak terjangkau)
docker compose -p container-usahaku -f docker-compose.prod.yml logs -f app
```

Migrasi database berjalan otomatis saat server mulai.

**3. Buat superadmin pertama**

```bash
printf '%s\n' 'kata-sandi-kuat-anda' | docker compose -p container-usahaku -f docker-compose.prod.yml exec -T app /app/usaha-pusat buat-superadmin admin@domainanda.com
# kata sandi dibaca dari stdin (minimal 8 karakter); jangan simpan di riwayat shell bersama yang lain
```

Masuk di web, lalu: tambah tenant, atur **Pengaturan sistem → Email (SMTP)** bila ingin atur ulang kata sandi lewat email.

**4. HTTPS.** Pasang reverse proxy (mis. Caddy) di depan port 3000 dan isi `PUBLIC_URL` dengan alamat HTTPS; desktop UsahaKu hanya menerima `https://` (kecuali jaringan lokal).

### Cadangan otomatis

Layanan `cadangan` membuat `pg_dump` saat dinyalakan lalu tiap 24 jam ke `FOLDER_CADANGAN` (berkas `usaha-YYYYMMDD-HHMMSS.dump`, waktu UTC, hanya bisa dibaca root), dan menghapus yang lebih tua dari `HARI_SIMPAN` hari. Folder ini ada di host, bukan volume, sehingga `down -v` tidak menghapusnya.

```bash
docker compose -p container-usahaku -f docker-compose.prod.yml logs cadangan   # "cadangan dibuat: …" atau "cadangan GAGAL"
sudo ls -l cadangan/
```

**Salinan di server yang sama bukan cadangan sungguhan:** salin folder ini ke tempat lain secara berkala (mis. `rsync` ke komputer lain atau penyimpanan awan). Cara memulihkan: [docs/operasi.md](../docs/operasi.md).

### Perintah harian

```bash
cd docker
docker compose -p container-usahaku -f docker-compose.prod.yml ps
docker compose -p container-usahaku -f docker-compose.prod.yml restart app
docker compose -p container-usahaku -f docker-compose.prod.yml down      # berhenti; data tetap di volume pgdata
```

### Perbarui versi

1. **Cadangkan database dulu:**
   `docker compose -p container-usahaku -f docker-compose.prod.yml exec -T db pg_dump -U usaha -Fc usaha > cadangan-$(date +%F).dump`
2. Ganti `IMAGE` di `docker/.env` ke versi baru.
3. `docker compose -p container-usahaku -f docker-compose.prod.yml pull && docker compose -p container-usahaku -f docker-compose.prod.yml up -d`
4. Cek `/health` dan log. Migrasi baru ikut berjalan otomatis.

Pulihkan dan pantau: [docs/operasi.md](../docs/operasi.md). Hosting gratis dan pindah server: [docs/deploy.md](../docs/deploy.md).

## Pemecahan masalah

| Gejala | Penyebab dan tindakan |
| :--- | :--- |
| `docker/build.sh` gagal mengunduh `usahaku-protocol` | ssh-agent belum aktif: `eval $(ssh-agent) && ssh-add`, lalu ulangi |
| `isi POSTGRES_PASSWORD di .env` atau `isi IMAGE` | Variabel wajib di `docker/.env` kosong |
| Aplikasi tidak terhubung walau `PORT=3100` | `PORT` hanya port host; di dalam container tetap 3000, jadi akses `http://host:3100` |
| Container `app` terus restart | Lihat `logs app`. Penyebab umum: kata sandi Postgres di `.env` berbeda dari volume lama (`down -v` hanya bila datanya boleh hilang) |
| 503 "belum diaktifkan" di kartu sinkron | `KUNCI_ENKRIPSI_SINKRON` kosong; isi lalu buat ulang container `app` |
| Setelah mengubah `.env`, nilai tidak berubah | `restart` tidak membaca `.env` baru; jalankan `up -d` lagi agar container dibuat ulang |
| Data hilang setelah ganti folder/nama proyek | Volume bernama lain; lihat catatan `-p` di atas |
| Uji `pnpm e2e` bentrok port | Memakai port 3100 dan proyek `uji-usahaku`; hentikan yang lain atau set `PORT=…` |
