<script setup lang="ts">
import { Button } from '@idds/vue'

// role = peran sesi; impersonasi = sedang "Lihat sebagai" (bagian superadmin disembunyikan karena menunya tidak tersedia).
defineProps<{ role: 'owner' | 'superadmin'; impersonasi: boolean }>()
defineEmits<{ tutup: [] }>()
</script>

<template>
  <main class="mx-auto flex max-w-3xl flex-col gap-5 px-4 py-6 lg:px-8" data-testid="panduan">
    <header class="flex items-center justify-between">
      <h1 class="text-2xl font-semibold">Panduan</h1>
      <Button hierarchy="secondary" @click="$emit('tutup')">Kembali</Button>
    </header>

    <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-masuk">
      <h2 id="p-masuk" class="text-lg font-semibold">1. Masuk</h2>
      <p>Buka alamat server pusat di peramban, isi <strong>email</strong> dan <strong>kata sandi</strong>, lalu tekan <strong>Masuk</strong>. Akun pemilik dibuatkan oleh penjual aplikasi dengan kata sandi sementara; ganti segera setelah masuk pertama kali.</p>
      <figure><img src="/panduan/masuk.png" alt="Halaman Masuk dengan isian email dan kata sandi" class="rounded border" /></figure>
      <p class="text-sm text-muted-foreground">Bila muncul "Terlalu banyak percobaan", tunggu beberapa menit lalu coba lagi. Lupa kata sandi? Hubungi pemilik usaha atau superadmin untuk mereset kata sandi.</p>
    </section>

    <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-sandi">
      <h2 id="p-sandi" class="text-lg font-semibold">2. Keamanan akun: kata sandi dan verifikasi dua langkah</h2>
      <p>Tekan <strong>Keamanan akun</strong> di sidebar (di ponsel: tab <strong>Lainnya</strong>). Halaman ini berisi tiga bagian: <strong>Ganti kata sandi</strong>, <strong>Tampilan</strong>, dan <strong>Verifikasi dua langkah</strong>.</p>
      <h3 class="font-medium">Ganti kata sandi</h3>
      <p>Isi kata sandi lama, kata sandi baru (minimal 8 karakter, harus berbeda), dan ulangi kata sandi baru, lalu <strong>Simpan</strong>. Setelah diganti, perangkat lain yang masih masuk dengan akun ini otomatis keluar.</p>
      <figure><img src="/panduan/ganti-sandi.png" alt="Formulir ganti kata sandi" class="rounded border" /></figure>
      <h3 class="font-medium">Tampilan: tema dan bahasa</h3>
      <p>Pilih <strong>Tema</strong> <strong>Terang</strong>, <strong>Gelap</strong>, atau <strong>Ikuti sistem</strong> (mengikuti pengaturan perangkat), dan <strong>Bahasa</strong> <strong>Indonesia</strong> atau <strong>English</strong>. Pilihan tersimpan di peramban ini dan juga tersedia di halaman Masuk. Bahasa English baru mencakup kerangka aplikasi (menu, header, dan halaman Masuk); halaman lain tetap berbahasa Indonesia.</p>
      <h3 class="font-medium">Menyalakan verifikasi dua langkah (2FA)</h3>
      <p>Dengan verifikasi dua langkah, masuk butuh kata sandi <em>dan</em> kode 6 digit dari aplikasi di ponsel Anda. Kodenya berganti setiap 30 detik, jadi orang yang mengetahui kata sandi Anda tetap tidak bisa masuk. Disarankan untuk semua akun, terutama superadmin.</p>
      <ol class="list-decimal pl-6">
        <li>Pasang aplikasi autentikator gratis di ponsel: <strong>Google Authenticator</strong>, <strong>Microsoft Authenticator</strong>, atau <strong>Aegis</strong>.</li>
        <li>Di halaman <strong>Keamanan akun</strong>, tekan <strong>Siapkan verifikasi dua langkah</strong>. Kode QR muncul.</li>
        <li>Di aplikasi autentikator, pilih tambah akun lalu pindai kode QR itu. Kamera tidak bisa memindai? Ketik kunci huruf yang tampil di bawah kode QR.</li>
        <li>Aplikasi menampilkan kode 6 digit. Ketik kode itu di isian <strong>Kode 6 digit</strong>, lalu tekan <strong>Aktifkan</strong>. Status berubah menjadi <strong>Aktif</strong>, dan akun ini otomatis keluar dari perangkat lain.</li>
      </ol>
      <figure><img src="/panduan/dua-langkah.png" alt="Kartu Verifikasi dua langkah: langkah memindai kode QR (disamarkan di gambar ini), kunci teks, isian Kode 6 digit, serta tombol Aktifkan dan Batal" class="rounded border" /></figure>
      <h3 class="font-medium">Kode cadangan</h3>
      <p>Tepat setelah verifikasi dua langkah aktif, muncul daftar <strong>kode cadangan</strong>. Kode ini hanya tampil sekali: cetak atau tekan <strong>Unduh .txt</strong> dan simpan di tempat aman. Bila ponsel hilang, ketik salah satu kode cadangan di langkah kode saat masuk. Tiap kode hanya bisa dipakai sekali; <strong>Sisa kode cadangan</strong> tampil di halaman ini. Hampir habis? Ketik kode dari aplikasi autentikator lalu tekan <strong>Buat kode cadangan baru</strong>; kode lama tidak berlaku lagi.</p>
      <h3 class="font-medium">Masuk setelah verifikasi dua langkah aktif</h3>
      <p>Isi email dan kata sandi seperti biasa. Halaman berikutnya meminta <strong>Kode verifikasi</strong>: buka aplikasi autentikator, ketik kode 6 digit untuk akun ini, lalu tekan <strong>Verifikasi</strong>. Kode selalu salah? Pastikan jam ponsel diatur otomatis. Halaman kode berlaku 5 menit; setelah 5 kode salah, tunggu sekitar 15 menit lalu masuk lagi dari awal.</p>
      <h3 class="font-medium">Mematikan atau pindah ponsel</h3>
      <p>Di <strong>Keamanan akun</strong>, ketik kode dari aplikasi autentikator di isian <strong>Kode dari aplikasi autentikator</strong>, lalu tekan <strong>Matikan verifikasi dua langkah</strong>. Kode diminta supaya orang yang hanya tahu kata sandi Anda tidak bisa mematikannya. Ganti ponsel dan yang lama masih ada? Matikan dengan kode dari ponsel lama, lalu siapkan lagi di ponsel baru.</p>
      <h3 class="font-medium">Ponsel hilang atau aplikasi terhapus</h3>
      <ul class="list-disc pl-6">
        <li>Masih punya <strong>kode cadangan</strong>? Masuk dengan salah satunya, lalu matikan dan siapkan ulang verifikasi dua langkah di ponsel baru.</li>
        <li><strong>Pemilik dan manajer</strong>: hubungi superadmin (penyedia aplikasi). Setelah memastikan itu memang Anda, superadmin menekan <strong>Reset 2FA</strong> pada akun Anda di menu <strong>Pengguna</strong>. Anda lalu bisa masuk dengan kata sandi saja; segera siapkan verifikasi dua langkah lagi.</li>
        <li><strong>Akun superadmin</strong> direset oleh pengelola server dengan perintah <code>usaha-pusat reset-2fa &lt;email&gt;</code> (lihat README bagian Deploy ke Fly.io).</li>
      </ul>
    </section>

    <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-laporan">
      <h2 id="p-laporan" class="text-lg font-semibold">3. Membaca laporan (pemilik)</h2>
      <p>Setelah masuk, pemilik langsung melihat laporan usahanya. Tekan <strong>Filter</strong> untuk mengatur <strong>tanggal</strong> (rentang maksimal setahun) dan memilih <strong>kantor</strong>, lalu <strong>Terapkan</strong>. Filter yang aktif tampil sebagai chip yang bisa dilepas satu per satu, dan <strong>Bersihkan semua</strong> mengembalikan ke bawaan (bulan ini, semua kantor). Daftar panjang dipecah 10 baris per halaman; pakai tombol <strong>Daftar</strong> atau <strong>Kartu</strong> untuk mengganti tampilan.</p>
      <ul class="list-disc pl-6">
        <li><strong>Kartu di atas</strong>: pemasukan (beserta jumlah transaksi), pengeluaran, laba kotor penjualan, dan piutang pelanggan. Angkanya sama dengan Dasbor di aplikasi UsahaKu. Kartu laundry belum diambil, jadwal booking hari ini, dan tagihan sewa belum lunas muncul bila ada isinya.</li>
        <li><strong>Omzet per hari</strong>: grafik batang penjualan harian pada rentang itu.</li>
        <li><strong>Pemasukan per modul</strong>, <strong>5 barang terlaris</strong> (jumlah terjual dan omzet), dan <strong>Stok menipis</strong> (stok sama dengan atau di bawah minimum, berwarna merah).</li>
        <li><strong>Data terakhir tersinkron</strong>: kapan tiap kantor terakhir mengirim data. Laporan hanya sebaru data yang sudah dikirim aplikasi di kantor.</li>
      </ul>
      <figure><img src="/panduan/laporan.png" alt="Dasbor pemilik dengan filter periode, kartu pemasukan, pengeluaran, laba kotor, piutang, dan grafik omzet" class="rounded border" /></figure>
      <p>Menu <strong>Laporan keuangan</strong> memuat tab: <strong>Laba rugi</strong> (penjualan, retur, harga pokok, biaya usaha; urutan dan posnya sama dengan laporan di aplikasi desktop), <strong>Transaksi</strong> (200 terbaru), <strong>Pembelian</strong>, <strong>Piutang pelanggan</strong>, <strong>Utang supplier</strong> (dikelompokkan umur 0–30, 31–60, dan di atas 60 hari), <strong>Arus kas</strong>, <strong>Saldo kas</strong>, <strong>Per barang</strong>, <strong>Per kategori</strong>, <strong>Jam ramai</strong>, <strong>Kasir &amp; shift</strong>, <strong>Pajak</strong>, dan <strong>Kerugian barang</strong>. Semuanya dari data yang sudah dikirim aplikasi di kantor. Bila akun Anda memegang lebih dari satu usaha, filter <strong>Usaha</strong> muncul: pilih <em>Semua usaha (gabungan)</em> untuk menjumlahkan laporan semua usaha, atau satu usaha saja. Serial dan sambungan sinkron tetap terpisah per usaha. Perbandingan antar kantor ada di Penjualan → Per kantor dan menu <strong>Analisis</strong>. Tab <strong>Kasir &amp; shift</strong> juga memuat tabel <strong>Selisih kas per kasir</strong>: shift dikelompokkan per kasir yang membuka shift, dengan jumlah shift, shift yang selisih, total kurang, dan total lebih, sehingga terlihat siapa yang paling sering selisih uang laci. Tab <strong>Laundry</strong> (omzet, pesanan express dan terlambat, kilo, upah borongan karyawan), <strong>Sewa kos</strong> (sewa diterima, ditagih, belum dibayar, per kamar), dan <strong>Booking</strong> (jadwal selesai, batal, tidak datang, per kapster dan layanan) angkanya sama dengan laporan di aplikasi desktop. Menu <strong>Jurnal umum</strong> memuat <strong>Jurnal umum</strong>, <strong>Buku besar</strong> (pilih akun), dan <strong>Neraca saldo</strong> yang dihitung dari nota, pembayaran, stok, shift, dan jurnal penyesuaian. Tab <strong>Warung &amp; Kafe</strong> merekap pesanan meja, omzet, per meja, dan menu terlaris. Menu <strong>Parkiran</strong> (juga tab di Laporan keuangan; daftar karcis menampilkan foto kendaraan bila kantor memakai penyimpanan gambar)  (kendaraan keluar per jenis, langganan, karcis hilang, denda, iuran langganan, yang masih di dalam) dan <strong>Jurnal manual</strong> (jurnal penyesuaian beserta status dibalik) juga sama dengan aplikasi desktop.</p>
      <h3 class="font-medium">Menu Analisis</h3>
      <p>Menu <strong>Analisis</strong> memakai filter periode dan kantor yang sama, dengan tiga tab:</p>
      <ul class="list-disc pl-6">
        <li><strong>Antar kantor</strong>: penjualan, jumlah nota, rata-rata nota, retur, jumlah shift, shift dengan selisih kas, dan kas kurang per kantor, beserta grafik penjualan bila kantornya lebih dari satu.</li>
        <li><strong>Pelanggan</strong>: jumlah pelanggan terdaftar dan yang belanja pada periode, <strong>20 pelanggan dengan belanja terbanyak</strong>, serta pelanggan yang <strong>lama tidak kembali</strong> (lebih dari 30 hari sejak belanja terakhir) beserta teleponnya untuk dihubungi.</li>
        <li><strong>Prediksi stok habis</strong>: perkiraan = stok sekarang ÷ rata-rata terjual per hari pada periode filter. Hanya barang yang laku pada periode itu; yang paling cepat habis tampil paling atas.</li>
      </ul>
    </section>

    <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-ekspor">
      <h2 id="p-ekspor" class="text-lg font-semibold">4. Unduh CSV (Excel) dan cetak PDF</h2>
      <p>Menu <strong>Jadwal kerja</strong> menampilkan hari dan jam kerja tiap karyawan (dengan nama hari dan toleransi keterlambatan) serta hari libur usaha. Menu <strong>Absensi dan gaji</strong> memilih bulan lalu menampilkan per karyawan: hari wajib (menurut jadwal kerja, tanpa hari libur, bulan berjalan sampai kemarin), hadir, terlambat, tidak hadir, serta slip gaji (gaji pokok, komisi, bonus, potongan, total, dan status dibayar). Karyawan tanpa jadwal kerja tidak punya hari wajib. Keduanya hanya untuk dilihat; ubah lewat aplikasi UsahaKu.</p>
      <p>Menu <strong>Pesanan pembelian</strong> (jumlah dipesan, diterima, belum diterima, dan nilai per pesanan ke pemasok), <strong>Member</strong> (saldo, poin, dan paket aktif per pelanggan member), <strong>Promo</strong> (aturan promo dan voucher), serta <strong>Pinjaman dan aset</strong> (sisa pokok dan cicilan berikut, penyusutan aset, dan biaya berulang) menampilkan data dari aplikasi UsahaKu. Semuanya hanya untuk dilihat.</p>
      <p>Menu <strong>Produk</strong> menampilkan foto barang bila kantor memakai penyimpanan gambar S3 atau WebDAV di aplikasi UsahaKu dan versi aplikasinya sudah mengirim pengaturan penyimpanan ke Center. Foto dibaca langsung dari penyimpanan Anda, tidak disalin ke server Center. Sebaiknya berikan kunci akses khusus baca. Tanpa pengaturan itu, kolom foto tidak muncul.</p>
      <p>Tombol <strong>Unduh CSV (Excel)</strong> dan <strong>Cetak / simpan PDF</strong> ada di bagian atas halaman <strong>Penjualan</strong>, <strong>Kas</strong>, <strong>Stok</strong>, <strong>Produk</strong>, <strong>Pelanggan</strong>, <strong>Laporan keuangan</strong>, dan <strong>Semua data</strong> (juga Data keuangan, Pembelian, Laundry, Kos dan sewa, Booking, Jadwal kerja, dan Absensi dan gaji).</p>
      <ol class="list-decimal pl-6">
        <li>Atur dulu <strong>Filter</strong> (tanggal, usaha, kantor) dan pencarian sampai tabel berisi data yang Anda inginkan.</li>
        <li>Tekan <strong>Unduh CSV (Excel)</strong>. Berkas <code>.csv</code> terunduh dan bisa dibuka di Excel, Google Sheets, atau LibreOffice. Yang diunduh adalah semua baris sesuai filter, bukan hanya halaman yang tampil.</li>
        <li>Di <strong>Semua data</strong>, seluruh tabel sesuai filter diambil dari server (sampai 50.000 baris). Tombolnya menampilkan <strong>Menyiapkan…</strong> sebentar; tunggu sampai berkas terunduh.</li>
        <li>Untuk kertas atau PDF, tekan <strong>Cetak / simpan PDF</strong>. Di jendela cetak, pilih printer, atau pilih <strong>Simpan sebagai PDF</strong> sebagai tujuan. Hasil cetak diawali nama usaha dan waktu cetak.</li>
      </ol>
      <p>Di Laporan keuangan, tab <strong>Laba rugi</strong> hanya bisa dicetak; tab lainnya bisa diunduh dan dicetak. Hasil cetak Laporan keuangan diberi kop: nama laporan, usaha, kantor, dan periode.</p>
      <p><strong>Contoh: PDF laba rugi bulanan.</strong> Buka <strong>Laporan keuangan</strong>, tekan <strong>Filter</strong>, pilih <strong>Bulan ini</strong> atau atur tanggal awal dan akhir bulan yang diinginkan, lalu <strong>Terapkan</strong>. Buka tab <strong>Laba rugi</strong>, tekan <strong>Cetak / simpan PDF</strong>, dan pilih <strong>Simpan sebagai PDF</strong>.</p>
      <p v-if="role === 'owner'"><strong>Unduh seluruh data usaha</strong> (hanya pemilik): buka <strong>Pengaturan usaha</strong> lalu tekan <strong>Unduh data usaha (.json)</strong>. Satu berkas JSON berisi semua kantor dan semua data yang sudah dikirim UsahaKu (produk, transaksi, pelanggan, stok, dan lainnya), untuk arsip atau dibawa ke sistem lain. Setiap unduhan dicatat di audit log.</p>
      <p v-if="role === 'superadmin' && !impersonasi">Superadmin: kedua tombol juga ada di <strong>Perlu perhatian</strong>, <strong>Riwayat sinkron</strong>, dan <strong>Audit log</strong>.</p>
    </section>

    <section v-if="role === 'owner'" class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-perhatian">
      <h2 id="p-perhatian" class="text-lg font-semibold">5. Perlu perhatian</h2>
      <p>Ikon <strong>lonceng</strong> di bilah atas menampilkan angka merah: jumlah hal yang perlu Anda tindak lanjuti. Tekan lonceng, atau menu <strong>Perlu perhatian</strong> di sidebar, untuk melihat daftarnya. Daftar dihitung ulang setiap halaman dibuka; tekan <strong>Muat ulang</strong> untuk memperbaruinya. Bila semuanya beres, tampil "Tidak ada yang perlu diperhatikan. Semua aman."</p>
      <ul class="list-disc pl-6">
        <li><strong>Stok menipis</strong>: barang yang stoknya sama dengan atau di bawah stok minimum, per kantor. Tekan <strong>Lihat stok</strong> untuk membuka menu Stok yang sudah tersaring ke barang menipis di kantor itu.</li>
        <li><strong>Sinkron terlambat</strong>: kantor yang lebih dari 24 jam tidak mengirim data, sehingga laporannya belum terbaru. Pastikan komputer kasir di kantor itu menyala, tersambung internet, dan UsahaKu terbuka. Tekan <strong>Lihat kantor</strong> untuk membuka menu Kantor.</li>
        <li><strong>Selisih uang laci</strong>: shift kasir 7 hari terakhir yang uang lacinya saat tutup shift tidak sama dengan yang seharusnya (kurang atau lebih). Tekan <strong>Lihat shift</strong> untuk membuka Laporan keuangan → <strong>Kasir &amp; shift</strong> pada tanggal itu, lalu tanyakan ke kasir yang bertugas.</li>
      </ul>
      <figure><img src="/panduan/perhatian.png" alt="Halaman Perlu perhatian pemilik: lonceng berangka 2 di bilah atas, catatan Sinkron terlambat dengan tombol Lihat kantor, dan catatan Stok menipis dengan tombol Lihat stok" class="rounded border" /></figure>
      <p>Pemilik juga menerima daftar yang sama lewat <strong>email ringkasan harian</strong> sekitar pukul 07.00 WIB, bila superadmin sudah mengatur email (SMTP) dan menyalakan ringkasan harian. Email hanya dikirim bila ada isinya.</p>
    </section>

    <template v-if="role === 'superadmin' && !impersonasi">
      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-tenant">
        <h2 id="p-tenant" class="text-lg font-semibold">5. Superadmin: tenant dan serial</h2>
        <p>Buka <strong>Tenant</strong> di sidebar, lalu <strong>Kelola</strong> pada tenant, untuk mengelola usaha dan lisensinya (tab Ringkasan, Pengguna, Kantor, Serial, dan Sinkron). Satu akun pemilik bisa memegang beberapa usaha: centang <strong>Pemilik sudah punya akun</strong> saat membuat tenant, atau pakai <strong>Hubungkan akun pemilik yang sudah ada</strong> di Detail tenant → Pengguna. Serial dan kredensial sinkron tetap diatur per tenant. Tab <strong>Ringkasan</strong> pada Detail tenant menampilkan omzet, transaksi, dan kas bulan ini sebagai pratinjau cepat.</p>
        <ol class="list-decimal pl-6">
          <li><strong>Membuat tenant</strong>: tekan <strong>Tambah tenant</strong>, isi nama usaha, email pemilik, dan kata sandi sementara (minimal 8 karakter), lalu <strong>Buat tenant</strong>. Berikan email dan kata sandi itu ke pelanggan.</li>
          <li><strong>Membuat serial</strong>: buka tab <strong>Serial</strong> pada tenant, tekan <strong>Buat serial</strong>, isi nama di serial, tanggal berakhir, dan maksimum perangkat, lalu <strong>Buat serial</strong>. Serial langsung terdaftar dan hanya tampil sekali: salin untuk pelanggan. Kartu ini butuh <code>KUNCI_PENERBIT_SERIAL</code> di server.</li>
          <li><strong>Mendaftarkan serial</strong> yang dibuat di luar web: di tab <strong>Serial</strong> tempel serial <code>UK1.…</code> yang dibuat dengan alat <code>buat-serial</code>, atur maksimum perangkat, lalu <strong>Daftarkan serial</strong>. Server hanya menyimpan sidik jarinya, bukan teks serial.</li>
          <li><strong>Mencabut serial</strong>: tekan <strong>Cabut</strong> di daftar serial dan setujui konfirmasinya. Perangkat yang terikat tidak bisa aktivasi atau sinkron lagi; data yang sudah tersinkron tetap ada.</li>
          <li><strong>Menonaktifkan tenant</strong>: di daftar Tenant tekan <strong>Nonaktifkan</strong> dan setujui konfirmasinya. Tenant nonaktif tidak tampil bagi pemiliknya, tidak menerima sinkron, dan tidak ikut laporan; datanya tetap tersimpan. Tekan <strong>Aktifkan</strong> untuk memulihkannya. Kolom <strong>Status</strong> menunjukkan Aktif atau Nonaktif.</li>
          <li><strong>Paket langganan</strong>: di tab <strong>Ringkasan</strong> pada Detail tenant, isi <strong>Nama paket</strong>, <strong>Batas kantor</strong> (kosong = tanpa batas), dan <strong>Berlaku sampai</strong> (kosong = tanpa batas waktu), lalu <strong>Simpan paket</strong>. Bila jumlah kantor sudah mencapai batas atau paket sudah berakhir, kantor baru ditolak (tombol Tambah kantor maupun aktivasi perangkat yang membuat kantor). Kantor yang sudah ada tetap sinkron dan laporan tetap bisa dibuka. Superadmin dan pemilik diberi tahu 14 hari sebelum paket berakhir, dan sekali lagi saat sudah berakhir.</li>
          <li><strong>Unduh data tenant</strong>: di tab Ringkasan tekan <strong>Unduh semua data usaha (.json)</strong> untuk mengambil seluruh data tenant itu (sama dengan unduhan pemilik).</li>
          <li><strong>Menghapus tenant</strong>: tombol <strong>Hapus</strong> hanya muncul untuk tenant yang belum berdata (belum pernah menerima data sinkron, dan belum punya kantor atau belum punya serial), misalnya tenant yang salah dibuat. Penghapusan tidak bisa dibatalkan; akun pemiliknya hanya dinonaktifkan, tidak dihapus. Tenant yang sudah berdata cukup dinonaktifkan.</li>
        </ol>
        <figure><img src="/panduan/superadmin.png" alt="Halaman Tenant superadmin: daftar tenant dengan kolom Status serta tombol Kelola, Lihat sebagai, dan Nonaktifkan" class="rounded border" /></figure>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-lihat">
        <h2 id="p-lihat" class="text-lg font-semibold">6. Superadmin: Lihat sebagai pemilik</h2>
        <p>Tekan <strong>Lihat sebagai</strong> di samping pemilik untuk membuka laporan tenant itu selama 1 jam. Di atas halaman muncul spanduk kuning; tekan <strong>Berhenti</strong> untuk kembali ke akun superadmin. Setiap kali dimulai, kejadiannya tercatat di audit log, dan selama mode ini kata sandi pemilik tidak bisa diubah.</p>
        <figure><img src="/panduan/lihat-sebagai.png" alt="Spanduk kuning 'Anda melihat sebagai' di atas Dasbor tenant, dengan tombol Berhenti" class="rounded border" /></figure>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-sinkron">
        <h2 id="p-sinkron" class="text-lg font-semibold">7. Superadmin: sinkron laporan UsahaKu</h2>
        <p>Buka <strong>Tenant</strong>, tekan <strong>Kelola</strong> pada tenant, lalu buka tab <strong>Sinkron</strong>. Bila kartu menampilkan "belum diaktifkan", isi <code>KUNCI_ENKRIPSI_SINKRON</code> di server (<code>openssl rand -hex 32</code>) dan jalankan ulang server.</p>
        <ol class="list-decimal pl-6">
          <li>Tekan <strong>Tampilkan Secret Key</strong> untuk melihat kunci usaha (<strong>Buat ulang</strong> bila bocor; semua desktop harus diisi kunci baru). Tekan <strong>Tambah kantor</strong> bila kantornya belum ada.</li>
          <li>Pilih kantor, isi label, tekan <strong>Buat Personal Token</strong>. Token hanya tampil sekali: salin atau tekan <strong>Unduh panduan PDF</strong> (<strong>Unduh panduan PDF</strong>, pilih Simpan sebagai PDF) untuk diberikan ke pemilik. Token lupa? Cabut lalu buat baru.</li>
          <li>Pemilik membuka UsahaKu desktop → <strong>Pengaturan → Backup &amp; sinkron → Server pusat</strong>, mengisi alamat HTTPS, Secret Key, dan Personal Token, lalu <strong>Hubungkan</strong>. Data terkirim otomatis saat ada internet.</li>
          <li>Satu kantor hanya menerima satu database. Bila komputer diganti atau rusak, tekan <strong>Lepas ikatan</strong> pada kantor itu, lalu sambungkan ulang.</li>
        </ol>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-pantau">
        <h2 id="p-pantau" class="text-lg font-semibold">8. Superadmin: dasbor, riwayat, dan perangkat sinkron</h2>
        <ul class="list-disc pl-6">
          <li><strong>Dasbor</strong>: kartu <strong>Perlu perhatian</strong> menampilkan serial kedaluwarsa atau segera berakhir, kantor yang tidak sinkron lebih dari 24 jam, dan token yang segera berakhir. Di bawahnya jumlah tenant, serial aktif atau hampir habis, kantor terhubung, serta sinkron yang terlambat lebih dari 24 jam. Daftar serial yang segera berakhir ada di bawahnya.</li>
          <li><strong>Riwayat sinkron</strong>: 200 pengiriman terakhir dengan jumlah data diterima, dilewati (sudah ada), dan ditolak. Angka ditolak berwarna merah; periksa versi UsahaKu di kantor itu.</li>
          <li><strong>Perangkat sinkron</strong>: database desktop yang terikat ke tiap kantor. Tekan <strong>Lepas ikatan</strong> bila komputer diganti atau rusak.</li>
        </ul>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-audit">
        <h2 id="p-audit" class="text-lg font-semibold">9. Superadmin: audit log</h2>
        <p>Menu <strong>Audit log</strong> di sidebar superadmin mencatat siapa melakukan apa dan kapan (login, ganti kata sandi, tenant, serial, impersonate, aktivasi perangkat). Pilih aksi di filter untuk menyaring. Kata sandi dan teks serial tidak pernah dicatat.</p>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-pengguna">
        <h2 id="p-pengguna" class="text-lg font-semibold">10. Superadmin: menu Pengguna</h2>
        <p>Menu <strong>Pengguna</strong> memuat semua akun pemilik dan manajer dari semua tenant. Cari dengan email atau nama usaha, atau saring menurut peran. Kolom <strong>2FA</strong> menunjukkan apakah akun sudah menyalakan verifikasi dua langkah. Tombol di kolom Aksi:</p>
        <ul class="list-disc pl-6">
          <li><strong>Reset kata sandi</strong>: untuk pengguna yang lupa kata sandi. Isi kata sandi sementara (minimal 8 karakter), tekan <strong>Reset dan akhiri sesi</strong>, lalu sampaikan kata sandi itu secara pribadi dan minta segera diganti.</li>
          <li><strong>Nonaktifkan</strong>: akun tidak bisa masuk lagi dan semua sesinya diakhiri, tetapi tidak dihapus. Tekan <strong>Aktifkan</strong> untuk memulihkannya. Akun yang tenantnya sudah dihapus tampil dengan keterangan "Tanpa tenant" supaya tetap bisa diaktifkan lagi.</li>
          <li><strong>Reset 2FA</strong> (hanya muncul bila verifikasi dua langkah akun itu aktif): untuk pengguna yang kehilangan ponsel atau aplikasi autentikatornya. Pastikan dulu identitasnya, misalnya lewat telepon ke nomor yang sudah Anda kenal. Setelah direset, akun masuk dengan kata sandi saja sampai pemiliknya menyiapkan verifikasi dua langkah lagi. Akun superadmin tidak ada di menu ini; direset dari server dengan <code>usaha-pusat reset-2fa &lt;email&gt;</code>.</li>
        </ul>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-sistem">
        <h2 id="p-sistem" class="text-lg font-semibold">11. Superadmin: pengaturan sistem</h2>
        <p>Menu <strong>Pengaturan sistem</strong> berlaku untuk semua tenant dan langsung aktif tanpa menjalankan ulang server. Isinya tiga tab:</p>
        <ul class="list-disc pl-6">
          <li><strong>Umum</strong>: kunci penerbit serial (untuk tombol Buat serial) dan rentang versi skema UsahaKu yang diterima saat sinkron.</li>
          <li><strong>Aplikasi</strong>: identitas yang tampil di halaman Masuk, Landing page, sidebar, judul tab, dan ikon tab peramban. Isi <strong>Nama aplikasi</strong> (maksimal 60 karakter) dan <strong>Deskripsi singkat</strong> (maksimal 200 karakter), lalu <strong>Simpan</strong>. Untuk logo, tekan <strong>Unggah logo</strong> (atau <strong>Ganti logo</strong>) dan pilih berkas PNG, JPEG, WebP, atau SVG paling besar 512 KB. <strong>Hapus logo</strong> mengembalikan ikon bawaan.</li>
          <li><strong>Email (SMTP)</strong>: server email untuk atur ulang kata sandi lewat email dan ringkasan harian sekitar 07.00 WIB.</li>
        </ul>
        <h3 class="font-medium">Sistem &amp; log</h3>
        <p>Menu <strong>Sistem &amp; log</strong> dibagi lima tab:</p>
        <ul class="list-disc pl-5">
          <li><strong>Ringkasan</strong>: versi, waktu menyala, memori, dan jumlah galat/peringatan 24 jam.</li>
          <li><strong>Grafik</strong>: CPU, memori, disk, dan koneksi database satu jam terakhir, diperbarui tiap 5 detik. Tekan <strong>Jeda</strong>/<strong>Putar</strong> untuk menghentikan atau melanjutkan. Garis <strong>hijau</strong> batas aman dan garis <strong>merah</strong> batas bahaya (CPU 60/85 %, memori 70/90 %, disk 75/90 %, koneksi database setengah/90 % batas). Nilai di atas garis merah perlu segera diperiksa.</li>
          <li><strong>Log</strong>: log server bergaya Laravel (waktu, tingkat, pesan). Klik satu baris untuk melihat detail: konteks, lokasi kode, dan <em>stack trace</em> bila ada (misalnya panic). Tombol <strong>Unduh .log</strong> menyimpan berkas <code>usaha-pusat.log</code> untuk diperiksa atau dikirim ke pengembang.</li>
          <li><strong>Database</strong>: versi, ukuran, koneksi (dan batasnya), kueri lama, rasio cache, dan tabel terbesar.</li>
          <li><strong>Cadangan</strong>: unduh cadangan database (<code>.dump</code>), unduh salah satu dari 7 cadangan otomatis harian, dan pulihkan dari cadangan.</li>
          <li><strong>Email peringatan</strong>: bila SMTP aktif, superadmin mendapat email saat ada galat server atau CPU/memori/disk di atas garis merah selama 3 menit (paling sering sekali sejam per jenis).</li>
        </ul>
        <p>Untuk memulihkan, di tab <strong>Cadangan</strong> pilih berkas <code>.dump</code>, ketik <code>PULIHKAN</code>, tekan <strong>Pulihkan database</strong>, lalu setujui konfirmasinya. <strong>Seluruh data sekarang diganti</strong> isi cadangan dalam satu transaksi; data yang masuk setelah cadangan dibuat hilang, jadi unduh cadangan terbaru dulu bila ragu. Bila berkas rusak, database tidak berubah. Setelah dipulihkan, Anda mungkin perlu masuk lagi.</p>
        <figure><img src="/panduan/aplikasi.png" alt="Pengaturan sistem tab Aplikasi: isian Nama aplikasi dan Deskripsi singkat, tombol Simpan, serta bagian Logo dengan tombol Unggah logo" class="rounded border" /></figure>
      </section>
    </template>

    <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-aplikasi">
      <h2 id="p-aplikasi" class="text-lg font-semibold">Menghubungkan aplikasi UsahaKu (sinkron laporan)</h2>
      <p>Sinkron bersifat opsional. Kasir tetap berjalan penuh tanpa internet dan tanpa sambungan ke server ini. Bila disambungkan, UsahaKu mengirim data di latar belakang saat ada internet sehingga laporan bisa dibuka di sini.</p>
      <h3 class="font-medium">Yang Anda butuhkan</h3>
      <p>Penyedia aplikasi (superadmin) memberi Anda <strong>lembar serah terima</strong> berisi alamat server, <strong>Secret Key</strong> usaha, dan <strong>Personal Token</strong> kantor. Simpan lembar itu di tempat aman dan jangan dibagikan.</p>
      <h3 class="font-medium">Langkah di UsahaKu desktop</h3>
      <ol class="list-decimal pl-6">
        <li>Masuk sebagai pemilik, buka <strong>Pengaturan → Backup &amp; sinkron → Server pusat</strong>.</li>
        <li>Isi <strong>alamat server</strong> (diawali <code>https://</code>), <strong>Secret Key</strong>, dan <strong>Personal Token</strong> dari lembar.</li>
        <li>Tekan <strong>Hubungkan</strong>. Bila berhasil, nama usaha dan kantor tampil. Data lama ikut terkirim bertahap.</li>
        <li>Buka laporan di situs ini setelah beberapa menit. Kartu <strong>Data terakhir tersinkron</strong> menunjukkan kapan kantor terakhir mengirim.</li>
      </ol>
      <h3 class="font-medium">Aturan penting</h3>
      <ul class="list-disc pl-6">
        <li><strong>Satu kantor hanya untuk satu database.</strong> Memasang kredensial yang sama di komputer lain, atau di salinan database, ditolak ("Kantor ini sudah terhubung ke database lain").</li>
        <li><strong>Ganti atau rusaknya komputer:</strong> minta superadmin menekan <strong>Lepas ikatan</strong> untuk kantor itu, lalu sambungkan ulang di komputer baru.</li>
        <li><strong>Token hilang:</strong> token lama tidak bisa dilihat lagi. Minta superadmin mencabutnya dan menerbitkan yang baru.</li>
        <li>Tombol <strong>Putuskan</strong> di desktop hanya menghapus kredensial dari komputer itu; ikatan di server tetap sampai dilepas superadmin.</li>
      </ul>
      <h3 class="font-medium">Bila gagal</h3>
      <ul class="list-disc pl-6">
        <li><strong>"Kredensial sinkron tidak valid"</strong>: token dicabut, atau Secret Key/token salah ketik. Periksa lembar atau minta token baru.</li>
        <li><strong>"Kantor sudah terhubung ke database lain"</strong>: minta superadmin melepas ikatan.</li>
        <li><strong>"Sinkron laporan belum diaktifkan di server"</strong>: superadmin perlu mengaktifkan fitur di server.</li>
        <li><strong>"Terlalu banyak permintaan"</strong>: tunggu beberapa menit, aplikasi mencoba lagi sendiri.</li>
      </ul>
    </section>
  </main>
</template>
