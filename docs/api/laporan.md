# Laporan (P7, P8)

Pasangan di UsahaKu: `M21`. Dipanggil web (Vue) dengan cookie sesi Better Auth.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/kantor` | owner, superadmin | Daftar kantor milik tenant (superadmin: lewat impersonate). `P7` |
| GET | `/laporan/ringkasan` | owner, superadmin | Omzet, jumlah transaksi, kas masuk/keluar per periode. `P7` |
| GET | `/laporan/penjualan` | owner, superadmin | Penjualan per hari / per barang / per kantor. `P7` |
| GET | `/laporan/kas` | owner, superadmin | Buku kas per periode. `P7` |
| GET | `/laporan/stok` | owner, superadmin | Stok terakhir dan barang menipis. `P7` |

## Parameter umum

| Param | Arti |
| :--- | :--- |
| `dari`, `sampai` | Tanggal `YYYY-MM-DD` (zona waktu Asia/Jakarta); wajib |
| `kantor_id` | Satu kantor. **Kosong = gabungan semua kantor tenant** |
| `kelompok` | `hari` \| `minggu` \| `bulan` (ringkasan/penjualan) |

## Aturan

- Tenant ditentukan dari sesi: akun owner, atau sesi impersonate superadmin; **tidak pernah dari parameter**.
- Berkas ini **internal** (web ↔ server); UsahaKu tidak memakainya.
- Laporan gabungan menjumlahkan kantor dalam tenant yang sama; tiap baris hasil membawa `kantor_id` bila tidak digabung.
- Data laporan adalah data **terakhir yang sudah tersinkron**; respons memuat `data_per` (waktu sinkron terakhir tiap kantor) agar pemilik tahu seberapa baru datanya.
- Bentuk rinci respons ditetapkan saat `P7` dikerjakan dan ditulis di berkas ini sebelum kode digabung.
