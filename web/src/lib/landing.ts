export interface Paket {
  nama: string
  harga: string
  periode: string
  fitur: string[]
  sorot: boolean
}
export interface Konten {
  judul: string
  subjudul: string
  fitur: { judul: string; isi: string }[]
  langkah: string[]
  paket: Paket[]
  faq: { tanya: string; jawab: string }[]
  whatsapp: string
  email: string
  footer: string
}

export const kosong = (): Konten => ({
  judul: '',
  subjudul: '',
  fitur: [],
  langkah: [],
  paket: [],
  faq: [],
  whatsapp: '',
  email: '',
  footer: '',
})

// Teks bawaan dipakai bila bidangnya kosong di konfigurasi (docs/api/landing.md); nama produk mengikuti nama aplikasi.
export const BAWAAN = {
  judul: 'Kasir untuk usaha kecil, tetap jalan tanpa internet.',
  subjudul:
    'Catat penjualan di kasir, dan pantau laporan usaha Anda secara online kapan saja.',
  fitur: [
    {
      judul: 'Kasir tetap jalan tanpa internet',
      isi: 'Transaksi dicatat di perangkat dan tidak terhenti saat koneksi mati.',
    },
    {
      judul: 'Sinkron otomatis',
      isi: 'Data terkirim ke pusat di latar belakang begitu internet tersedia.',
    },
    {
      judul: 'Laporan online',
      isi: 'Lihat omzet, kas, dan stok dari mana saja, per kantor atau gabungan.',
    },
    {
      judul: 'Banyak kantor, satu akun',
      isi: 'Pantau semua cabang usaha Anda dalam satu tempat.',
    },
  ],
  langkah: (nama: string) => [
    `Pasang aplikasi ${nama}`,
    'Aktifkan dengan serial',
    'Lihat laporan di web',
  ],
}

export const tautanWa = (nomor: string, paket?: string) =>
  `https://wa.me/${nomor}${paket ? `?text=${encodeURIComponent(`Halo, saya tertarik paket ${paket}`)}` : ''}`
