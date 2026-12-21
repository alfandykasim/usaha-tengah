# Antrean OCR plat parkir (#175)

> **Status: RANCANGAN.** Kontrak ini belum diimplementasi dan belum disepakati. Jangan dipakai klien sebelum status berubah. Rancangan lengkap: [dokumen/rancangan-ocr-plat.md](../../dokumen/rancangan-ocr-plat.md). Pasangan di UsahaKu: `alfandy/usahaku#306`.

UsahaKu mengizinkan kendaraan masuk parkir tanpa plat. Perangkat mendaftarkan foto kendaraan ke antrean ini; Center membaca plat di latar belakang, lalu perangkat mengambil hasilnya dengan polling. Foto **tidak** dikirim ke Center: perangkat mengunggahnya ke penyimpanan gambar kantor (S3/WebDAV, [media.md](media.md)), dan Center hanya membacanya sementara di memori. Center tidak menyimpan foto.

Auth semua endpoint: Personal Token dan Secret Key seperti `/api/v2/sinkron/*`:

```
Authorization: Bearer <personal_token>
X-Secret-Key: <secret_key>
```

`kantor_id` diambil dari token. Hanya serial `aktif` dan belum kedaluwarsa (selain itu `403 SERIAL_DICABUT` / `SERIAL_KEDALUWARSA`; token salah `401 TOKEN_TIDAK_VALID`). Amplop respons seperti [API-CONTRACT.md](../../API-CONTRACT.md).

| Metode | Path | Keterangan |
| :--- | :--- | :--- |
| GET | `/api/v2/ocr/plat/status` | Fitur aktif atau tidak untuk kantor ini, kuota sisa |
| POST | `/api/v2/ocr/plat/antrean` | Daftarkan pembacaan plat untuk satu karcis (idempoten) |
| GET | `/api/v2/ocr/plat/hasil` | Ambil hasil yang berubah sejak waktu tertentu |

## GET /api/v2/ocr/plat/status

Respons `200`:
```json
{ "data": { "aktif": true, "penyimpanan_diatur": true, "kuota_bulanan": 2000, "terpakai_bulan_ini": 120 } }
```
- `aktif`: tenant dinyalakan superadmin **dan** mesin baca di server diatur. Bila `false`, aplikasi tidak mendaftarkan apa pun dan memakai OCR di perangkat.
- `penyimpanan_diatur`: kantor sudah mengirim pengaturan penyimpanan gambar ([media.md](media.md)).
- `kuota_bulanan`: `null` = tanpa batas.

## POST /api/v2/ocr/plat/antrean

Panggil **setelah** foto berhasil diunggah ke penyimpanan gambar. Permintaan:
```json
{ "karcis_id": "0a1b2c3d-…", "kunci_objek": "parkir/0a1b2c3d-…-masuk-0123456789abcdef.img" }
```
- `karcis_id`: wajib, `[A-Za-z0-9_-]`, maks 80.
- `kunci_objek`: wajib, harus cocok `^parkir/[A-Za-z0-9_-]{1,80}-masuk-[0-9a-f]{16}\.img$` (tata letak objek foto parkir UsahaKu). Hanya foto **masuk**.

Respons:
- `202 { "data": { "status": "antri" } }` pekerjaan baru.
- `200 { "data": { "status": "antri|dibaca|selesai|gagal" } }` karcis ini sudah terdaftar (idempoten; kunci objek yang berbeda untuk karcis yang sama **tidak** menggantikan pekerjaan lama).

Galat:
- `403 OCR_TIDAK_AKTIF`: fitur belum dinyalakan untuk tenant, atau mesin belum diatur.
- `422 PENYIMPANAN_BELUM_DIATUR`: kantor belum mengirim pengaturan penyimpanan gambar.
- `422 DATA_TIDAK_VALID`: `karcis_id` atau `kunci_objek` tidak sesuai bentuk.
- `429 KUOTA_OCR_HABIS`: kuota bulanan habis.
- `429 TERLALU_SERING`: melewati batas laju per kantor.

## GET /api/v2/ocr/plat/hasil

Query: `sejak` (RFC 3339, opsional; kosong = semua yang masih tersimpan), `batas` (1 sampai 200, bawaan 100). Mengembalikan pekerjaan **kantor ini** yang `diperbarui`-nya lebih baru dari `sejak`, urut menaik.

```json
{ "data": { "hasil": [
  { "karcis_id": "0a1b2c3d-…", "status": "selesai", "tebakan": "DM 2351 ER", "keyakinan": 91, "mesin": "nama-mesin-1.2", "diperbarui": "2026-12-21T09:30:12Z" },
  { "karcis_id": "9f8e7d6c-…", "status": "gagal", "tebakan": null, "keyakinan": null, "galat": "PLAT_TIDAK_TERBACA", "diperbarui": "2026-12-21T09:31:40Z" }
], "berikutnya": "2026-12-21T09:31:40Z" } }
```
- `status`: `antri`, `dibaca`, `selesai`, `gagal`. Aplikasi biasanya hanya memakai `selesai` dan `gagal`.
- `galat` (hanya `gagal`): `FOTO_TIDAK_ADA`, `PENYIMPANAN_GALAT`, `MESIN_GALAT`, `PLAT_TIDAK_TERBACA`.
- `berikutnya`: nilai `sejak` untuk panggilan berikutnya.
- Hasil dihapus otomatis setelah masa simpan (bawaan 7 hari); aplikasi harus mengambilnya lebih cepat.
- Tebakan hanyalah **saran**: aplikasi hanya memakainya bila plat karcis masih kosong dan karcis masih di dalam.

## Aturan

- **Foto tidak disimpan di Center.** Pekerja membaca objek dari penyimpanan kantor (kunci akses baca saja), mendekodenya di memori, menjalankan OCR, lalu membuangnya. Hanya hasil teks yang disimpan.
- **Isolasi tenant:** kantor hanya bisa mendaftarkan dan membaca pekerjaannya sendiri.
- **Idempoten:** kunci pekerjaan `(kantor_id, karcis_id)`.
- Awalan `parkir/` hanya dibaca pekerja; tidak pernah disajikan lewat `/laporan/gambar/*`.
