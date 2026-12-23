# Foto produk dari penyimpanan kantor (#160)

Desktop UsahaKu menyinkronkan gambar lewat penyimpanan pilihan pemilik (S3 atau kompatibel, WebDAV, atau folder bersama; `usahaku#232`), **bukan** lewat Center. Center tidak menerima, menyalin, atau menyimpan gambar: ia hanya **membaca** objek yang sudah ada di penyimpanan itu agar web bisa menampilkan thumbnail. Aturan sinkron tetap: kolom gambar dilarang di `POST /sinkron/push` (`KOLOM_GAMBAR_DILARANG`).

Pasangan di UsahaKu: Issue yang mengirim pengaturan penyimpanan ke endpoint di bawah.

## Tata letak objek (ditetapkan desktop)
- `[<prefix>/]produk/indeks.json` → `{ "<id produk>": "<sidik 16 heksadesimal>" }`.
- `[<prefix>/]produk/<id>-<sidik>.img` → teks data URL (`data:image/png;base64,…`), maks 200 KB di desktop; Center menerima sampai 400 KB.
- Hanya awalan `produk/` yang dibaca Center. Foto KTP, bukti, cucian, dan logo tidak pernah disajikan.

## PUT /api/v2/sinkron/penyimpanan
Auth: Personal Token dan Secret Key seperti `/sinkron/push` (perangkat kantor). Mengirim atau mengganti pengaturan penyimpanan **kantor itu**; `kind` kosong menghapusnya.

```json
{ "kind": "s3", "endpoint": "https://<akun>.r2.cloudflarestorage.com", "region": "auto", "bucket": "foto",
  "access_key": "…", "secret_key": "…", "path_style": true, "prefix": "toko-a" }
```
```json
{ "kind": "webdav", "url": "https://dav.contoh.id/usahaku", "user": "…", "password": "…", "prefix": "toko-a" }
```
- Bidang sama dengan `MediaConfig` di UsahaKu. **Pakai kunci akses khusus baca**: Center hanya membaca; kunci bertulis tidak diperlukan.
- Disimpan terenkripsi (AES-256-GCM, `KUNCI_ENKRIPSI_SINKRON`, terikat ke id kantor); tidak pernah dikembalikan oleh API mana pun.
- Respons `200 { data: { tersimpan: true|false } }`.
- Galat: `422 PENYIMPANAN_TIDAK_DIDUKUNG` (`kind: "folder"` atau jenis lain; folder lokal tidak bisa dibaca server), `422 DATA_TIDAK_VALID` (isian wajib kosong), `422 ALAMAT_PENYIMPANAN_DITOLAK` (bukan `https`, memuat nama pengguna di URL, atau mengarah ke alamat jaringan dalam/loopback/link-local/CGNAT; mencegah Center dipakai menjangkau jaringan internal), `503 SINKRON_BELUM_DIAKTIFKAN` (server tanpa `KUNCI_ENKRIPSI_SINKRON`).

## GET /api/v1/laporan/gambar/parkir/{id}?kantor_id=
Sama dengan foto produk, tetapi membaca `[<prefix>/]parkir/indeks.json` dan `parkir/<id>-<sidik>.img`. `id` = `<id karcis>-<masuk|keluar>`. Penanda hapus (`~tanggal~sidik`) di indeks dijawab `404 GAMBAR_TIDAK_ADA`. Foto kendaraan berumur pendek (dihapus desktop setelah masa simpan).

## GET /api/v1/laporan/gambar/produk/{id}?kantor_id=
Auth: sesi web (pemilik/manajer; superadmin via impersonate); `kantor_id` wajib dan harus milik usaha sesi. Mengembalikan byte gambar dengan `Content-Type` `image/png|jpeg|webp|gif` (SVG ditolak), `ETag` = sidik, `Cache-Control: private, max-age=300`, `X-Content-Type-Options: nosniff`. `If-None-Match` cocok → `304` tanpa membaca objek.
- `404 GAMBAR_TIDAK_ADA`: kantor tanpa penyimpanan, barang tanpa foto, id tidak aman (hanya `[A-Za-z0-9_-]`, maks 80), sidik rusak, atau isi objek bukan gambar.
- `502 PENYIMPANAN_GALAT`: penyimpanan tidak terjangkau, kunci ditolak, atau objek melebihi batas. Pesan tidak memuat alamat atau kredensial.
- Pembaca: S3 (AWS Signature V4, gaya path atau virtual-host) dan WebDAV (Basic). Tanpa pengalihan (redirect), batas waktu 10 detik, IP tujuan diperiksa lalu dikunci selama permintaan.
