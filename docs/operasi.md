# Operasi: cadangan dan pemantauan (P11)

## Cadangan database
```bash
DATABASE_URL=postgresql://... scripts/backup.sh /var/cadangan   # simpan 14 hari (HARI_SIMPAN)
```
Jadwalkan harian dengan cron, mis. `0 2 * * * cd /opt/usaha && DATABASE_URL=... scripts/backup.sh /var/cadangan`.

- Server sendiri dengan compose produksi: layanan `cadangan` sudah membuat cadangan **harian otomatis** ke `docker/cadangan/` (atur `FOLDER_CADANGAN`, `HARI_SIMPAN` di `docker/.env`; lihat [docker/README.md](../docker/README.md#cadangan-otomatis)). Cadangan manual kapan saja: `docker compose -p container-usahaku -f docker/docker-compose.prod.yml exec -T db pg_dump -U usaha -Fc usaha > cadangan.dump`.
- Fly.io / Render / Neon / Supabase (database terkelola): jalankan `scripts/backup.sh` terjadwal dari komputer lain (cron) dengan `DATABASE_URL` eksternal, selain cadangan bawaan layanannya.
- **Salinan di server yang sama bukan cadangan sungguhan.** Salin folder cadangan ke tempat lain (disk luar, penyimpanan awan) secara berkala.
- Neon/Supabase: tetap buat cadangan sendiri; fitur bawaan paket gratis terbatas.

- **Dari web:** superadmin → **Sistem & log** → **Unduh cadangan database** (berkas `pg_dump` format custom; image produksi sudah berisi `pg_dump` 17). Cara termudah untuk Fly/Render.

## Pulihkan
```bash
pg_restore -d "$DATABASE_URL" --clean --if-exists usaha-YYYYMMDD-HHMMSS.dump
# atau tanpa terminal: menu Sistem & log → Pulihkan dari cadangan (superadmin)
```
**Latih pemulihan ke database kosong sebelum butuh.** Setelah pulih, jalankan server dan cek `GET /health`.

## Pemantauan
- **Hidup/mati:** pantau `GET /health` dari luar (UptimeRobot, Better Stack, atau cron `curl -fsS`). `200` = sehat; `503` = database tidak terjangkau. Pemantau berkala juga mencegah hosting gratis tidur.
- **Dari web:** superadmin → **Sistem & log**: versi, lama menyala, memori, ukuran database, jumlah galat 24 jam, dan log (galat/peringatan tersimpan 30 hari di database; log terbaru sejak server menyala). Tanpa terminal.
- **Log:** server menulis ke stdout; tingkat diatur `RUST_LOG` (`info` bawaan). `docker compose -p container-usahaku -f docker/docker-compose.prod.yml logs -f app`.
- **Disk database:** pantau ukuran (`SELECT pg_size_pretty(pg_database_size('usaha'))`); batas gratis Neon sekitar 1 GB.
- Pelacak galat (mis. Sentry) belum dipasang; tambahkan bila pelanggan sudah banyak.
