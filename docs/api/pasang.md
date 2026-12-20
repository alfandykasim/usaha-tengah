# Pemasang pertama kali (#165)

Mode khusus saat server dijalankan **tanpa database**. Bukan bagian API `/api/v1`: hanya ada selama pemasangan, di port yang sama dengan server.

## Kapan aktif
Urutan pencarian alamat database saat server mulai:
1. `DATABASE_URL` (tidak kosong).
2. `KONFIGURASI_DIR/konfigurasi.json` (`{"database_url": "…"}`, ditulis pemasang; bawaan `./data`, di Docker `/data/konfigurasi`).
3. Tidak ada → mode pemasang. Perintah CLI (`buat-superadmin`, `reset-2fa`, `seed-dev`) tidak membuka pemasang; mereka gagal bila alamat tidak ada.

Selesai memasang, server melanjutkan ke mode normal **di proses yang sama** (tanpa restart); mulai berikutnya alamat dibaca dari berkas.

## Keamanan
- Semua `POST` wajib `token`: nilai `TOKEN_PASANG` (min. 8 karakter) atau token acak 32 heks yang dicetak di stderr dan log saat mulai. Dibandingkan dengan waktu konstan.
- 10 token salah → semua permintaan `429 TERKUNCI` sampai server dijalankan ulang.
- Berkas konfigurasi berizin `0600`. Alamat database tidak pernah dikembalikan oleh endpoint mana pun, dan pesan galat tidak memuatnya.

## Endpoint
| Metode | Jalur | Isi |
| :--- | :--- | :--- |
| GET | `/` (dan semua GET lain) | Halaman instalasi (HTML tunggal). |
| GET | `/health` | `200 {"data":{"status":"pasang"}}` (bukan `db: ok`; dipakai halaman untuk menunggu mode normal). |
| POST | `/pasang/uji` | Menguji koneksi. `200 {"data":{"tersambung":true,"ada_superadmin":bool}}`. |
| POST | `/pasang/simpan` | Migrasi, membuat superadmin (bila belum ada), menyimpan konfigurasi. `200 {"data":{"selesai":true}}`. |

Body JSON kedua POST: `{ "token", "jenis": "supabase"|"postgres", "url": "postgresql://…", "ssl": false, "email", "sandi" }` (`email` dan `sandi` hanya untuk `/pasang/simpan`; diabaikan bila database sudah punya superadmin).

- `jenis: "supabase"` mewajibkan TLS dan menolak port `6543` (Transaction pooler; SQLx memakai prepared statement). Pakai Direct connection atau Session pooler (port 5432).
- `ssl: true` (atau Supabase) menambahkan `sslmode=require` bila belum ada.
- Galat: `403 TOKEN_SALAH`, `429 TERKUNCI`, `422 ALAMAT_TIDAK_VALID` / `KONEKSI_GAGAL` / `AKUN_TIDAK_VALID`, `500 MIGRASI_GAGAL` / `AKUN_GAGAL` / `SIMPAN_GAGAL`.
