// Pemberitahuan sementara di bagian atas layar (IDDS Toast) untuk galat dan keberhasilan. Dipanggil dari mana saja,
// termasuk kode non-komponen (api, validasi); sebelum PenyajiToast terpasang, pesan antre.
type Opsi = {
  state: 'positive' | 'destructive' | 'default'
  title: string
  description?: string
}
let kirim: ((o: Opsi) => void) | null = null
const antre: Opsi[] = []

export const pasangToast = (f: (o: Opsi) => void) => {
  kirim = f
  for (const o of antre.splice(0)) f(o)
}
const tampil = (o: Opsi) => {
  if (kirim) kirim(o)
  else if (antre.length < 20) antre.push(o)
}
/** Pesan galat untuk ditampilkan di dalam halaman: kosong bila galat itu sudah tampil sebagai toast (permintaan yang mengubah data). */
export const pesanInline = (e: unknown) =>
  (e as { ditoast?: boolean }).ditoast ? '' : (e as Error).message
export const toastGalat = (pesan: string, judul = 'Gagal') =>
  tampil({ state: 'destructive', title: judul, description: pesan })
export const toastSukses = (pesan: string, judul = 'Berhasil') =>
  tampil({ state: 'positive', title: judul, description: pesan })
