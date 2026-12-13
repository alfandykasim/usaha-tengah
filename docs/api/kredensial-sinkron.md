# Kredensial sinkron desktop (P27, API v2)

Sinkron desktop ini opsional untuk laporan online yang dapat dibuka dari mana saja. Pengguna bisa memakai UsahaKu tanpa akun UsahaCentrall atau kredensial sinkron. Server tetap menyediakan API v1. Pasangan di UsahaKu: alfandy/usahaku#59.

## Penerbitan

1. UsahaCentrall membuat Secret Key acak dan unik dalam transaksi pembuatan usaha. Kunci milik usaha dan tetap sama saat Personal Token diganti. Setelah migrasi tabel, startup mengisi Secret Key secara idempoten untuk usaha lama saat kunci enkripsi tersedia.
2. Pemilik yang sudah masuk ke UsahaCentrall memilih kantor lalu membuat Personal Token untuk sinkron. Token dibatasi untuk satu usaha dan satu kantor. Server menyimpan hash token, menampilkan nilai aslinya saat diterbitkan, dan menyediakan pencabutan per token.
3. Pemilik menyalin alamat server, Secret Key, dan Personal Token ke UsahaKu desktop. Serial tetap khusus aktivasi dan perpanjangan lisensi aplikasi.

Secret Key harus bisa disalin oleh pemilik yang berwenang. Server menyimpannya terenkripsi dengan AES-256-GCM, menggunakan `KUNCI_ENKRIPSI_SINKRON` dari lingkungan (64 karakter heksadesimal). Gunakan nilai yang sama untuk seluruh instance dan saat pemulihan database. Jangan catat nilai kredensial di log atau audit. Catat penerbitan dan pencabutan token tanpa nilai rahasianya.

## Permintaan API

Semua endpoint di bawah memakai HTTPS dan dua header:

```http
Authorization: Bearer <personal-token>
X-Secret-Key: <secret-key-usaha>
```

Server mencocokkan kedua kredensial untuk usaha yang sama dan menetapkan kantor dari token. Usaha tidak aktif, token dicabut, atau pasangan salah menghasilkan `401 TOKEN_TIDAK_VALID`. Respons tidak mengungkap kredensial mana yang salah. Batas 600 permintaan per menit per IP berlaku untuk ketiga endpoint; melebihi batas menghasilkan `429 TERLALU_BANYAK_PERMINTAAN`.

| Metode | Path | Keterangan |
| --- | --- | --- |
| POST | `/api/v2/sinkron/hubungkan` | Validasi kredensial dan baca identitas usaha dan kantor. Badan `{}`. |
| POST | `/api/v2/sinkron/push` | Format data, batas batch, versi skema, dan respons sama dengan [sinkron v1](sinkron.md). Autentikasi memakai kedua header di atas dan menyertakan `X-Skema-Versi`. Aplikasi wajib mengecualikan entri `shared_settings/license_serial` dari batch. Jika entri itu dikirim, server mengembalikan `422 SERIAL_DILARANG_DIKIRIM`. |
| GET | `/api/v2/sinkron/status` | Format respons sama dengan v1, untuk kantor yang terikat pada token. |

Respons hubungkan (`200`):

```json
{
  "data": {
    "tenant": { "id": "uuid", "nama": "Warung Maju" },
    "kantor": { "id": "uuid", "nama": "Cabang Pusat" }
  }
}
```

Desktop menyimpan kedua kredensial di penyimpanan rahasia sistem operasi. Tombol **Putuskan** menghapus kredensial dari perangkat. Pencabutan Personal Token dilakukan di UsahaCentrall dan berlaku untuk semua perangkat yang memasang token tersebut.

Uji implementasi server harus mencakup kunci otomatis untuk usaha baru, migrasi usaha lama, token yang berbeda kantor, pasangan lintas usaha, pencabutan, dan sinkron yang berjalan tanpa serial.

## Pengelolaan di web

Pemilik membuka **Pengaturan usaha → Kelola sambungan**. Rute memakai cookie sesi pemilik asli dan hanya mengakses usaha yang terkait dengan sesi. Manajer dan sesi impersonate ditolak.

| Metode | Path | Permintaan dan respons |
| --- | --- | --- |
| GET | `/api/v1/tenant/sinkron` | `data.kantor` berisi daftar `{id,nama}`, `data.token` berisi metadata token aktif dan nama kantor. |
| POST | `/api/v1/tenant/sinkron/kantor` | `{nama}` → `201`, `data: {id,nama}`. |
| GET | `/api/v1/tenant/sinkron/secret-key` | `200`, `data: {secret_key}`; `Cache-Control: no-store`. |
| POST | `/api/v1/tenant/sinkron/token` | `{nama,kantor_id}` → `201`, `data: {id,personal_token}`; `Cache-Control: no-store`. |
| DELETE | `/api/v1/tenant/sinkron/token/{id}` | `200`, `data: {dicabut:true}`. |

Tanpa kunci enkripsi, fitur baru mengembalikan `503 SINKRON_BELUM_DIAKTIFKAN`. Pencabutan via sesi pemilik tetap tersedia. API v1 untuk lisensi, aktivasi, dan sinkron perangkat masih bisa digunakan.
