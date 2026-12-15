// Dialog konfirmasi (IDDS Modal lewat useConfirmation) yang bisa dipanggil dari mana saja:
//   if (!(await konfirmasi({ judul: 'Hapus tenant?', pesan: '…', ok: 'Hapus', bahaya: true }))) return
// Dipasang sekali oleh PenyajiKonfirmasi di dalam ConfirmationProvider (lihat main.ts). Tanpa penyaji (mis. tes unit
// yang tidak memasangnya) jawabannya `false`, jadi aksi berbahaya tidak jalan diam-diam.
export interface OpsiKonfirmasi {
  judul: string
  pesan: string
  /** Teks tombol setuju (bawaan "Ya, lanjutkan"). */
  ok?: string
  batal?: string
  /** Aksi merusak/tak bisa dibatalkan: tombol setuju berwarna merah. */
  bahaya?: boolean
}
let tampil: ((o: OpsiKonfirmasi) => Promise<boolean>) | null = null
export const pasangKonfirmasi = (
  f: ((o: OpsiKonfirmasi) => Promise<boolean>) | null,
) => {
  tampil = f
}
export const konfirmasi = (o: OpsiKonfirmasi): Promise<boolean> =>
  tampil ? tampil(o) : Promise.resolve(false)
