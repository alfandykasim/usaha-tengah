#!/usr/bin/env bash
# Cadangan database: pg_dump format custom + hapus yang lebih tua dari HARI_SIMPAN (bawaan 14).
# Pakai: DATABASE_URL=... scripts/backup.sh [folder-tujuan]
# Pulihkan: lihat docs/operasi.md.
set -euo pipefail
: "${DATABASE_URL:?isi DATABASE_URL}"
tujuan="${1:-./cadangan}"
mkdir -p "$tujuan"
berkas="$tujuan/usaha-$(date +%Y%m%d-%H%M%S).dump"
pg_dump "$DATABASE_URL" -Fc -f "$berkas"
# shortcut: retensi berdasarkan umur berkas, belum ada salinan di luar server; kirim folder ini ke penyimpanan lain.
find "$tujuan" -name 'usaha-*.dump' -mtime +"${HARI_SIMPAN:-14}" -delete
echo "$berkas"
