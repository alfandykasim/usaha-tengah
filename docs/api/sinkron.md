# Sinkron data (P6)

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

## Aturan

- **Kunci baris di pusat:** `(kantor_id, tabel, id)`. `kantor_id` diambil dari token perangkat, **bukan** dari isi permintaan. `id` dari aplikasi disimpan sebagai teks.
- **Idempoten & konflik:** baris disimpan bila `updated_at` lebih baru dari yang ada; bila sama/lebih lama → `dilewati`. Mengirim ulang batch yang sama aman. Ini sama dengan aturan sinkron lokal UsahaKu ("`updated_at` terbaru menang").
- **Hapus:** `dihapus: true` menandai baris hapus (soft); data tetap ada untuk laporan.
- **Tabel yang diterima** = daftar `SYNC_TABLES` (47 tabel pada saat draf ini ditulis; sekarang di `crates/core/src/schema.rs` UsahaKu) yang dipindahkan ke crate bersama `usahaku-protocol` (`M23`/`P12`), sehingga aplikasi dan server memakai **satu daftar yang sama**. Tabel di luar daftar → `ditolak` dengan `TABEL_TIDAK_DIKENAL`.
- **Gambar tidak dikirim:** kolom berisi gambar/berkas (foto bukti, KTP, foto cucian, foto barang) dikosongkan oleh aplikasi sebelum kirim; baris metadatanya tetap dikirim. Aplikasi yang mengirim kolom gambar → `422 KOLOM_GAMBAR_DILARANG`.
- **Tidak boleh mengganggu kasir:** aplikasi mengirim di latar belakang, bertahap, dan hanya bila ada koneksi; server membalas cepat (tulis massal dalam satu transaksi).
- Header `X-Skema-Versi` wajib; di luar rentang yang didukung → `426`.
