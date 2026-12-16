import { ref } from 'vue'

// Pengaturan tampilan per browser: tema dan bahasa kerangka aplikasi. Skrip di index.html menerapkan tema
// sebelum tampilan pertama; modul ini menyimpan pilihan dan menerapkannya ulang saat diganti.
export type Tema = 'terang' | 'gelap' | 'sistem'
export type Bahasa = 'id' | 'en'

function baca(kunci: string): string | null {
  try {
    return localStorage.getItem(kunci)
  } catch {
    return null
  }
}
function simpan(kunci: string, nilai: string) {
  try {
    localStorage.setItem(kunci, nilai)
  } catch {}
}

const awalTema = baca('tema')
export const tema = ref<Tema>(
  awalTema === 'terang' || awalTema === 'gelap' ? awalTema : 'sistem',
)
export const bahasa = ref<Bahasa>(baca('bahasa') === 'en' ? 'en' : 'id')

const mediaGelap =
  typeof matchMedia === 'function'
    ? matchMedia('(prefers-color-scheme: dark)')
    : null
export function terapkanTema() {
  const gelap =
    tema.value === 'gelap' || (tema.value === 'sistem' && !!mediaGelap?.matches)
  const html = document.documentElement
  html.classList.toggle('dark', gelap)
  // IDDS membaca data-theme untuk komponennya (tombol, alert, toast).
  html.dataset.theme = gelap ? 'dark' : 'light'
}
mediaGelap?.addEventListener?.('change', terapkanTema)

export function aturTema(t: Tema) {
  tema.value = t
  simpan('tema', t)
  terapkanTema()
}
export function aturBahasa(b: Bahasa) {
  bahasa.value = b
  simpan('bahasa', b)
  document.documentElement.lang = b
}

// shortcut: hanya kerangka aplikasi (menu, header, Masuk) diterjemahkan; teks lain tetap bahasa Indonesia.
const EN: Record<string, string> = {
  Dasbor: 'Dashboard',
  Penjualan: 'Sales',
  Kas: 'Cash',
  Stok: 'Stock',
  Produk: 'Products',
  Pelanggan: 'Customers',
  'Data keuangan': 'Financial data',
  Pembelian: 'Purchases',
  Laundry: 'Laundry',
  'Kos dan sewa': 'Rooms and rentals',
  Booking: 'Bookings',
  'Semua data': 'All data',
  'Laporan keuangan': 'Financial reports',
  Analisis: 'Analytics',
  'Perlu perhatian': 'Needs attention',
  Kantor: 'Offices',
  Pengguna: 'Users',
  'Pengaturan usaha': 'Business settings',
  'Pengaturan aplikasi': 'App settings',
  Tenant: 'Tenants',
  'Monitor sinkron': 'Sync monitor',
  'Riwayat sinkron': 'Sync history',
  'Perangkat sinkron': 'Sync devices',
  'Audit log': 'Audit log',
  'Landing page': 'Landing page',
  'Sistem & log': 'System & logs',
  'Pengaturan sistem': 'System settings',
  Panduan: 'Guide',
  'Keamanan akun': 'Account security',
  Administrasi: 'Administration',
  'Ruang kerja': 'Workspace',
  Keluar: 'Sign out',
  Versi: 'Version',
  Panel: 'Panel',
  Pemilik: 'Owner',
  Manajer: 'Manager',
  Superadmin: 'Superadmin',
  Lainnya: 'More',
  'Lewati ke konten': 'Skip to content',
  'Tutup menu': 'Close menu',
  'Buka menu': 'Open menu',
  'Lebarkan sidebar': 'Expand sidebar',
  'Ciutkan sidebar': 'Collapse sidebar',
  'Navigasi panel': 'Panel navigation',
  'Menu utama': 'Main menu',
  'Menu bawah': 'Bottom menu',
  'Jejak halaman': 'Breadcrumb',
  'Perlu perhatian: tidak ada catatan': 'Needs attention: no notes',
  'Perlu perhatian: {n} catatan': 'Needs attention: {n} notes',
  // Masuk
  'Halaman depan': 'Home page',
  Masuk: 'Sign in',
  'Masuk dengan akun usaha Anda untuk membuka dasbor.':
    'Sign in with your business account to open the dashboard.',
  Email: 'Email',
  'Kata sandi': 'Password',
  'Memproses…': 'Processing…',
  'Lupa kata sandi?': 'Forgot your password?',
  'Atur ulang lewat email': 'Reset by email',
  'Masuk sebagai (khusus dev, tanpa kata sandi)':
    'Sign in as (dev only, no password)',
  'Verifikasi dua langkah': 'Two-step verification',
  'Buka aplikasi autentikator di ponsel Anda, lalu masukkan kode 6 digit untuk akun ini. Ponsel hilang? Masukkan salah satu kode cadangan.':
    'Open the authenticator app on your phone and enter the 6-digit code for this account. Lost your phone? Enter one of your backup codes.',
  'Kode verifikasi': 'Verification code',
  'Memeriksa…': 'Checking…',
  Verifikasi: 'Verify',
  'Masuk dengan akun lain': 'Sign in with another account',
  'Pengaturan awal': 'Initial setup',
  'Server ini belum punya superadmin. Buat akun superadmin pertama; setelah itu form ini tidak muncul lagi.':
    'This server has no superadmin yet. Create the first superadmin account; after that this form no longer appears.',
  'Email superadmin': 'Superadmin email',
  'Minimal 8 karakter.': 'At least 8 characters.',
  'Ulangi kata sandi': 'Repeat password',
  'Buat superadmin': 'Create superadmin',
  'Kata sandi dan pengulangannya tidak sama.':
    'The password and its repetition do not match.',
  'Superadmin dibuat. Selamat datang!': 'Superadmin created. Welcome!',
  // Pengaturan tampilan
  Tampilan: 'Appearance',
  'Tema dan bahasa tersimpan di browser ini.':
    'Theme and language are saved in this browser.',
  Tema: 'Theme',
  'Mode gelap': 'Dark mode',
  Terang: 'Light',
  Gelap: 'Dark',
  'Ikuti sistem': 'Follow system',
  Bahasa: 'Language',
}

export function t(teks: string, isi?: Record<string, string | number>): string {
  let hasil = bahasa.value === 'en' ? (EN[teks] ?? teks) : teks
  for (const [k, v] of Object.entries(isi ?? {}))
    hasil = hasil.replace(`{${k}}`, String(v))
  return hasil
}
