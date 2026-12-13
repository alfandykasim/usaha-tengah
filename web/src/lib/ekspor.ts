type Kolom<T> = {
  label: string
  value: (row: T) => string | number | null | undefined
}

const sel = (v: unknown) => `"${String(v ?? '').replaceAll('"', '""')}"`

// Pemisah titik koma dan BOM UTF-8 agar Excel berlokal Indonesia langsung membaca kolom dan huruf dengan benar.
export function csv<T>(kolom: Kolom<T>[], baris: T[]): string {
  const isi = [
    kolom.map((k) => sel(k.label)),
    ...baris.map((r) => kolom.map((k) => sel(k.value(r)))),
  ]
  return `﻿${isi.map((b) => b.join(';')).join('\r\n')}`
}

export function unduhCsv<T>(nama: string, kolom: Kolom<T>[], baris: T[]) {
  const url = URL.createObjectURL(
    new Blob([csv(kolom, baris)], { type: 'text/csv;charset=utf-8' }),
  )
  const a = Object.assign(document.createElement('a'), {
    href: url,
    download: `${nama}-${new Date().toISOString().slice(0, 10)}.csv`,
  })
  a.click()
  URL.revokeObjectURL(url)
}
