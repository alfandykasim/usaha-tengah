import { type Ref, ref, type WatchSource, watch } from 'vue'
import { api } from './api'

// Memuat data halaman; dimuat ulang tiap sumber berubah. Sesi habis (401) → `keluar`.
export function useMuat<T>(
  path: () => string | null,
  sumber: WatchSource[],
  keluar: () => void,
) {
  const data = ref<T>() as Ref<T | undefined>
  const galat = ref('')
  async function muat() {
    const p = path()
    if (p === null) return
    galat.value = ''
    try {
      data.value = await api<T>(p)
    } catch (e) {
      if ((e as { status?: number }).status === 401) return keluar()
      galat.value = (e as Error).message
    }
  }
  watch(sumber, muat, { immediate: true })
  return { data, galat, muat }
}

export interface Filter {
  dari: string
  sampai: string
  kantorId: string
  tenantId: string
}
export const filterAwal = (): Filter => {
  // Tanggal setempat, bukan UTC: jam 00.00–07.00 WIB tanggal UTC masih kemarin sehingga periode berhenti sehari lebih awal.
  const sekarang = new Date()
  const hariIni = new Date(
    sekarang.getTime() - sekarang.getTimezoneOffset() * 60000,
  )
    .toISOString()
    .slice(0, 10)
  return {
    dari: `${hariIni.slice(0, 8)}01`,
    sampai: hariIni,
    kantorId: '',
    tenantId: '',
  }
}
export const kueri = (f: Filter, tambahan: Record<string, string> = {}) => {
  const q = new URLSearchParams({ dari: f.dari, sampai: f.sampai, ...tambahan })
  if (f.kantorId) q.set('kantor_id', f.kantorId)
  if (f.tenantId) q.set('tenant_id', f.tenantId)
  return q.toString()
}

/** Rentang sama panjang tepat sebelum `f` (mis. 1–15 Des → 16–30 Nov), untuk perbandingan. */
export const periodeSebelumnya = (f: Filter): Filter => {
  const hari = (s: string) => Date.parse(`${s}T00:00:00Z`) / 86_400_000
  const iso = (h: number) => new Date(h * 86_400_000).toISOString().slice(0, 10)
  const [a, b] = [hari(f.dari), hari(f.sampai)]
  return { ...f, dari: iso(a - (b - a) - 1), sampai: iso(a - 1) }
}

/** Keterangan perubahan dibanding periode sebelumnya; kosong selama pembanding belum dimuat. */
export const perubahan = (kini: number, lalu: number | undefined) => {
  if (lalu === undefined) return ''
  if (lalu === 0)
    return kini === 0
      ? 'Sama dengan periode sebelumnya'
      : 'Periode sebelumnya Rp 0'
  const p = Math.round(((kini - lalu) / Math.abs(lalu)) * 100)
  return p === 0
    ? 'Sama dengan periode sebelumnya'
    : `${p > 0 ? '▲' : '▼'} ${Math.abs(p)}% dari periode sebelumnya`
}

// Untuk laporan tanpa tanggal (stok, piutang, utang): hanya usaha dan kantor.
export const kueriKantor = (f: Filter) => {
  const q = new URLSearchParams()
  if (f.kantorId) q.set('kantor_id', f.kantorId)
  if (f.tenantId) q.set('tenant_id', f.tenantId)
  const teks = q.toString()
  return teks ? `?${teks}` : ''
}
