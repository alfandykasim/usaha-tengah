import { toastGalat, toastSukses } from './toast'

// Semua respons server berbentuk {"data": …} atau {"error": {"pesan": …}}.
// Permintaan yang mengubah data (bukan GET) menampilkan toast: galat selalu, keberhasilan dengan pesan bawaan menurut metode
// (ganti lewat `sukses: 'teks'`, matikan lewat `sukses: false`). Pembacaan (GET) tidak memunculkan toast.
const SENYAP = [
  '/auth/login',
  '/auth/logout',
  '/auth/dev/masuk',
  '/auth/lupa-sandi',
  '/auth/atur-ulang',
  '/admin/impersonate',
  '/admin/smtp/uji',
]
const SUKSES: Record<string, string> = {
  POST: 'Berhasil disimpan.',
  PUT: 'Perubahan tersimpan.',
  PATCH: 'Perubahan tersimpan.',
  DELETE: 'Berhasil dihapus.',
}
export async function api<T>(
  path: string,
  opsi?: RequestInit & { sukses?: string | false },
): Promise<T> {
  const { sukses, ...init } = opsi ?? {}
  const metode = (init.method ?? 'GET').toUpperCase()
  const ubah = metode !== 'GET'
  let res: Response
  try {
    res = await fetch(`/api/v1${path}`, {
      credentials: 'same-origin',
      ...init,
      headers: { 'Content-Type': 'application/json', ...init?.headers },
    })
  } catch {
    if (ubah) toastGalat('Server tidak terjangkau. Pastikan server berjalan.')
    throw Object.assign(
      new Error('Server tidak terjangkau. Pastikan server berjalan.'),
      { status: 0, ditoast: ubah },
    )
  }
  const body = await res.json().catch(() => ({}))
  if (!res.ok) {
    // 5xx tanpa pesan server (mis. 502 dari proxy saat server mati) bukan galat aplikasi.
    const pesan =
      body?.error?.pesan ??
      (res.status >= 500
        ? `Server tidak terjangkau atau bermasalah (kode ${res.status}).`
        : 'Terjadi kesalahan')
    // 401 berarti sesi habis (ditangani halaman), kecuali pada login: di sana artinya email atau kata sandi salah.
    const ditoast =
      ubah && (res.status !== 401 || path.startsWith('/auth/login'))
    if (ditoast) toastGalat(pesan)
    throw Object.assign(new Error(pesan), { status: res.status, ditoast })
  }
  if (ubah && sukses !== false && !SENYAP.some((s) => path.startsWith(s)))
    toastSukses(sukses ?? SUKSES[metode] ?? 'Berhasil.')
  return body.data as T
}

// `n || 0` mengubah -0 (hasil negasi nol) menjadi 0 supaya tidak tampil "Rp -0".
export const rupiah = (n: number) => `Rp ${(n || 0).toLocaleString('id-ID')}`
