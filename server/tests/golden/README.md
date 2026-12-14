# Data golden paritas laporan

`paritas.json` berisi baris sinkron (`rows`, persis seperti yang dikirim aplikasi desktop lewat `central_push`)
dan angka acuan (`expected`) yang dihitung kode inti UsahaKu (`report`, `sales_chart`, `sales_by_product`,
`sales_by_user`, `tax_report`, `receivables_aging`, `supplier_debts`, `list_shifts`, `cash_balances`,
`opname_detail`, `laundry_report`, `laundry_wages`, `kos_report`, `booking_report`). Tes `angka_laporan_sama_dengan_aplikasi_desktop` memuat baris itu ke Central dan memastikan
angka tiap laporan sama.

Membuat ulang (di repo UsahaKu, setelah laporan atau skema aplikasi berubah):

1. Salin `generator.rs.txt` ke `crates/core/src/zz_golden.rs` dan tambahkan `#[cfg(test)] mod zz_golden;` di `lib.rs`.
2. `GOLDEN_SEED=<path>/seed.sql GOLDEN_OUT=<path>/paritas.json cargo test -p usahaku-core --lib zz_golden`
3. Hapus `zz_golden.rs` dan barisnya di `lib.rs` (jangan di-commit di UsahaKu), lalu salin `paritas.json` ke sini.
