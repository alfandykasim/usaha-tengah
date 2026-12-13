# Kredensial sinkron desktop (rancangan API v2)

Status: kontrak untuk implementasi. Server saat ini masih menyediakan API v1. Sinkron ini opsional untuk laporan online yang dibuka dari mana saja. Pengguna bisa memakai UsahaKu tanpa akun UsahaCentrall atau kredensial sinkron.

## Penerbitan

1. UsahaCentrall membuat Secret Key acak dan unik dalam transaksi pembuatan usaha. Kunci milik usaha dan tetap sama saat Personal Token diganti. Usaha yang sudah ada mendapat kunci melalui migrasi.
2. Pemilik yang sudah masuk ke UsahaCentrall memilih kantor lalu membuat Personal Token untuk sinkron. Token dibatasi untuk satu usaha dan satu kantor. Server menyimpan hash token, menampilkan nilai aslinya saat diterbitkan, dan menyediakan pencabutan per token.
3. Pemilik menyalin alamat server, Secret Key, dan Personal Token ke UsahaKu desktop. Serial tetap khusus aktivasi dan perpanjangan lisensi aplikasi.

Secret Key harus bisa disalin oleh pemilik yang berwenang. Simpan terenkripsi di server, dengan kunci enkripsi di luar database. Jangan catat nilai kredensial di log atau audit. Catat penerbitan dan pencabutan token tanpa nilai rahasianya.

## Permintaan API

Semua endpoint di bawah memakai HTTPS dan dua header:

```http
Authorization: Bearer <personal-token>
X-Secret-Key: <secret-key-usaha>
```

Server mencocokkan kedua kredensial untuk usaha yang sama dan menetapkan kantor dari token. Usaha tidak aktif, token dicabut, atau pasangan salah menghasilkan `401 TOKEN_TIDAK_VALID`. Respons tidak mengungkap kredensial mana yang salah. Terapkan pembatasan laju dan cegah perpindahan akses antarusaha.

| Metode | Path | Keterangan |
| --- | --- | --- |
| POST | `/api/v2/sinkron/hubungkan` | Validasi kredensial dan baca identitas usaha dan kantor. Badan `{}`. |
| POST | `/api/v2/sinkron/push` | Format data, batas batch, versi skema, dan respons sama dengan [sinkron v1](sinkron.md). Autentikasi memakai kedua header di atas. Entri `license_serial` tidak ikut dikirim. |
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
