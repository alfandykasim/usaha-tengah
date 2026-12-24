# Laporan (P7, P8)

Pasangan di UsahaKu: `M21`. Dipanggil web (Vue) dengan cookie sesi.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/kantor` | owner, manajer, superadmin via impersonate | Daftar kantor milik tenant (superadmin: lewat impersonate). `P7` |
| GET | `/laporan/ringkasan` | owner, manajer, superadmin via impersonate | Omzet, jumlah transaksi, kas masuk/keluar per periode. `P7` |
| GET | `/laporan/penjualan` | owner, manajer, superadmin via impersonate | Penjualan per hari / per barang / per kantor. `P7` |
| GET | `/laporan/kas` | owner, manajer, superadmin via impersonate | Buku kas per periode. `P7` |
| GET | `/laporan/stok` | owner, manajer, superadmin via impersonate | Stok terakhir dan barang menipis. `P7` |
| GET | `/laporan/perhatian` | sama | "Perlu perhatian" usaha: barang menipis per kantor, kantor > 24 jam tidak sinkron, selisih uang laci shift 7 hari. Lihat bagian di bawah. |
| GET | `/usaha` | owner, manajer | Usaha yang boleh dibaca akun, termasuk yang belum punya kantor: `[{ id, nama, kantor }]`. |
| GET | `/laporan/produk` | sama | Daftar barang (hanya baca): nama, SKU, barcode, kategori, satuan, harga jual/modal, stok. |
| GET | `/laporan/pelanggan` | sama | Daftar pelanggan/member (hanya baca): nama, telepon, alamat, email, no. member, grup, batas kredit. |
| GET | `/laporan/laba-rugi` | sama | Laba rugi periode, sama dengan laporan aplikasi desktop. `P41`, `P47` |
| GET | `/laporan/jenis-usaha` | sama | Ringkasan laundry, kos, booking. `P43` |
| GET | `/laporan/dasbor` | sama | Kartu Dasbor sama dengan ringkasan aplikasi desktop: pemasukan, pengeluaran, laba kotor, piutang, pemasukan per modul, barang terlaris, stok menipis. `P55` |
| GET | `/laporan/laundry` | sama | Laundry: omzet, express, terlambat, kg, per layanan, per hari, HPP bahan, diskon, upah borongan. Sama dengan aplikasi desktop. `P54` |
| GET | `/laporan/kos` | sama | Sewa kos: penerimaan, ditagih, sisa, proyeksi bulanan, per kamar. Sama dengan aplikasi desktop. `P54` |
| GET | `/laporan/pesanan-pembelian` | `kantor_id?` | Pesanan ke pemasok: nomor, pemasok, status, jumlah dipesan/diterima/sisa, nilai (hanya baca). |
| GET | `/laporan/promo` | `kantor_id?` | Aturan promo dan voucher (hanya baca). |
| GET | `/laporan/member` | `kantor_id?` | Pelanggan member: saldo, poin, paket aktif (hanya baca). |
| GET | `/laporan/pinjaman-aset` | `kantor_id?` | Pinjaman, aset (penyusutan), dan biaya berulang (hanya baca). |
| GET | `/laporan/absensi-gaji` | `kantor_id?`, `bulan?` | Kehadiran dan slip gaji per karyawan untuk satu bulan (hanya baca). Lihat bagian di bawah. |
| GET | `/laporan/jadwal-kerja` | `kantor_id?` | Jadwal kerja karyawan dan hari libur usaha (hanya baca). Lihat bagian di bawah. |
| GET | `/laporan/parkir` | sama | Parkiran: kendaraan keluar per jenis (langganan, karcis hilang, tarif, denda, rata-rata menit), iuran langganan, total, dan yang masih di dalam. Sama dengan `parking_report` aplikasi desktop. #176 |
| GET | `/laporan/jurnal-manual` | sama | Jurnal penyesuaian (nomor, tanggal, uraian, total debit, status membalik/dibalik, pembuat). Sama dengan `manual_journals` aplikasi desktop. #176 |
| GET | `/laporan/akuntansi` | sama + `akun` | Jurnal umum (500 terbaru), neraca saldo sampai `sampai`, uji keseimbangan, daftar akun, dan buku besar bila `akun` diisi. Aturan jurnal sama dengan `ledger.rs` aplikasi desktop. |
| GET | `/laporan/fnb` | sama | Warung & Kafe: pesanan meja (lunas, batal, terbuka), omzet, per meja, menu terlaris, nilai meja yang masih terbuka; juga pesanan bawa pulang/antar (`bawa_pulang`, `antar`), rata-rata menit siap/diantar (`rata_siap_menit`, `rata_antar_menit`, null bila belum ada), `per_stasiun` dan `per_jam` (porsi menurut jam dibuat). |
| GET | `/laporan/rental` | sama | Rental Waktu: sesi selesai menurut `ended_at` (`sesi`, `menit` bersih tanpa jeda, `paket`, `jualan` tambahan, `pendapatan` = tarif + paket + jualan), `berjalan` (sesi belum selesai sekarang), `per_unit`, `sesi_daftar` (200 terbaru). |
| GET | `/laporan/loker` | sama | Loker: barang diambil menurut `picked_at` (`diambil`, `hilang`, `biaya`, `denda`), `iuran` langganan (tagihan menurut `created_at`), `pendapatan` = biaya + denda + iuran, `dititip` (belum diambil sekarang), `langganan` aktif, `per_jenis`, `barang` (200 terbaru). Foto barang titipan tidak ikut sinkron. |
| GET | `/laporan/booking` | sama | Booking: jadwal, selesai, batal, tidak datang, pendapatan, per kapster/tempat, per layanan, jam ramai. Sama dengan aplikasi desktop. `P54` |
| GET | `/laporan/transaksi` | sama | 200 transaksi terbaru. `P41` |
| GET | `/laporan/transaksi/{id}?kantor_id=` | sesi web; `kantor_id` wajib | 200 `{ struk }` rincian satu transaksi: kasir, `item` (`sale_items`: nama, qty, harga, diskon, subtotal), `pembayaran`. 404 `KANTOR_TIDAK_DITEMUKAN` (kantor bukan milik usaha sesi) atau `TRANSAKSI_TIDAK_DITEMUKAN`. `#162` |
| GET | `/laporan/pembelian/{id}?kantor_id=` | sesi web; `kantor_id` wajib | 200 `{ pembelian }`: pemasok, catatan, total, `item` (nama, qty, harga, subtotal). 404 `KANTOR_TIDAK_DITEMUKAN` / `DATA_TIDAK_DITEMUKAN`. `#163` |
| GET | `/laporan/pesanan-pembelian/{id}?kantor_id=` | sama | 200 `{ pesanan }`: nomor, status, pemasok, `item` (nama, qty, diterima, sisa, harga, subtotal). Galat sama. `#163` |
| GET | `/laporan/pembelian` | sama | 200 pembelian terbaru. `P41` |
| GET | `/laporan/piutang` | sama | Sisa piutang pelanggan per umur. `P41` |
| GET | `/laporan/utang-supplier` | sama | Sisa utang supplier per umur. `P41` |
| GET | `/laporan/arus-kas` | sama | Uang masuk/keluar per metode dan rekening, modal, prive, refund. `P47` |
| GET | `/laporan/jam-ramai` | sama | Penjualan per jam (0–23) dan per hari. `P47` |
| GET | `/laporan/kategori` | sama | Penjualan kasir per kategori barang, retur dikurangkan. `P47` |
| GET | `/laporan/kasir` | sama | Penjualan per kasir dan riwayat shift beserta selisih uang laci (tiap shift memuat `kantor_id`). `P47` |
| GET | `/laporan/analisis/kantor` | sama (`dari`,`sampai`,`kantor_id`?) | `kantor`: per kantor `penjualan`, `transaksi`, `rata_nota`, `retur`, `persen_retur`, `shift`, `shift_selisih` (\|selisih\| ≥ 1), `kurang_kas`. |
| GET | `/laporan/analisis/pelanggan` | sama | `pelanggan`: `jumlah`, `aktif`, `belanja`, `teratas` (20 belanja terbanyak pada periode), `tidak_kembali` (terakhir belanja > 30 hari sebelum `sampai`, `hari`; maks 50). |
| GET | `/laporan/analisis/stok` | sama | `barang`: barang berstok yang terjual pada periode; `per_hari` = terjual ÷ jumlah hari periode, `sisa_hari` = ⌊stok ÷ per_hari⌋ (0 = habis); urut tercepat habis, maks 100. |
| GET | `/laporan/pajak` | sama | PPN, pembulatan, dan DPP penjualan kasir. `P47` |
| GET | `/laporan/saldo-kas` | sama | Saldo tiap kas dan rekening (tanpa filter tanggal). `P47` |
| GET | `/laporan/kerugian` | sama | Barang rusak/hilang, selisih opname, dan riwayat opname. `P47` |

## Parameter umum

| Param | Arti |
| :--- | :--- |
| `dari`, `sampai` | Tanggal `YYYY-MM-DD` (zona waktu Asia/Jakarta); wajib |
| `kantor_id` | Satu kantor. **Kosong = gabungan semua kantor tenant** |
| `kelompok` | `hari` \| `minggu` \| `bulan` (ringkasan/penjualan) |

## Akun dengan banyak usaha (P48)

Satu akun pemilik bisa menjadi anggota beberapa tenant. Semua endpoint `/laporan/*` dan `/kantor` menerima `tenant_id` (opsional):

- **Tanpa `tenant_id`**: gabungan semua tenant **aktif** milik akun (kantor dari semua usaha).
- **Dengan `tenant_id`**: hanya usaha itu. Bukan anggota atau tidak aktif → `404 TIDAK_DITEMUKAN` (sama dengan usaha yang tidak ada); format salah → `422`.
- `kantor_id` harus milik salah satu usaha yang boleh dibaca; selain itu `404`.
- `/kantor` dan `data_per` memuat `tenant_id` dan `tenant` (nama usaha) agar tampilan gabungan bisa membedakan kantor.
- Serial, kredensial sinkron, dan konfigurasi tetap per tenant (dikelola Superadmin). Menu Pengguna dan Pengaturan usaha pemilik memilih usaha lewat `?usaha=<id>` (`P56`); tanpa itu dipakai usaha pertama (urut id) akun.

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
`{ kantor_id, data_per, produk: [{ "kantor_id", "produk_id", "nama", "kategori", "stok", "min_stok", "menipis" }] }`: barang yang melacak stok dan belum dihapus; `stok` = jumlah semua `stock_moves`; `menipis` = `stok <= min_stok`; yang menipis dulu, lalu menurut nama.

### GET /laporan/produk dan /laporan/pelanggan
Parameter: `kantor_id?` saja. Daftar master dari data sinkron, **hanya dibaca**; web tidak mengubah data (ubah lewat aplikasi UsahaKu). Barang/pelanggan yang dihapus tidak tampil, urut nama, tanpa batas jumlah.
- `produk`: `[{ kantor_id, produk_id, nama, sku, barcode, kategori, satuan, harga, modal, melacak_stok, stok (null bila tidak melacak stok), min_stok, menipis }]`.
- `pelanggan`: `[{ kantor_id, pelanggan_id, nama, telepon, alamat, email, no_member, grup, batas_kredit, ulang_tahun, catatan }]`.

### GET /laporan/perhatian
Untuk lonceng dan menu **Perlu perhatian** pemilik/manajer, juga isi email ringkasan harian pemilik. Tanpa parameter tanggal; `tenant_id?` seperti laporan lain (tanpa = semua usaha akun). Hanya **kantor aktif**. Respons: daftar `[{ jenis, tenant_id, tenant, kantor_id, kantor, pesan, … }]`, urut: semua `sinkron_terlambat`, lalu `stok_menipis`, lalu `selisih_kas`.
- `sinkron_terlambat`: `status_sinkron.terakhir_sinkron` lebih dari 24 jam lalu (kantor yang belum pernah sinkron tidak dihitung).
- `stok_menipis`: satu catatan per kantor, `jumlah` = banyak barang dengan stok ≤ minimum (aturan sama dengan `/laporan/stok`); `pesan` menyebut 3 nama pertama.
- `selisih_kas`: shift kasir yang **sudah ditutup** dan dibuka dalam 7 hari terakhir (WIB) dengan selisih uang laci ≥ Rp 1 (aturan sama dengan tab Kasir & shift); `selisih` (negatif = kurang), `dari`, `sampai` untuk membuka laporan.

### GET /data dan GET /data/{tabel}
Penjelajah **hanya-baca** untuk semua tabel sinkron aplikasi desktop (`SYNC_TABLES`). `GET /data` (`kantor_id?`): `{ data_per, tabel: [{ nama, jumlah }] }`. `GET /data/{tabel}` (`kantor_id?`, `cari?` = cari di semua kolom, `halaman` ≥ 1, `per` 1–1000, bawaan 10; web mengambil 1.000 per permintaan untuk **Unduh CSV** seluruh tabel): `{ tabel, total, halaman, per, baris: [{ kantor_id, row_id, data }] }`, terbaru dulu; tanpa batas jumlah baris (dibaca per halaman). Baris yang dihapus tidak tampil. Kolom rahasia (kata sandi, hash, token, PIN) dibuang dari `data`. Tabel di luar daftar → `400`.

## Laporan keuangan (P41)

`laba-rugi`, `transaksi`, dan `pembelian` memakai `dari`, `sampai`, `kantor_id`. `piutang` dan `utang-supplier` hanya `kantor_id` (posisi saat ini).

### GET /laporan/laba-rugi

Angka **sama dengan laporan Laba rugi di aplikasi desktop** (`report()` di UsahaKu), dihitung dari data yang sudah tersinkron. `data`: `{ kantor_id, dari, sampai, data_per, penjualan, retur, penjualan_bersih, hpp, laba_kotor, pendapatan_lain_rinci: [{nama,jumlah}], pendapatan_lain, biaya: [{nama,jumlah}], biaya_total, kerugian_barang, kelebihan_barang, penyusutan, pembelian, laba_bersih }`.

- `penjualan` / `retur`: transaksi modul `kasir` jenis `masuk` / `keluar` (tidak dibatalkan) menurut tanggal nota.
- `hpp`: `qty × cost` semua baris `sale_items` pada nota periode itu (modul apa pun), dikurangi `qty × cost` retur barang (`return_items`).
- `pendapatan_lain_rinci`: jenis `masuk` per modul `paket` (Paket & member), `laundry`, `kos` (Sewa kos), `booking`, `umum` (Pemasukan lain) tanpa kategori uang pemilik, urut seperti aplikasi, pos nol dibuang. Bila ada transaksi `kos` jenis `keluar`, ditambah pos "Pengembalian sisa sewa" bernilai negatif.
- `biaya`: modul `umum` jenis `keluar` tanpa kategori uang pemilik/pembiayaan (Modal, Pinjaman, Saldo awal kas, Saldo utang awal, Prive pemilik, Bayar pinjaman, Pindah kas), dikelompokkan per kategori, atau per keterangan (huruf kecil, spasi pinggir dibuang) bila kategori kosong; terbesar dulu. Bila beberapa keterangan digabung, nama yang tampil adalah keterangan pertama menurut urutan huruf; angkanya tetap sama.
- `kerugian_barang` / `kelebihan_barang`: `stock_moves` jenis `keluar` dan `opname` pada periode, nilai = `qty ×` harga modal barang saat ini (hanya barang yang masih ada di daftar barang); rugi = jumlah nilai negatif, kelebihan = jumlah nilai positif.
- `penyusutan`: penyusutan garis lurus aset (`assets` tidak dihapus) per hari yang jatuh dalam rentang, dipotong ke bilangan bulat per aset.
- `laba_bersih = laba_kotor + pendapatan_lain − biaya_total − kerugian_barang + kelebihan_barang − penyusutan`.
- `pembelian`: modul `pembelian`; hanya informasi, **bukan biaya** (masuk persediaan, jadi biaya lewat HPP).

### Laporan lainnya (P47)

Semua memakai `dari`, `sampai`, `kantor_id` (kecuali dicatat) dan membungkus hasil di `data.<kunci>` bersama `data_per`. Angkanya diuji terhadap kode aplikasi desktop lewat data golden (`server/tests/golden`).

- **`arus-kas`** → `data.arus`: `{ masuk, keluar, per_metode: [{nama,jumlah}], per_rekening, modal_masuk, prive_keluar, pembelian, refund, isi_saldo, bayar_saldo, saldo_member }`. `masuk`/`keluar` = pembayaran menurut tanggal bayar, tanpa metode `saldo`; `modal_masuk`/`prive_keluar` = transaksi `umum` berkategori uang pemilik (daftar 7 kategori di atas) jenis `masuk`/`keluar`; `refund` = retur kasir; `bayar_saldo` = belanja yang dibayar saldo member; `saldo_member` = jumlah `balance_moves` yang belum dihapus (posisi sekarang).
- **`saldo-kas`** (tanpa tanggal) → `data.baris: [{nama,jumlah}]`: pembayaran masuk − keluar per kas ("Kas laci (tunai)" untuk tunai, nama rekening untuk non-tunai, "Non-tunai tanpa rekening"), tanpa metode `saldo` dan `utang`, ditambah rekening terdaftar yang belum dipakai (0). Urut menurut nama, seperti aplikasi.
- **`jam-ramai`** → `data.jam`: `{ per_jam: [{jam,jumlah,transaksi}] (24 baris), per_hari: [{tanggal,jumlah}] }`: pemasukan usaha tanpa uang pemilik dan tanpa modul `saldo`.
- **`penjualan?per=barang`** → `data.baris`: `[{kantor_id,produk_id,nama,kategori,qty,omzet,modal,laba}]` per barang: `qty × faktor satuan`, omzet = `qty × harga − diskon`, retur dikurangkan; barang tanpa pergerakan dibuang; terbesar dulu (maks 1000).
- **`kategori`** → `data.baris`: `[{kategori,barang,qty,omzet,modal,laba}]`, jumlah dari baris per barang di atas; kategori kosong = `Tanpa kategori`.
- **`kasir`** → `data.kasir`: `{ kasir: [{user_id,nama,transaksi,penjualan,batal,per_metode}], shift: [...] }`. Nota batal dihitung terpisah; `per_metode` = pembayaran nota kasir tidak batal menurut tanggal bayar. `shift`: `[{id,kantor,kasir,dibuka,ditutup,modal_awal,kas_masuk,kas_keluar,seharusnya,dihitung,selisih,transaksi,per_metode,catatan}]` untuk shift yang dibuka pada rentang; `seharusnya` = nilai tersimpan saat tutup, atau modal awal + tunai masuk − tunai keluar selama shift (nota yang nomornya berawalan kode perangkat).
- **`pajak`** → `data.baris`: `[{periode,nota,penjualan,dpp,layanan,ppn,biaya_tambahan}]` nota kasir tidak batal; per hari bila tanggal awal dan akhir sebulan yang sama, selain itu per bulan. `dpp = penjualan − ppn − pembulatan − biaya_tambahan`.
- **`kerugian`** → `data.kerugian`: `{ rugi, kelebihan, rincian: [{produk,jenis,catatan,qty,nilai,waktu}] (maks 1000, terbaru dulu), opname: [{id,kantor,waktu,pengguna,catatan,dicacah,berubah,selisih_qty,selisih_nilai,barang:[{produk,sistem,hitung,selisih,nilai}]}] }`. Opname tanpa baris barang tidak ikut.
- **`piutang`**, **`utang-supplier`**: parameter `kantor_id?` dan `per_tanggal?` (YYYY-MM-DD, bawaan hari ini WIB) untuk umur 0–30, 31–60, > 60 hari. Piutang: nota `masuk` belum lunas milik pelanggan; utang: pembelian belum lunas per supplier (`pihak_id` null = tanpa supplier). Sisa = jumlah nota − semua pembayarannya.

### GET /laporan/transaksi, /laporan/pembelian

`data.baris`: transaksi `{ id, kantor, waktu, jenis, modul, kategori, keterangan, jumlah, metode, lunas }` atau pembelian `{ id, kantor, waktu, supplier, total, jumlah_barang, catatan }`, terbaru dulu, maksimum 200.

### GET /laporan/piutang, /laporan/utang-supplier

`data.baris`: `[{ kantor_id, pihak_id, nama, telepon, total, jumlah, tertua, umur_0_30, umur_31_60, umur_60_lebih }]`, terbesar dulu. Sisa = nilai transaksi belum lunas dikurangi pembayaran. Piutang: penjualan `masuk` berpelanggan; utang: transaksi yang ditautkan ke `purchases`. Umur dihitung dari tanggal transaksi sampai hari ini (server).

### Laporan lanjutan (P44)

Semua memakai `dari`, `sampai`, `kantor_id` dan membungkus hasil di `data.<kunci>` bersama `data_per`.

- **`arus-kas`** → `data.arus`: `{ masuk, keluar, per_metode: [{nama,jumlah}], per_rekening, modal_masuk, prive_keluar, pembelian, refund, isi_saldo, bayar_saldo }`. `masuk`/`keluar` = jumlah `payments` menurut tanggal bayar, tanpa metode `saldo`; `modal_masuk` = Modal, Pinjaman, Saldo awal kas; `prive_keluar` = Prive pemilik, Bayar pinjaman.
- **`jam-ramai`** → `data.jam`: `{ per_jam: [{jam,jumlah,transaksi}] (24 baris), per_hari: [{tanggal,jumlah}] }`. Pemasukan usaha tanpa uang pemilik dan tanpa modul `saldo`.
- **`kategori`** → `data.baris`: `[{kategori,qty,omzet,modal,laba}]`; `qty` = qty × faktor satuan; retur (`return_items`) dikurangkan; barang tanpa kategori = `Tanpa kategori`.
- **`kasir`** → `data.kasir`: `{ kasir: [{user_id,nama,transaksi,penjualan,batal,per_metode}], shift: [{id,kantor,kasir,dibuka,ditutup,modal_awal,seharusnya,dihitung,selisih,catatan}] }`. Nota batal dihitung terpisah dari penjualan.
- **`pajak`** → `data.baris`: `[{periode,penjualan,ppn,pembulatan,dpp}]`, per hari bila rentang ≤ 31 hari, selain itu per bulan. `dpp = penjualan − ppn − pembulatan`. Biaya layanan dan biaya tambahan belum dipisahkan karena tidak ada kolomnya di data sinkron.
- **`kerugian`** → `data.kerugian`: `{ rugi, kelebihan, rincian: [{produk,jenis,catatan,qty,nilai,waktu}] (maks 200), opname: [{id,kantor,waktu,pengguna,catatan,dicacah,berubah,selisih_qty,selisih_nilai}] }`. `nilai` = qty × harga modal barang saat ini.
### Zona waktu dan beberapa kantor

- Aplikasi desktop menyimpan waktu **jam dinding perangkat tanpa zona** (`YYYY-MM-DD HH:MM:SS`). Central memakai teks itu apa adanya untuk rentang tanggal, jadi periode laporan sama dengan di aplikasi walau perangkat di zona waktu lain. Hanya perhitungan yang butuh "hari ini" (jadwal booking hari ini, pesanan laundry terlambat, tanggal bawaan filter) memakai tanggal **WIB (Asia/Jakarta)**; perangkat di zona lain bisa selisih sehari pada jam-jam dekat tengah malam.
- Laporan gabungan beberapa kantor menjumlahkan angka tiap kantor. Diuji dengan data golden yang sama di dua kantor: gabungan tepat dua kali satu kantor, dan memilih kantor mana pun memberi angka satu kantor (`laporan_gabungan_dua_kantor_menjumlahkan_dan_kantor_terpisah`).

### GET /laporan/dasbor (P55)

Parameter `dari`, `sampai`, `kantor_id`; hasil di `data.dasbor`, sama dengan `Db::summary` aplikasi UsahaKu: `{ pemasukan, pengeluaran, bersih, transaksi, piutang, laba_kotor, per_modul: [{modul,total}], terlaris: [{nama,qty,total}] (5, menurut qty), stok_menipis: [{produk_id,nama,stok,min_stok}] (10, stok terkecil), laundry_berjalan, jadwal_hari_ini, tagihan_sewa_belum }`.

- `pemasukan` / `pengeluaran` = jumlah **pembayaran** pada rentang untuk transaksi `masuk` / `keluar` yang tidak dibatalkan, semua modul dan metode (beda dengan `omzet` di `/laporan/ringkasan` yang memisahkan uang pemilik dan saldo). `transaksi` = semua nota tidak batal pada rentang.
- `piutang` = sisa transaksi masuk belum lunas (seluruh waktu). `laba_kotor` = (harga × qty − diskon baris − modal) − diskon nota kasir − (retur − modal retur).
- `terlaris` menjumlah qty apa adanya (tanpa faktor satuan) per barang. `stok_menipis` memakai kolom stok barang yang dihitung stoknya.
- `/laporan/stok` kini memakai kolom stok barang (sama dengan daftar barang aplikasi), bukan jumlah mutasi stok. `/laporan/kas` mengurutkan `per_metode` dari pemasukan terbesar, seperti arus kas aplikasi.

### Laporan Laundry, Kos, Booking (P54)

Parameter `dari`, `sampai`, `kantor_id`; hasil di `data.laporan`. Angka mengikuti `laundry_report`, `laundry_wages`, `kos_report`, dan `booking_report` aplikasi UsahaKu.

- **`laundry`** (menurut `created_at` pesanan): `{ pesanan, omzet, express, terlambat, kg, hpp_bahan, diskon, per_layanan: [{nama,satuan,qty,total,pesanan}], per_hari: [{tanggal,pesanan,omzet}], upah: [{pekerja,tahap,tugas,kg,upah}] }`. `express` = pesanan berbiaya express; `terlambat` = selesai setelah jatuh tempo, atau belum selesai dan hari ini (WIB) sudah lewat; `kg` = jumlah satuan `kg`. `upah` = gram tugas × tarif per kg (`laundry_wash_rate` untuk tahap `cuci`, selain itu `laundry_iron_rate`), dibulatkan ke rupiah terdekat; tugas yang dihapus tidak dihitung.
- **`kos`**: `{ kamar, terisi, diterima, ditagih, sisa, proyeksi_bulanan, per_kamar: [{kamar,penghuni,dibayar,belum_dibayar}] }`. `diterima` = bagian tiap tagihan yang dibayar pada periode (paling banyak sebesar tagihan itu) dikurangi pengembalian sisa sewa dan ditambah pembayaran tagihan tambahan. `ditagih` dan `sisa` menurut jatuh tempo tagihan dalam periode; tagihan yang transaksinya dibatalkan tidak dihitung. `kamar` dan `terisi` adalah posisi saat ini; `proyeksi_bulanan` = harga ÷ lama periode kontrak aktif.
- **`parkir`** (menurut `exited_at`; hasil di `data.laporan`): `{ iuran, total, keluar, di_dalam, per_jenis: [{nama,keluar,langganan,hilang,tarif,denda,rata_menit}] }`. `total` = tarif + denda + iuran; `iuran` menurut `created_at` tagihan langganan; `di_dalam` = karcis belum keluar saat ini (tidak menurut periode).
- **`jurnal-manual`** (menurut `date`; `data.laporan` berupa larik): `[{nomor,tanggal,uraian,kantor_id,total,membalik,dibalik,pengguna}]`, terbaru dulu. `total` = jumlah debit; `membalik` = nomor jurnal yang dibalik; `dibalik` = sudah dibalik jurnal lain.
- **`akuntansi`** (`data.akuntansi`): `{ jurnal: [{id,tanggal,nomor,sumber,uraian,peringatan,baris:[{akun,debit,kredit}]}], jurnal_total, neraca: {baris:[{akun:{kode,nama,jenis,normal},debit,kredit,saldo}], total_debit, total_kredit, seimbang, peringatan}, uji: {jurnal, tidak_seimbang}, akun: [..], buku: {akun,awal,akhir,baris:[{tanggal,nomor,uraian,sumber,debit,kredit,saldo}]} | null }`. Sumber jurnal: `nota`, `bayar`, `batal`, `stok`, `opname`, `shift`, `manual`. Neraca kumulatif sampai `sampai`; jurnal dan buku besar menurut rentang. Belum ada: daftar "nota janggal" dan perbandingan dengan halaman Piutang/Utang di tab Uji aplikasi.
- **`fnb`** (menurut `opened_at`): `{ pesanan, lunas, batal, terbuka, omzet, terbuka_sekarang, nilai_terbuka_sekarang, per_meja: [{meja,pesanan,omzet}], per_menu: [{menu,qty,omzet}] }`. Omzet = baris tidak batal pada pesanan lunas.
- **`parkir`** juga memuat `karcis` (200 terbaru menurut masuk/keluar): `{no,plat,jenis,masuk,keluar,langganan,hilang,tarif,denda}`.
- **`booking`** (menurut `start_at`): `{ total, selesai, batal, tidak_datang, pendapatan, per_sumber: [{nama,selesai,menit,pendapatan,komisi}], per_layanan: [{nama,selesai,menit,pendapatan}], per_jam: [24 angka] }`. `batal` tidak termasuk yang tidak datang; `pendapatan` hanya jadwal selesai; `komisi` = harga × persen komisi kapster; `per_jam` menghitung jadwal yang tidak batal.

### GET /laporan/jenis-usaha (P43)

Parameter `dari`, `sampai`, `kantor_id`. `data.ringkasan`: `laundry { pesanan, total, per_status[{status,jumlah}] }` (menurut `created_at`), `kos { kamar, terisi, tagihan, total_tagihan }` (kamar = posisi saat ini, tidak termasuk yang dihapus; tagihan sewa menurut `created_at`), `booking { jumlah, pendapatan, per_status[] }` (menurut `start_at`; pendapatan hanya status `selesai`).

### GET /laporan/jadwal-kerja
Parameter: `kantor_id?` saja. Dari tabel sinkron `work_schedules`, `holidays`, dan `users` (protokol 0.5.0); baris terhapus tidak tampil.

- `jadwal_kerja.jadwal`: `[{ kantor_id, user_id, nama, hari, masuk, pulang, toleransi_menit }]`, urut nama. `hari` = nama hari kerja berurutan (`Senin` … `Minggu`) dari bitmask desktop (Senin = bit 0 … Minggu = bit 6). `nama` = nama pengguna; bila pengguna tidak ditemukan, berisi `user_id`.
- `jadwal_kerja.libur`: `[{ kantor_id, libur_id, tanggal, nama }]`, urut tanggal.

### GET /laporan/absensi-gaji
Parameter: `kantor_id?`, `bulan?` (`YYYY-MM`, bawaan bulan ini WIB; format salah → `400`). Dari tabel sinkron `users`, `attendance`, `payslips`, `work_schedules`, `holidays`. Angka kehadiran sama dengan ringkasan bulan di aplikasi desktop (`month_summary`).

- `absensi_gaji.bulan`, `total_gaji` (jumlah slip bulan itu), `sudah_dibayar`.
- `absensi_gaji.karyawan`: `[{ kantor_id, user_id, nama, berjadwal, wajib, hadir, terlambat, tidak_hadir, ada_slip, gaji_pokok, komisi, bonus, potongan, total_gaji, dibayar }]`, urut nama.
  - `wajib` = hari terjadwal bukan libur usaha, sampai kemarin (bulan berjalan) atau akhir bulan (bulan lalu). `hadir` = hari yang punya absen pulang. `terlambat` = absen masuk pertama lewat jam masuk + toleransi pada hari wajib. `tidak_hadir` = hari wajib tanpa absen sama sekali.
  - `berjadwal` = `false` bila karyawan belum punya jadwal kerja; `wajib`, `terlambat`, `tidak_hadir` lalu 0 dan tidak bermakna.
  - Rincian gaji dari slip bulan itu; tanpa slip `ada_slip` = `false` dan angka gaji 0.

### Laporan daftar: pesanan pembelian, promo, member, pinjaman dan aset
Semua hanya baca, parameter `kantor_id?` saja; baris terhapus tidak tampil. Dari tabel sinkron `purchase_orders`/`purchase_order_items`/`suppliers`, `promos`, `customers`/`balance_moves`/`point_moves`/`member_packages`, `loans`/`assets`/`recurring_costs`.

- `/laporan/pesanan-pembelian` → `pesanan`: `[{ kantor_id, pesanan_id, nomor, pemasok, status, perkiraan_tiba, dibuat, item, qty, diterima, sisa, nilai }]`, terbaru dulu. `nilai` = jumlah pesan × harga beli; `sisa` = pesan − diterima (tidak negatif).
- `/laporan/promo` → `promo`: `[{ kantor_id, promo_id, nama, kode, jenis (percent|amount|bxgy), nilai, beli, gratis, belanja_min, mulai, selesai, hari, jam_mulai, jam_selesai, maks_pakai, aktif }]`. Jumlah pemakaian tidak ada karena desktop tidak menyimpannya.
- `/laporan/member` → `member`: `{ member: [{ kantor_id, pelanggan_id, nama, telepon, no_member, saldo, poin, paket_aktif }], total_saldo, total_poin }`. Ikut: pelanggan bernomor member atau yang punya saldo, poin, atau paket. `saldo`/`poin` = jumlah semua mutasi; `paket_aktif` = paket yang belum kedaluwarsa (WIB).
- `/laporan/pinjaman-aset` → `pinjaman_aset`: `{ pinjaman, aset, biaya_berulang }`. Pinjaman: cicilan pokok = pokok ÷ tenor (dibulatkan ke bawah, cicilan terakhir menutup sisa) + bunga per bulan tetap; `sisa_pokok`, `cicilan_berikut`, `lunas`. Aset: susut garis lurus per hari sampai hari ini (WIB), `susut_per_bulan`, `akumulasi_susut`, `nilai_buku`. Sama dengan desktop.
