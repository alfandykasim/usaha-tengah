import { computed, type MaybeRefOrGetter, toValue, watch } from 'vue'
import { useParam } from './rute'

/** Jumlah baris per halaman di semua daftar dan tabel. */
export const PER_HALAMAN = 10

/** Paginasi sisi klien untuk daftar yang sudah dimuat. Nomor halaman ada di URL (`?<nama>=`), mulai dari 1. */
export function usePaginasi<T>(
  baris: MaybeRefOrGetter<T[]>,
  perHalaman = PER_HALAMAN,
  nama = 'hal',
) {
  const param = useParam(nama, '1')
  const total = computed(() => toValue(baris).length)
  const jumlahHalaman = computed(() =>
    Math.max(1, Math.ceil(total.value / perHalaman)),
  )
  const halaman = computed({
    get: () =>
      Math.min(
        Math.max(1, Number.parseInt(param.value, 10) || 1),
        jumlahHalaman.value,
      ),
    set: (n) => (param.value = String(n)),
  })
  // Data berubah (filter baru) → kembali ke halaman pertama agar tidak berada di halaman yang kosong.
  watch(total, () => (param.value = '1'))
  const tampil = computed(() =>
    toValue(baris).slice(
      (halaman.value - 1) * perHalaman,
      halaman.value * perHalaman,
    ),
  )
  return { halaman, jumlahHalaman, total, tampil, perHalaman }
}
