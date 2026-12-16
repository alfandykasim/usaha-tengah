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
      <p class="text-sm text-gray-600">Bila muncul "Terlalu banyak percobaan", tunggu beberapa menit lalu coba lagi. Lupa kata sandi? Hubungi pemilik usaha atau superadmin untuk mereset kata sandi.</p>
    </section>

    <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-sandi">
      <h2 id="p-sandi" class="text-lg font-semibold">2. Ganti kata sandi dan verifikasi dua langkah</h2>
      <p>Tekan <strong>Keamanan akun</strong> di sidebar, isi kata sandi lama, kata sandi baru (minimal 8 karakter, harus berbeda), dan ulangi kata sandi baru, lalu <strong>Simpan</strong>. Setelah diganti, perangkat lain yang masih masuk dengan akun ini otomatis keluar.</p>
      <figure><img src="/panduan/ganti-sandi.png" alt="Formulir ganti kata sandi" class="rounded border" /></figure>
      <p><strong>Verifikasi dua langkah</strong> (disarankan, terutama untuk superadmin): di halaman yang sama tekan <strong>Siapkan verifikasi dua langkah</strong>, pindai kode QR dengan aplikasi autentikator di ponsel (Google Authenticator, Microsoft Authenticator, Aegis), lalu masukkan kode 6 digit dan tekan <strong>Aktifkan</strong>. Sejak itu, setelah kata sandi benar, halaman Masuk meminta kode dari aplikasi tersebut. Ponsel hilang? Pemilik dan manajer minta superadmin menekan <strong>Reset 2FA</strong> di menu Pengguna; superadmin direset dari server dengan <code>usaha-pusat reset-2fa email</code>.</p>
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
      <p>Menu <strong>Laporan keuangan</strong> memuat tab: <strong>Laba rugi</strong> (penjualan, retur, harga pokok, biaya usaha; urutan dan posnya sama dengan laporan di aplikasi desktop), <strong>Transaksi</strong> (200 terbaru), <strong>Pembelian</strong>, <strong>Piutang pelanggan</strong>, <strong>Utang supplier</strong> (dikelompokkan umur 0–30, 31–60, dan di atas 60 hari), <strong>Arus kas</strong>, <strong>Saldo kas</strong>, <strong>Per barang</strong>, <strong>Per kategori</strong>, <strong>Jam ramai</strong>, <strong>Kasir &amp; shift</strong>, <strong>Pajak</strong>, dan <strong>Kerugian barang</strong>. Semuanya dari data yang sudah dikirim aplikasi di kantor. Bila akun Anda memegang lebih dari satu usaha, filter <strong>Usaha</strong> muncul: pilih <em>Semua usaha (gabungan)</em> untuk menjumlahkan laporan semua usaha, atau satu usaha saja. Serial dan sambungan sinkron tetap terpisah per usaha. Pada Penjualan, Laporan keuangan, Kas, Stok, Produk, Pelanggan, dan Semua data, tekan <strong>Unduh CSV (Excel)</strong> untuk membuka tabel di Excel (di Semua data yang diunduh adalah seluruh tabel sesuai filter, sampai 50.000 baris, bukan hanya halaman yang tampil), atau <strong>Cetak / simpan PDF</strong> lalu pilih Simpan sebagai PDF. Perbandingan antar kantor ada di Penjualan → Per kantor. Tab <strong>Laundry</strong> (omzet, pesanan express dan terlambat, kilo, upah borongan karyawan), <strong>Sewa kos</strong> (sewa diterima, ditagih, belum dibayar, per kamar), dan <strong>Booking</strong> (jadwal selesai, batal, tidak datang, per kapster dan layanan) angkanya sama dengan laporan di aplikasi desktop.</p>
    </section>

    <template v-if="role === 'superadmin' && !impersonasi">
      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-tenant">
        <h2 id="p-tenant" class="text-lg font-semibold">4. Superadmin: tenant dan serial</h2>
        <p>Buka <strong>Tenant</strong> di sidebar, lalu <strong>Kelola</strong> pada tenant, untuk mengelola usaha dan lisensinya (tab Ringkasan, Pengguna, Kantor, Serial, dan Sinkron). Cari pemilik atau manajer dan reset kata sandinya di menu <strong>Pengguna</strong>. Satu akun pemilik bisa memegang beberapa usaha: centang <strong>Pemilik sudah punya akun</strong> saat membuat tenant, atau pakai <strong>Hubungkan akun pemilik yang sudah ada</strong> di Detail tenant → Pengguna. Serial dan kredensial sinkron tetap diatur per tenant. Tab <strong>Ringkasan</strong> pada Detail tenant menampilkan omzet, transaksi, dan kas bulan ini sebagai pratinjau cepat.</p>
        <ol class="list-decimal pl-6">
          <li><strong>Membuat tenant</strong>: tekan <strong>Tambah tenant</strong>, isi nama usaha, email pemilik, dan kata sandi sementara (minimal 8 karakter), lalu <strong>Buat tenant</strong>. Berikan email dan kata sandi itu ke pelanggan.</li>
          <li><strong>Membuat serial</strong>: buka tab <strong>Serial</strong> pada tenant, tekan <strong>Buat serial</strong>, isi nama di serial, tanggal berakhir, dan maksimum perangkat, lalu <strong>Buat serial</strong>. Serial langsung terdaftar dan hanya tampil sekali: salin untuk pelanggan. Kartu ini butuh <code>KUNCI_PENERBIT_SERIAL</code> di server.</li>
          <li><strong>Mendaftarkan serial</strong> yang dibuat di luar web: di tab <strong>Serial</strong> tempel serial <code>UK1.…</code> yang dibuat dengan alat <code>buat-serial</code>, atur maksimum perangkat, lalu <strong>Daftarkan serial</strong>. Server hanya menyimpan sidik jarinya, bukan teks serial.</li>
          <li><strong>Mencabut serial</strong>: tekan <strong>Cabut</strong> di daftar serial dan setujui konfirmasinya. Perangkat yang terikat tidak bisa aktivasi atau sinkron lagi; data yang sudah tersinkron tetap ada.</li>
        </ol>
        <figure><img src="/panduan/superadmin.png" alt="Halaman Tenant superadmin: daftar tenant dengan tombol Kelola dan Lihat sebagai" class="rounded border" /></figure>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-lihat">
        <h2 id="p-lihat" class="text-lg font-semibold">5. Superadmin: Lihat sebagai pemilik</h2>
        <p>Tekan <strong>Lihat sebagai</strong> di samping pemilik untuk membuka laporan tenant itu selama 1 jam. Di atas halaman muncul spanduk kuning; tekan <strong>Berhenti</strong> untuk kembali ke akun superadmin. Setiap kali dimulai, kejadiannya tercatat di audit log, dan selama mode ini kata sandi pemilik tidak bisa diubah.</p>
        <figure><img src="/panduan/lihat-sebagai.png" alt="Spanduk kuning 'Anda melihat sebagai' di atas Dasbor tenant, dengan tombol Berhenti" class="rounded border" /></figure>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-sinkron">
        <h2 id="p-sinkron" class="text-lg font-semibold">6. Superadmin: sinkron laporan UsahaKu</h2>
        <p>Buka <strong>Tenant</strong>, tekan <strong>Kelola</strong> pada tenant, lalu buka tab <strong>Sinkron</strong>. Bila kartu menampilkan "belum diaktifkan", isi <code>KUNCI_ENKRIPSI_SINKRON</code> di server (<code>openssl rand -hex 32</code>) dan jalankan ulang server.</p>
        <ol class="list-decimal pl-6">
          <li>Tekan <strong>Tampilkan Secret Key</strong> untuk melihat kunci usaha (<strong>Buat ulang</strong> bila bocor; semua desktop harus diisi kunci baru). Tekan <strong>Tambah kantor</strong> bila kantornya belum ada.</li>
          <li>Pilih kantor, isi label, tekan <strong>Buat Personal Token</strong>. Token hanya tampil sekali: salin atau tekan <strong>Unduh panduan PDF</strong> (<strong>Unduh panduan PDF</strong>, pilih Simpan sebagai PDF) untuk diberikan ke pemilik. Token lupa? Cabut lalu buat baru.</li>
          <li>Pemilik membuka UsahaKu desktop → <strong>Pengaturan → Backup &amp; sinkron → Server pusat</strong>, mengisi alamat HTTPS, Secret Key, dan Personal Token, lalu <strong>Hubungkan</strong>. Data terkirim otomatis saat ada internet.</li>
          <li>Satu kantor hanya menerima satu database. Bila komputer diganti atau rusak, tekan <strong>Lepas ikatan</strong> pada kantor itu, lalu sambungkan ulang.</li>
        </ol>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-pantau">
        <h2 id="p-pantau" class="text-lg font-semibold">Superadmin: dasbor, riwayat, dan perangkat sinkron</h2>
        <ul class="list-disc pl-6">
          <li><strong>Dasbor</strong>: kartu <strong>Perlu perhatian</strong> menampilkan serial kedaluwarsa atau segera berakhir, kantor yang tidak sinkron lebih dari 24 jam, dan token yang segera berakhir. Di bawahnya jumlah tenant, serial aktif atau hampir habis, kantor terhubung, serta sinkron yang terlambat lebih dari 24 jam. Daftar serial yang segera berakhir ada di bawahnya.</li>
          <li><strong>Riwayat sinkron</strong>: 200 pengiriman terakhir dengan jumlah data diterima, dilewati (sudah ada), dan ditolak. Angka ditolak berwarna merah; periksa versi UsahaKu di kantor itu.</li>
          <li><strong>Perangkat sinkron</strong>: database desktop yang terikat ke tiap kantor. Tekan <strong>Lepas ikatan</strong> bila komputer diganti atau rusak.</li>
        </ul>
      </section>

      <section class="kartu flex flex-col gap-3 p-5 text-sm leading-relaxed" aria-labelledby="p-audit">
        <h2 id="p-audit" class="text-lg font-semibold">7. Superadmin: audit log</h2>
        <p>Menu <strong>Audit log</strong> di sidebar superadmin mencatat siapa melakukan apa dan kapan (login, ganti kata sandi, tenant, serial, impersonate, aktivasi perangkat). Pilih aksi di filter untuk menyaring. Kata sandi dan teks serial tidak pernah dicatat.</p>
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
