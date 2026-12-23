# Sinkron data (P6)

Dokumen ini menjelaskan API v1. Alur desktop untuk laporan online memakai [Secret Key dan Personal Token](kredensial-sinkron.md).

Pasangan di UsahaKu: `M20`. Arah awal: **kantor → pusat (satu arah)**.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| POST | `/sinkron/push` | Perangkat | Mengirim sekumpulan baris berubah dari satu tabel. Idempoten. `P6` |
| GET | `/sinkron/status` | Perangkat | Waktu sinkron terakhir dan jumlah baris per tabel untuk kantor ini. `P6` |

## POST /sinkron/push

Permintaan (maks 500 baris per permintaan, boleh gzip):
```json
{
  "batch_id": "uuid-unik-per-kiriman",
  "tabel": "transactions",
  "baris": [
    { "id": "123", "updated_at": "2026-12-13T08:30:00Z", "dihapus": false,
      "data": { "...": "seluruh kolom baris, kecuali kolom gambar" } }
  ]
}
```
Respons `200`:
```json
{ "data": { "diterima": 480, "dilewati": 20, "ditolak": [ { "id": "9", "kode": "TABEL_TIDAK_DIKENAL" } ] } }
```

Header: `Authorization: Bearer <token_perangkat>` dan `X-Skema-Versi: <angka>`. Badan boleh gzip (`Content-Encoding: gzip`).

`ditolak[].kode` per baris: `TABEL_TIDAK_DIKENAL` (seluruh baris bila tabel di luar daftar), `ID_TIDAK_VALID` (kosong atau lebih dari 200 karakter), `UPDATED_AT_TIDAK_VALID` (bukan tanggal-waktu RFC 3339 yang sah). Satu `id` dua kali dalam satu batch → yang `updated_at`-nya terbaru dipakai, yang lain dihitung `dilewati`. `dilewati` = baris sah yang tidak mengubah apa pun.

## GET /sinkron/status

Header `Authorization`. Respons `200`:
```json
{ "data": { "terakhir_sinkron": "2026-12-13T08:30:00Z", "skema_versi": 42, "tabel": { "transactions": 123, "products": 40 } } }
```
`terakhir_sinkron` dan `skema_versi` bernilai `null` sebelum push pertama; `tabel` menghitung baris kantor ini yang belum ditandai `dihapus`.

## Aturan

- **Kunci baris di pusat:** `(kantor_id, tabel, id)`. `kantor_id` diambil dari token perangkat, **bukan** dari isi permintaan. `id` dari aplikasi disimpan sebagai teks.
- **Idempoten & konflik:** baris disimpan bila `updated_at` lebih baru dari yang ada; bila sama/lebih lama → `dilewati`. Mengirim ulang batch yang sama aman. Ini sama dengan aturan sinkron lokal UsahaKu ("`updated_at` terbaru menang").
- **Hapus:** `dihapus: true` menandai baris hapus (soft); data tetap ada untuk laporan.
- **Tabel yang diterima** = daftar `SYNC_TABLES` (47 tabel pada saat draf ini ditulis, **48 sejak `usahaku-protocol` 0.3.0** (`promos`, promo & voucher UsahaKu 0.7.14) dan **52 sejak 0.4.0**, 54 sejak 0.5.0, 61 sejak 0.7.0 (parkiran, jurnal manual, `price_history`) (`attendance`, `payslips`, `purchase_orders`, `purchase_order_items`: absensi, gaji, purchase order UsahaKu 0.7.16); daftar kini di `crates/protocol/src/sync.rs` UsahaKu) yang dipindahkan ke crate bersama `usahaku-protocol` (`M23`/`P12`), sehingga aplikasi dan server memakai **satu daftar yang sama**. Tabel di luar daftar → `ditolak` dengan `TABEL_TIDAK_DIKENAL`.
- **Registri lengkap** tabel dan kolom desktop (selesai, menunggu protokol, rencana) serta aturan "Center lebih dulu": [tabel-sinkron.md](tabel-sinkron.md).
- **Foto produk di web:** gambar tidak lewat Center, tetapi Center bisa membacanya dari penyimpanan S3/WebDAV kantor; lihat [media.md](media.md).
- **Gambar tidak dikirim:** kolom berisi gambar/berkas (foto bukti, KTP, foto cucian, foto barang) dikosongkan oleh aplikasi sebelum kirim; baris metadatanya tetap dikirim. Aplikasi yang mengirim kolom gambar → `422 KOLOM_GAMBAR_DILARANG`.
- **Tidak boleh mengganggu kasir:** aplikasi mengirim di latar belakang, bertahap, dan hanya bila ada koneksi; server membalas cepat (tulis massal dalam satu transaksi).
- Header `X-Skema-Versi` wajib; hilang, bukan angka, atau di luar rentang → `426` `APLIKASI_PERLU_DIPERBARUI`. Rentang diatur lewat variabel lingkungan `SKEMA_VERSI_MIN` / `SKEMA_VERSI_MAKS` (bawaan 1–1000; sempitkan saat versi skema aplikasi sudah pasti).
- Maks 500 baris per permintaan, `batch_id` wajib (tidak disimpan); lebih → `422` `DATA_TIDAK_VALID`. Bila ada kolom gambar berisi, **seluruh** permintaan ditolak `422` `KOLOM_GAMBAR_DILARANG` dan tidak ada baris yang tersimpan; nilai kosong (`null` atau `""`) boleh.
- Hanya serial `aktif` dan belum kedaluwarsa yang boleh push; selain itu `403` `SERIAL_DICABUT` / `SERIAL_KEDALUWARSA`. Token tidak valid → `401` `TOKEN_TIDAK_VALID`.
