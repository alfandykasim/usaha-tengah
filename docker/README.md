# Docker UsahaCentrall

Semua konfigurasi Docker ada di folder ini. Konteks build selalu **root repo** (`context: ..`).

| File | Fungsi |
| :--- | :--- |
| `Dockerfile` | Image produksi: web (Vite) → server (Rust) → runtime `debian:stable-slim` non-root |
| `Dockerfile.dockerignore` | Daftar izin context build (hanya `web`, `server`, `migrations`, Cargo) |
| `build.sh` | Membangun image lalu memeriksa isinya |
| `docker-compose.yml` | Pengembangan: build lokal + Postgres |
| `docker-compose.prod.yml` | Produksi/server sendiri: image jadi + Postgres |
| `.env.example` | Variabel untuk compose produksi (salin ke `docker/.env`, jangan di-commit) |

Semua perintah compose memakai `-p container-usahaku` (nama proyek tetap): container, jaringan, dan volume bernama `container-usahaku-…` (mis. volume `container-usahaku_pgdata`), apa pun nama foldernya. **Bila sebelumnya sudah menjalankan compose tanpa `-p`, volume datanya bernama lain** (`<nama-folder>_pgdata`): cadangkan dengan `pg_dump` dan pulihkan ke proyek baru, atau pakai `-p` lama, supaya data tidak "hilang".

## Membangun image
```bash
ssh-add                          # kunci dengan akses ke repo UsahaKu (usahaku-protocol privat)
docker/build.sh                  # → usaha-pusat:production
docker/build.sh registry.gitlab.com/alfandy/usaha-tengah:v1 && docker push registry.gitlab.com/alfandy/usaha-tengah:v1
```
Skrip memeriksa isi image tanpa mount: biner dan aset web ada, tidak ada `.env` atau `node_modules`, tidak berjalan sebagai root.

## Pengembangan
```bash
cp .env.example .env             # di root repo
docker compose -p container-usahaku -f docker/docker-compose.yml up --build
```

## Produksi (server sendiri)
```bash
cd docker && cp .env.example .env    # isi IMAGE, POSTGRES_PASSWORD, PUBLIC_URL, KUNCI_ENKRIPSI_SINKRON
docker compose -p container-usahaku -f docker-compose.prod.yml up -d
curl localhost:3000/health
docker compose -p container-usahaku -f docker-compose.prod.yml logs -f app
docker compose -p container-usahaku -f docker-compose.prod.yml down            # berhenti; data tetap di volume pgdata
```
Data database ada di volume `pgdata` (tidak ikut image). Pembaruan: ganti `IMAGE` lalu `pull` dan `up -d`; cadangkan database dulu (lihat `docs/operasi.md`). Panduan hosting dan pindah server: `docs/deploy.md`.
