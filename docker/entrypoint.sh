#!/bin/sh
# Volume (mis. di Fly.io) dipasang milik root; perbaiki kepemilikannya lalu jalankan server sebagai pengguna biasa `usaha`.
# Bila sudah berjalan sebagai bukan root (mis. `docker run --user`), langsung jalankan.
if [ "$(id -u)" = "0" ]; then
  chown usaha "${KONFIGURASI_DIR:-/data/konfigurasi}" "${PEMBARUAN_DIR:-/data/pembaruan}" 2>/dev/null
  exec setpriv --reuid=usaha --regid=usaha --init-groups "$@"
fi
exec "$@"
