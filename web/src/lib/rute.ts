import { computed, ref, type WritableComputedRef } from 'vue'
import type { Filter } from './muat'
import { filterAwal } from './muat'

// Rute berbasis History API tanpa pustaka: path `/panel/<halaman>`, dan semua keadaan halaman
// (tab, filter, detail) ada di query string supaya tautan bisa dibagikan, dimuat ulang, dan tombol Kembali berfungsi.
// `versi` naik tiap URL berubah; komponen membaca URL lewat computed yang bergantung padanya.
const versi = ref(0)
const naik = () => void versi.value++
if (typeof window !== 'undefined') window.addEventListener('popstate', naik)

export const lokasi = () => {
  void versi.value
  return typeof window === 'undefined'
    ? { path: '/', cari: new URLSearchParams() }
    : {
        path: window.location.pathname,
        cari: new URLSearchParams(window.location.search),
      }
}

/** Pindah ke URL baru (push) atau ganti URL sekarang (replace). `params` bernilai kosong/undefined dibuang. */
export function pindah(
  path: string,
  params: Record<string, string | undefined> = {},
  ganti = false,
) {
  const q = new URLSearchParams()
  for (const [k, v] of Object.entries(params)) if (v) q.set(k, v)
  const url = `${path}${q.size ? `?${q}` : ''}`
  if (url === `${window.location.pathname}${window.location.search}`) return
  window.history[ganti ? 'replaceState' : 'pushState'](null, '', url)
  naik()
}

/** Satu parameter query sebagai ref dua arah. Nilai sama dengan `bawaan` tidak ditulis ke URL. */
export function useParam(
  nama: string,
  bawaan = '',
  dorong = false,
): WritableComputedRef<string> {
  return computed({
    get: () => lokasi().cari.get(nama) ?? bawaan,
    set: (nilai) => {
      const q = new URLSearchParams(window.location.search)
      if (!nilai || nilai === bawaan) q.delete(nama)
      else q.set(nama, nilai)
      const url = `${window.location.pathname}${q.size ? `?${q}` : ''}`
      if (url === `${window.location.pathname}${window.location.search}`) return
      window.history[dorong ? 'pushState' : 'replaceState'](null, '', url)
      naik()
    },
  })
}

/** Filter laporan (periode dan kantor) yang tersimpan di URL: ?dari=&sampai=&kantor=. */
export function useFilterUrl(): WritableComputedRef<Filter> {
  const awal = filterAwal()
  const dari = useParam('dari', awal.dari)
  const sampai = useParam('sampai', awal.sampai)
  const kantor = useParam('kantor')
  const usaha = useParam('usaha')
  return computed({
    get: () => ({
      dari: dari.value,
      sampai: sampai.value,
      kantorId: kantor.value,
      tenantId: usaha.value,
    }),
    set: (f) => {
      dari.value = f.dari
      sampai.value = f.sampai
      kantor.value = f.kantorId
      usaha.value = f.tenantId
    },
  })
}

const SLUG_UTAMA = {
  superadmin: 'tenant',
  owner: 'dasbor',
  manajer: 'dasbor',
} as const
type Peran = keyof typeof SLUG_UTAMA
/** Halaman `utama` berbeda arti per peran (Dasbor atau Tenant), jadi URL-nya diberi nama yang jelas. */
export const slugHalaman = (halaman: string, peran: Peran) =>
  halaman === 'utama' ? SLUG_UTAMA[peran] : halaman
export const halamanDariSlug = (slug: string | undefined, peran: Peran) =>
  !slug || slug === SLUG_UTAMA[peran] ? 'utama' : slug
export const urlPanel = (halaman: string, peran: Peran) =>
  `/panel/${slugHalaman(halaman, peran)}`
export const slugDariPath = (path: string) =>
  path.startsWith('/panel/')
    ? path.slice('/panel/'.length).split('/')[0]
    : undefined
