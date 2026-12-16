# Landing page (P16, P17)

Internal (web ↔ server); UsahaKu tidak memakainya. Isi halaman depan publik bisa diatur superadmin tanpa deploy ulang.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/landing` | **Publik** (tanpa sesi) | Isi landing yang tersimpan. `P17` |
| PUT | `/admin/landing` | superadmin | Ganti seluruh isi landing. Dicatat di audit log (`landing.ubah`). `P17` |

## Bentuk isi

Semua dibungkus `{"data": …}`. Semua bidang boleh kosong; **kosong berarti web memakai teks bawaan** (judul, subjudul, fitur, langkah) atau **menyembunyikan bagian itu** (paket, faq, kontak, footer). Server tidak mengisi nilai bawaan. Teks bawaan yang menyebut nama produk memakai nama aplikasi dari `GET /aplikasi`.

```json
{ "judul": "", "subjudul": "",
  "fitur": [ { "judul": "", "isi": "" } ],
  "langkah": [ "" ],
  "paket": [ { "nama": "Dasar", "harga": "Rp 150.000", "periode": "per tahun", "fitur": [ "" ], "sorot": false } ],
  "faq": [ { "tanya": "", "jawab": "" } ],
  "whatsapp": "6281234567890", "email": "halo@contoh.id", "footer": "" }
```

- `harga` adalah **teks bebas** (mis. `Rp 150.000`, `Hubungi kami`): server tidak menghitung dan tidak memeriksa angka.
- `whatsapp`: hanya angka dengan kode negara, tanpa `+` (8–15 digit), atau kosong. `email`: memuat `@`, atau kosong.
- `PUT` mengganti semuanya (bukan tambal): kirim isi lengkap. Bidang tak dikenal ditolak.

## Batas (melebihi → `422` `DATA_TIDAK_VALID`)

`judul` 120, `subjudul` 300, `footer` 200, `email` 120 karakter. `fitur` ≤ 12 (judul 80, isi 300), `langkah` ≤ 8 (120), `paket` ≤ 6 (nama/harga/periode 40, `fitur` ≤ 12 baris @ 120), `faq` ≤ 20 (tanya 150, jawab 600). Teks tidak berupa HTML: web menampilkannya sebagai teks biasa.

## Galat

Badan rusak atau bidang tak dikenal → `400` `PERMINTAAN_SALAH`; bukan superadmin → `403` `DILARANG`; tanpa sesi → `401`. `GET /landing` tidak pernah memerlukan sesi dan tidak memuat data tenant.
