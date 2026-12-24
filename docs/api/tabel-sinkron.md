# Registri tabel sinkron UsahaKu → UsahaCentrall

Satu-satunya daftar yang memetakan **setiap tabel dan kolom sinkron aplikasi desktop UsahaKu** ke dukungan di Center. Pasangan Issue: `alfandy/usahaku#163` (jadwal kerja), `alfandy/usahaku#162` (gaji harian). Sumber kebenaran daftar tabel: `crates/protocol/src/sync.rs` di UsahaKu (crate `usahaku-protocol`, dipin di `server/Cargo.toml`).

## Aturan: Center lebih dulu

1. **Tabel atau kolom sinkron baru di desktop tidak boleh dirilis sebelum Center siap menerimanya.** Urutan wajib: (a) tambah tabel di `usahaku-protocol` dan pasang tag `protocol-vX.Y.Z`; (b) naikkan pin di `server/Cargo.toml`, tes, deploy Center; (c) baru rilis aplikasi desktop yang memakai tabel itu.
2. Tabel di luar daftar ditolak `TABEL_TIDAK_DIKENAL`; di aplikasi, baris itu tertahan dan terkirim ulang setelah Center diperbarui, jadi **tidak hilang**, tetapi laporan online tertunda. Karena itu urutan di atas dijaga.
3. **Kolom baru pada tabel yang sudah ada** tidak butuh perubahan skema server: baris disimpan generik per `(kantor_id, tabel, id)`. Cukup didokumentasikan di registri ini.
4. Perubahan fitur desktop yang menyentuh sinkron memulai Issue pasangan di repo ini **sebelum** kodenya digabung (lihat `CONTRIBUTING.md` bagian 2), dan baris registri di bawah diperbarui di MR yang sama.
5. Kolom gambar/berkas tidak dikirim (`KOLOM_GAMBAR_DILARANG`); tabel dengan data berkas hanya mengirim metadata.

## A. Tabel yang sudah diterima Center (protokol 0.13.0, 75 tabel)

| Kelompok | Tabel | Fitur desktop |
| :--- | :--- | :--- |
| Kasir & kas | `transactions`, `payments`, `sale_items`, `balance_moves`, `point_moves`, `shifts`, `recurring_costs`, `loans` | Kasir, buku kas, shift, saldo & poin pelanggan, biaya berulang, pinjaman |
| Pelanggan | `customers`, `waitlist`, `member_packages`, `package_moves` | Pelanggan, daftar tunggu, paket member |
| Barang & stok | `products`, `product_units`, `product_photos`, `product_batches`, `bundle_items`, `stock_moves`, `stock_opnames`, `opname_items`, `serial_units`, `warranty_claims` | Barang, satuan, foto, kedaluwarsa, paket bundel, stok opname, nomor seri, garansi |
| Pembelian | `suppliers`, `purchases`, `purchase_items`, `return_items`, `purchase_orders`, `purchase_order_items` | Barang masuk, retur, pesanan supplier (M10) |
| Titip jual | `consign_settlements`, `product_consignors` | Konsinyasi |
| Promo | `promos` | Promo & voucher (0.3.0) |
| Laundry | `laundry_orders`, `laundry_services`, `laundry_items`, `laundry_tasks`, `laundry_machines` | Laundry |
| Kos | `rooms`, `tenancies`, `rent_bills`, `bill_items`, `room_issues`, `room_prospects` | Sewa kos |
| Booking | `bookings`, `booking_services`, `booking_resources`, `booking_items` | Booking |
| Aset | `assets` | Aset & penyusutan |
| Karyawan | `users`, `attendance`, `payslips` | Pengguna, absensi, gaji & slip (0.4.0) |
| Sistem | `audit_log`, `shared_settings` | Log aktivitas, pengaturan bersama |
| Jadwal kerja | `work_schedules`, `holidays` | Jadwal kerja & hari libur (0.5.0, #156) |
| Akuntansi | `manual_journals`, `manual_journal_lines` | Jurnal manual (0.6.0, `alfandy/usahaku#281`) |
| Harga | `price_history` | Riwayat harga (0.6.0) |
| Warung & Kafe | `fnb_orders`, `fnb_order_lines` | Pesanan per meja, baris menu, status dapur/bar (0.8.0, #177) |
| Warung & Kafe | `recipe_items` | Resep menu: bahan dan takaran, dipakai mengurangi stok bahan saat menu siap (0.9.0, `alfandy/usahaku#320`, #185) |
| Warung & Kafe | `fnb_line_payments` | Pembayaran per porsi baris pesanan (pisah bayar, bayar campuran) (0.10.0, `alfandy/usahaku#321`, #185) |
| Rental Waktu | `rental_rates`, `rental_units`, `rental_packages`, `rental_sessions` | Rental Waktu (warnet, PS, billiard): tarif, unit, paket, sesi bertimer (0.11.0, `alfandy/usahaku#342`, #188) |
| Loker & Penitipan | `locker_types`, `locker_units`, `locker_items` | Loker dan penitipan barang: jenis, unit, barang titipan (0.11.0, `alfandy/usahaku#342`, #188) |
| Rental Waktu | `rental_items` | Jualan tambahan (minuman, snack) pada sesi rental (0.12.0, `alfandy/usahaku#346`, #189) |
| Loker & Penitipan | `locker_subs`, `locker_sub_bills` | Langganan bulanan loker: member dan iuran per bulan; kolom `locker_items.sub_id` (0.13.0, `alfandy/usahaku#351`, #190) |
| Parkiran | `parking_types`, `parking_subs`, `parking_sub_bills`, `parking_sessions` | Parkiran: jenis, langganan, tagihan langganan, sesi masuk/keluar (0.7.0, `alfandy/usahaku#295`, #174) |

Total 75 (52 + 2 dari 0.5.0 + 3 dari 0.6.0 + 4 dari 0.7.0 + 2 dari 0.8.0 + 1 dari 0.9.0 + 1 dari 0.10.0 + 7 dari 0.11.0 + 1 dari 0.12.0 + 2 dari 0.13.0 = 75; sama dengan `SYNC_TABLES` di tag `protocol-v0.13.0`, dijaga tes). Penyimpanan generik per `(kantor_id, tabel, id)`, jadi tabel baru tidak butuh migrasi. Kolom `users.base_salary` dan `users.commission_bp` (gaji pokok dan komisi) sudah ikut tabel `users` sejak absensi.

## B. Riwayat: protokol 0.5.0 (sudah diterima, lihat bagian A)

| Butir | Tabel / kolom | Fitur desktop | Status Center |
| :--- | :--- | :--- | :--- |
| `M13b-1` | tabel **`work_schedules`** (`user_id`, `weekdays`, `start`, `end`, `grace_min`) | Jadwal kerja per karyawan | Diterima sejak pin protokol 0.5.0 (#156); aktif setelah deploy |
| `M13b-1` | tabel **`holidays`** (`id`, `day`, `name`) | Hari libur usaha | Diterima sejak pin protokol 0.5.0 (#156); aktif setelah deploy |
| `M14b-1` | kolom `users.pay_type` (`bulanan`/`harian`), `users.daily_rate` | Gaji harian | Tidak perlu skema server; cukup didokumentasikan (tabel `users` sudah diterima) |
| `M14b-2` | nilai baru `users.pay_type = 'potong'` | Gaji bulanan potong tidak hadir | Sama seperti di atas |

Protokol 0.5.0 = 54 tabel, 0.6.0 = 57, 0.7.0 = 61. **Syarat sebelum merilis desktop dengan parkiran (0.7.0):** tag `protocol-v0.7.0` ada (sudah), pin server dinaikkan (sudah, #174), Center dideploy (**belum**).

## C. Direncanakan; belum tentu disinkronkan

Diputuskan per fitur saat Issue dibuat; kolom "Perlu Center" menunjukkan pekerjaan di repo ini.

| Butir | Tabel / kolom | Disinkronkan? | Perlu Center |
| :--- | :--- | :--- | :--- |
| `M29` prediksi stok | `suppliers.lead_days`, `products.pack_size`, pengaturan `restock_*` | ya (kolom di tabel yang ada) | tidak ada skema; dokumentasi saja |
| `M30` laporan pintar | tabel lokal `alerts` | **tidak** (dihitung per perangkat) | tidak ada |
| `M31` asisten usaha | pengaturan `assistant_mode`, kunci API | pengaturan lokal; kunci via keyring | opsional: penyedia AI lewat Center (keputusan terbuka) |
| `M32` pindai nota | tabel **`supplier_item_map`** (`supplier_id`, `nama_nota`, `product_id`) — tahap 3 | ya | protokol baru + deploy sebelum tahap 3 |
| Kios self-order | kolom `products.kiosk`; tahap 2: tabel pesanan kios | kolom ya; tabel pesanan ya (tahap 2) | protokol baru sebelum tahap 2 |
| WA otomatis | tabel `wa_outbox`, kolom `customers.no_wa`; endpoint kirim + kredensial gateway per usaha | `no_wa` ya; `wa_outbox` belum diputuskan | **endpoint & penyimpanan kredensial gateway di Center** (pekerjaan server) |
| Backup cloud | tabel server `backup_usaha`, berkas di `BACKUP_DIR` | **tidak** (bukan data bisnis) | **endpoint unggah/daftar/unduh/hapus** (pekerjaan server) |
| Pesanan antar | `held` (preferensi lokal) | **tidak** | tidak ada |

Daftar kerja server yang muncul dari tabel ini ditulis sebagai butir ROADMAP baru (`P57` ke atas) saat dikerjakan.

## D. Cara memperbarui registri

Setiap kali desktop menambah tabel atau kolom sinkron: tambahkan baris di bagian B (atau C bila belum pasti), sebut Issue pasangan, dan pindahkan ke bagian A saat protokol dan deploy Center selesai. Jumlah tabel di bagian A harus sama dengan `SYNC_TABLES` di tag protokol yang dipin.
