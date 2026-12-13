# Kebijakan Privasi (DRAF)

> **Draf untuk ditinjau pemilik dan, bila perlu, penasihat hukum sebelum rilis ke pelanggan.** Bukan nasihat hukum. Sesuaikan nama penyedia, kontak, dan lokasi server.

## Data yang kami simpan
- **Akun:** email dan hash kata sandi (kata sandi asli tidak pernah disimpan).
- **Lisensi:** hash serial, nama usaha di serial, tanggal berakhir, perangkat yang diaktifkan.
- **Data usaha yang disinkron dari aplikasi UsahaKu:** transaksi, pembayaran, barang, stok, dan data terkait lain dari tiap kantor. Dapat memuat nama pelanggan atau pemasok milik usaha Anda.

## Untuk apa
Hanya untuk mengaktifkan lisensi, menyinkronkan data antar perangkat, dan menampilkan laporan kepada pemilik usaha. Tidak dijual atau dibagikan ke pihak ketiga, kecuali penyedia hosting dan database yang menjalankan layanan ini.

## Siapa yang bisa melihat
- Pemilik hanya melihat data tenantnya sendiri.
- Penyedia (superadmin) dapat melihat data tenant lewat fitur *impersonate*, hanya untuk dukungan; setiap penggunaan dicatat (siapa, tenant, kapan).

## Penyimpanan dan keamanan
Data disimpan di PostgreSQL di `<lokasi server>`. Kata sandi di-hash (argon2), sesi dan token disimpan sebagai hash, koneksi memakai HTTPS. Cadangan dibuat berkala dan disimpan `<lama>`.

## Hak Anda
Anda dapat meminta salinan atau penghapusan data tenant Anda lewat `<kontak>`. Setelah lisensi berakhir, sinkron berhenti; data dihapus atas permintaan atau setelah `<lama>`.

## Perubahan
Perubahan kebijakan diumumkan lewat `<saluran>`.
