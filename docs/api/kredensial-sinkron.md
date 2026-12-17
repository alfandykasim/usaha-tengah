# Kredensial sinkron desktop (P27, API v2)

Sinkron desktop ini opsional untuk laporan online yang dapat dibuka dari mana saja. Pengguna bisa memakai UsahaKu tanpa akun UsahaCentrall atau kredensial sinkron. Server tetap menyediakan API v1. Pasangan di UsahaKu: alfandy/usahaku#59.

## Penerbitan

1. UsahaCentrall membuat Secret Key acak dan unik dalam transaksi pembuatan usaha. Kunci milik usaha dan tetap sama saat Personal Token diganti. Setelah migrasi tabel, startup mengisi Secret Key secara idempoten untuk usaha lama saat kunci enkripsi tersedia.
2. **Superadmin** memilih usaha dan kantor lalu membuat Personal Token untuk sinkron. Pemilik usaha tidak mengelola kredensial. Token dibatasi untuk satu usaha dan satu kantor. Server menyimpan hash token, menampilkan nilai aslinya hanya saat diterbitkan (bisa dicetak sebagai lembar serah terima), dan menyediakan pencabutan per token. Token yang lupa tidak bisa dilihat lagi: cabut, lalu terbitkan yang baru kapan saja.
3. Superadmin menyerahkan alamat server, Secret Key, dan Personal Token ke UsahaKu desktop. Serial tetap khusus aktivasi dan perpanjangan lisensi aplikasi.

Secret Key harus bisa disalin oleh pemilik yang berwenang. Server menyimpannya terenkripsi dengan AES-256-GCM, menggunakan `KUNCI_ENKRIPSI_SINKRON` dari lingkungan (64 karakter heksadesimal). Gunakan nilai yang sama untuk seluruh instance dan saat pemulihan database. Jangan catat nilai kredensial di log atau audit. Catat penerbitan dan pencabutan token tanpa nilai rahasianya.

## Permintaan API

Semua endpoint di bawah memakai HTTPS dan dua header:

```http
Authorization: Bearer <personal-token>
X-Secret-Key: <secret-key-usaha>
```

## Satu database per kantor

Desktop wajib menyertakan `X-Sumber-Id` (16–128 karakter ASCII; nilai buram yang diturunkan dari ID database lokal dan rahasia instalasi di penyimpanan rahasia OS, sehingga salinan database di mesin lain menghasilkan nilai berbeda) dan opsional `X-Nama-Mesin`. Sambungan pertama yang berhasil mengikat kantor ke hash sumber itu. Sumber lain ditolak `409 KANTOR_SUDAH_TERIKAT` walau kredensial benar. Tanpa header, `422 SUMBER_TIDAK_VALID`. Mengganti token tidak mengubah ikatan; hanya Superadmin yang bisa melepasnya (komputer rusak atau diganti). Putus dari desktop tidak melepas ikatan.

Server mencocokkan kedua kredensial untuk usaha yang sama dan menetapkan kantor dari token. Usaha tidak aktif, token dicabut, atau pasangan salah menghasilkan `401 TOKEN_TIDAK_VALID`. Respons tidak mengungkap kredensial mana yang salah. Batas 600 permintaan per menit per IP berlaku untuk ketiga endpoint; melebihi batas menghasilkan `429 TERLALU_BANYAK_PERMINTAAN`.

| Metode | Path | Keterangan |
| --- | --- | --- |
| POST | `/api/v2/sinkron/hubungkan` | Validasi kredensial dan baca identitas usaha dan kantor. Badan `{}`. |
| POST | `/api/v2/sinkron/push` | Format data, batas batch, versi skema, dan respons sama dengan [sinkron v1](sinkron.md). Autentikasi memakai kedua header di atas dan menyertakan `X-Skema-Versi`. Aplikasi wajib mengecualikan entri `shared_settings/license_serial` dari batch. Jika entri itu dikirim, server mengembalikan `422 SERIAL_DILARANG_DIKIRIM`. |
| GET | `/api/v2/sinkron/status` | Format respons sama dengan v1, untuk kantor yang terikat pada token, ditambah `token_berakhir` (RFC 3339 UTC, mis. `"2027-12-17T01:00:00Z"`; `null` bila token tanpa batas). Aditif: klien lama mengabaikannya. Desktop memakainya untuk memperingatkan kasir sebelum token habis (ADR 0001, alfandy/usahaku#137). |

Respons hubungkan (`200`) juga berfungsi sebagai **ping**: `kantor.aktif` memberi tahu desktop apakah kantor ini boleh mengirim data. Kantor nonaktif tetap bisa memanggil `hubungkan` dan `status` (jawaban `200`, `aktif: false`), tetapi `push` ditolak `403 KANTOR_NONAKTIF`. Aplikasi desktop yang mendapat `aktif: false` (atau `403 KANTOR_NONAKTIF`) berhenti mengirim ke pusat tanpa mengganggu kasir; pemakaian lokal berjalan seperti biasa.

```json
{
  "data": {
    "tenant": { "id": "uuid", "nama": "Warung Maju" },
    "kantor": { "id": "uuid", "nama": "Cabang Pusat", "aktif": true }
  }
}
```

Desktop menyimpan kedua kredensial di penyimpanan rahasia sistem operasi. Tombol **Putuskan** menghapus kredensial dari perangkat. Pencabutan Personal Token dilakukan di UsahaCentrall dan berlaku untuk semua perangkat yang memasang token tersebut.

Uji implementasi server harus mencakup kunci otomatis untuk usaha baru, migrasi usaha lama, token yang berbeda kantor, pasangan lintas usaha, pencabutan, dan sinkron yang berjalan tanpa serial.

## Pengelolaan di web

Superadmin membuka **Admin → Tenant & serial → Detail** pada tenant, bagian **Sinkron laporan UsahaKu**. Tombol **Unduh panduan PDF** membuka jendela cetak berisi lembar serah terima dan langkah di desktop (simpan sebagai PDF). Rute memakai cookie sesi Superadmin asli; pemilik, manajer, dan sesi impersonate ditolak (`403`). Semua aksi tercatat di audit (`sinkron.kantor_buat`, `sinkron.token_buat`, `sinkron.token_cabut`, `sinkron.ikatan_lepas`) tanpa nilai rahasia.

| Metode | Path | Permintaan dan respons |
| --- | --- | --- |
| GET | `/api/v1/admin/tenant/{tenant}/sinkron` | `data.kantor` berisi `{id,nama,ikatan}` (`ikatan` null atau `{mesin,terhubung_pada,terakhir_pada}`), `data.token` berisi token yang belum dicabut, tiap token memuat `berakhir` (null untuk token lama). |
| POST | `/api/v1/admin/tenant/{tenant}/sinkron/kantor` | `{nama}` → `201`, `data: {id,nama}`. Nama kantor **unik per tenant** (tanpa membedakan huruf besar/kecil dan spasi pinggir); ganda → `409 NAMA_KANTOR_SUDAH_ADA`. Aktivasi perangkat v1 dengan nama yang sudah ada otomatis diberi nomor ("Pusat (2)"). |
| GET | `/api/v1/admin/tenant/{tenant}/sinkron/secret-key` | `200`, `data: {secret_key}`; `Cache-Control: no-store`. |
| POST | `/api/v1/admin/tenant/{tenant}/sinkron/secret-key` | Buat ulang Secret Key → `200`, `data: {secret_key}`; `Cache-Control: no-store`. Desktop yang memakai kunci lama ditolak `401` sampai diisi kunci baru. Ikatan tidak berubah. Audit `sinkron.secret_ulang`. |
| POST | `/api/v1/admin/tenant/{tenant}/sinkron/token` | `{nama,kantor_id,berlaku_hari?}` → `201`, `data: {id,personal_token}`; `Cache-Control: no-store`. `berlaku_hari` 1–3650 (bawaan 365), di luar rentang `422`. Token yang lewat batas ditolak `401 TOKEN_TIDAK_VALID` seperti token dicabut; token lama (sebelum P35) tetap tanpa batas. |
| DELETE | `/api/v1/admin/tenant/{tenant}/sinkron/token/{id}` | `200`, `data: {dicabut:true}`. |
| PUT | `/api/v1/admin/tenant/{tenant}/sinkron/kantor/{kantor}` | `{aktif}` → `200`, `data: {aktif}`; `404` bila kantor bukan milik tenant. Kantor nonaktif **tidak menerima sinkron**: v1 dan v2 menjawab `403 KANTOR_NONAKTIF`; data lama tetap tersimpan dan terbaca di laporan. Audit `sinkron.kantor_aktif` / `sinkron.kantor_nonaktif`. |
| DELETE | `/api/v1/admin/tenant/{tenant}/sinkron/kantor/{kantor}/ikatan` | `200`, `data: {dilepas:true}`; `404` bila tidak terikat. |

Tanpa kunci enkripsi, fitur ini mengembalikan `503 SINKRON_BELUM_DIAKTIFKAN`. Rute `/api/v1/tenant/sinkron/*` untuk pemilik dihapus (belum dirilis). API v1 untuk lisensi, aktivasi, dan sinkron perangkat masih bisa digunakan.
