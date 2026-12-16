#!/usr/bin/env bash
# Uji end-to-end di browser terhadap image produksi: membangun image (docker/build.sh), menjalankan compose produksi
# sementara (proyek `uji-usahaku`, port 3100, database kosong), membuat superadmin uji, menjalankan web/e2e/uji.mjs,
# lalu membersihkan semuanya (container, volume, file env sementara).
#   scripts/uji-e2e.sh            membangun image dulu
#   SKIP_BUILD=1 scripts/uji-e2e.sh   memakai image usaha-pusat:production yang sudah ada
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$(pwd) # jalur absolut: skrip berpindah ke web/ di akhir, sedangkan pembersihan (trap) berjalan dari sana
PORT=${PORT:-3100}
PROYEK=uji-usahaku
# File sementara (dihapus saat selesai) agar docker/.env milik Anda tidak tersentuh: salinan compose yang membaca docker/.env.uji.
COMPOSE=(docker compose -p "$PROYEK" --env-file "$ROOT/docker/.env.uji" -f "$ROOT/docker/docker-compose.uji.yml")
bersihkan() { "${COMPOSE[@]}" down -v >/dev/null 2>&1 || true; rm -f "$ROOT/docker/.env.uji" "$ROOT/docker/docker-compose.uji.yml"; }
trap bersihkan EXIT

[ -n "${SKIP_BUILD:-}" ] || docker/build.sh usaha-pusat:production

sed 's#env_file: .env#env_file: .env.uji#' docker/docker-compose.prod.yml > docker/docker-compose.uji.yml
cat > docker/.env.uji <<EOF
IMAGE=usaha-pusat:production
POSTGRES_PASSWORD=uji-$(head -c8 /dev/urandom | od -An -tx1 | tr -d ' \n')
PORT=$PORT
PUBLIC_URL=http://localhost:$PORT
KUNCI_ENKRIPSI_SINKRON=$(printf '0%.0s' $(seq 64))
EOF
"${COMPOSE[@]}" down -v >/dev/null 2>&1 || true   # sisa uji sebelumnya (volume lama punya kata sandi lain)
"${COMPOSE[@]}" up -d app db   # tanpa layanan cadangan
for _ in $(seq 40); do curl -sf "localhost:$PORT/health" >/dev/null && break; sleep 2; done
curl -sf "localhost:$PORT/health" >/dev/null || { echo "server tidak sehat" >&2; "${COMPOSE[@]}" logs app | tail -20; exit 1; }
echo "SandiUji12345" | "${COMPOSE[@]}" exec -T app /app/usaha-pusat buat-superadmin uji@pusat.id >/dev/null

cd web
pnpm exec playwright install chromium >/dev/null 2>&1 || true
BASE="http://localhost:$PORT" SUPER_EMAIL=uji@pusat.id SUPER_SANDI=SandiUji12345 node e2e/uji.mjs
