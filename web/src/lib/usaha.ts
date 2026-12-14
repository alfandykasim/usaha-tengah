/** Menambah `?usaha=<id>` ke jalur API bagi akun yang memegang beberapa usaha (kosong = usaha pertama akun). */
export const denganUsaha = (jalur: string, usaha: string) =>
  usaha
    ? `${jalur}${jalur.includes('?') ? '&' : '?'}usaha=${encodeURIComponent(usaha)}`
    : jalur
