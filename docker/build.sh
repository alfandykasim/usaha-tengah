#!/usr/bin/env bash
# Membangun image produksi UsahaCentrall dan memeriksanya.
#   docker/build.sh [tag]        (bawaan: usaha-pusat:production)
# Butuh Docker BuildKit dan ssh-agent aktif dengan akses ke repo UsahaKu (usahaku-protocol ada di repo privat).
set -euo pipefail
cd "$(dirname "$0")/.."
TAG="${1:-usaha-pusat:production}"

ssh-add -l >/dev/null 2>&1 || { echo "ssh-agent tidak aktif atau tanpa kunci: jalankan 'ssh-add' dulu." >&2; exit 1; }

echo "==> Membangun $TAG"
DOCKER_BUILDKIT=1 docker build --ssh default -f docker/Dockerfile -t "$TAG" .

echo "==> Memeriksa isi image (tanpa mount apa pun)"
docker run --rm --entrypoint sh "$TAG" -c '
  set -e
  test -x /app/usaha-pusat                     || { echo "biner tidak ada"; exit 1; }
  test -f /app/web/index.html                  || { echo "hasil build web tidak ada"; exit 1; }
  ls /app/web/assets/*.js >/dev/null           || { echo "aset web tidak ada"; exit 1; }
  test ! -e /app/.env && test ! -e /.env       || { echo ".env ikut masuk image"; exit 1; }
  test ! -e /app/web/node_modules              || { echo "node_modules ikut masuk image"; exit 1; }
  echo "isi image OK"'

echo "==> Memeriksa hak: proses harus turun ke pengguna biasa dan bisa menulis ke volume milik root"
# tmpfs milik root mode 755 meniru volume Fly.io: tanpa chown di entrypoint, pengguna biasa tidak bisa menulis.
docker run --rm --tmpfs /data/konfigurasi:mode=755 "$TAG" sh -c '
  test "$(id -u)" != 0 || { echo "berjalan sebagai root"; exit 1; }
  touch /data/konfigurasi/uji || { echo "volume tidak bisa ditulis"; exit 1; }
  echo "hak OK (pengguna: $(id -un))"'

echo "==> Selesai: $TAG ($(docker image inspect "$TAG" --format '{{.Size}}' | awk '{printf "%.0f MB", $1/1048576}'))"
echo "Jalankan: cd docker && docker compose -p container-usahaku -f docker-compose.prod.yml up -d  (IMAGE=$TAG di docker/.env)"
