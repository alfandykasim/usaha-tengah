# Laporan (P7, P8)

Pasangan di UsahaKu: `M21`. Dipanggil web (Vue) dengan cookie sesi.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/kantor` | owner, manajer, superadmin via impersonate | Daftar kantor milik tenant (superadmin: lewat impersonate). `P7` |
| GET | `/laporan/ringkasan` | owner, manajer, superadmin via impersonate | Omzet, jumlah transaksi, kas masuk/keluar per periode. `P7` |
| GET | `/laporan/penjualan` | owner, manajer, superadmin via impersonate | Penjualan per hari / per barang / per kantor. `P7` |
| GET | `/laporan/kas` | owner, manajer, superadmin via impersonate | Buku kas per periode. `P7` |
| GET | `/laporan/stok` | owner, manajer, superadmin via impersonate | Stok terakhir dan barang menipis. `P7` |

## Parameter umum

| Param | Arti |
| :--- | :--- |
| `dari`, `sampai` | Tanggal `YYYY-MM-DD` (zona waktu Asia/Jakarta); wajib |
| `kantor_id` | Satu kantor. **Kosong = gabungan semua kantor tenant** |
| `kelompok` | `hari` \| `minggu` \| `bulan` (ringkasan/penjualan) |

## Aturan

- Tenant ditentukan dari sesi: akun owner atau manajer, atau sesi impersonate superadmin; **tidak pernah dari parameter**.
- Berkas ini **internal** (web ↔ server); UsahaKu tidak memakainya.
- Laporan gabungan menjumlahkan kantor dalam tenant yang sama; tiap baris hasil membawa `kantor_id` bila tidak digabung.
- Data laporan adalah data **terakhir yang sudah tersinkron**; respons memuat `data_per` (waktu sinkron terakhir tiap kantor) agar pemilik tahu seberapa baru datanya.
- Sesi tanpa akses tenant (mis. superadmin tanpa impersonate) → `403` `DILARANG`; tanpa sesi → `401`. `kantor_id` milik tenant lain atau tidak ada → `404` `KANTOR_TIDAK_DITEMUKAN` (sama untuk keduanya).
- Semua angka rupiah bulat. Tanggal baris diambil dari tanggal `created_at` di perangkat (waktu lokal perangkat), jadi `dari`/`sampai` dibandingkan langsung dengan tanggal itu.
- Tanpa `kantor_id` (gabungan) angka kantor dijumlahkan; `kantor_id` di respons bernilai `null`. Barang dan stok tetap per kantor karena id barang lokal tiap database.
- Transaksi yang dibatalkan (`voided_at` terisi) dan baris yang dihapus tidak dihitung. Baris dengan angka atau tanggal rusak dilewati, bukan menggagalkan laporan.

## Bentuk respons

Semua dibungkus `{"data": …}`. Parameter salah: tidak ada/rusak → `400` `PERMINTAAN_SALAH`; tanggal tidak sah, `dari` setelah `sampai`, rentang lebih dari 366 hari, atau `kelompok`/`per` di luar daftar → `422` `DATA_TIDAK_VALID`.

`data_per` (di semua laporan): `[{ "kantor_id", "nama", "terakhir_sinkron": "2026-12-13T08:30:00Z" | null }]` untuk kantor yang dicakup.

### GET /kantor
`[{ "kantor_id", "nama", "terakhir_sinkron" }]` (bentuk sama dengan `data_per`).

### GET /laporan/ringkasan
Parameter: `dari`, `sampai`, `kantor_id?`, `kelompok?` (`hari` bawaan).
```json
{ "kantor_id": null, "dari": "2026-12-01", "sampai": "2026-12-31", "kelompok": "hari",
  "data_per": [],
  "total":   { "omzet": 0, "jumlah_transaksi": 0, "kas_masuk": 0, "kas_keluar": 0 },
  "periode": [ { "periode": "2026-12-13", "omzet": 0, "jumlah_transaksi": 0, "kas_masuk": 0, "kas_keluar": 0 } ] }
```
- `periode`: `YYYY-MM-DD` (hari), tanggal Senin (minggu), `YYYY-MM` (bulan); hanya periode yang punya data.
- `omzet` / `jumlah_transaksi`: transaksi `kind=masuk` selain modul `saldo` dan selain kategori uang pemilik (Modal, Pinjaman, Saldo awal kas, Saldo utang awal, Prive pemilik, Bayar pinjaman, Pindah kas); dasar tanggal nota, termasuk yang masih utang.
- `kas_masuk` / `kas_keluar`: jumlah `payments` (bukan metode `saldo`) pada transaksi `masuk` / `keluar`, menurut tanggal pembayaran; mengikuti arus kas di aplikasi.

### GET /laporan/penjualan
Parameter: `dari`, `sampai`, `kantor_id?`, `per?` = `hari` (bawaan) | `barang` | `kantor`, `kelompok?` (untuk `per=hari`). Hanya modul `kasir`.
- `per=hari`: `[{ "periode", "penjualan", "retur", "jumlah_transaksi" }]`
- `per=kantor`: `[{ "kantor_id", "nama", "penjualan", "retur", "jumlah_transaksi" }]` (semua kantor yang dicakup, termasuk yang nol)
- `per=barang`: `[{ "kantor_id", "produk_id", "nama", "qty", "omzet", "modal", "laba" }]`, omzet terbesar dulu, maks 100 baris; `omzet` = qty × harga − diskon baris, `modal` = qty × modal (belum dikurangi retur barang).
Respons: `{ kantor_id, dari, sampai, per, kelompok, data_per, baris: [...] }`.

### GET /laporan/kas
Parameter: `dari`, `sampai`, `kantor_id?`, `kelompok?`.
```json
{ "total": { "masuk": 0, "keluar": 0, "saldo": 0 },
  "per_metode": [ { "metode": "tunai", "masuk": 0, "keluar": 0 } ],
  "periode": [ { "periode": "2026-12-13", "masuk": 0, "keluar": 0 } ] }
```
plus `kantor_id`, `dari`, `sampai`, `kelompok`, `data_per`. Dihitung dari `payments` seperti `kas_masuk`/`kas_keluar` di ringkasan.

### GET /laporan/stok
Parameter: `kantor_id?` saja (stok terakhir; `dari`/`sampai` tidak dipakai).
`{ kantor_id, data_per, produk: [{ "kantor_id", "produk_id", "nama", "kategori", "stok", "min_stok", "menipis" }] }`: barang yang melacak stok dan belum dihapus; `stok` = jumlah semua `stock_moves`; `menipis` = `stok <= min_stok`; yang menipis dulu, lalu menurut nama; maks 500 baris.
