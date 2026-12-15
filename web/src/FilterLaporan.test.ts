import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import { h } from 'vue'
import { filterAwal } from '@/lib/muat'
import { useFilterUrl } from '@/lib/rute'
import FilterLaporan from './FilterLaporan.vue'
import { adaPilihan, opsi, pilih } from './test-util'

afterEach(() => vi.unstubAllGlobals())

const kantor = [
  { kantor_id: 'k1', nama: 'Pusat', tenant_id: 't1', tenant: 'Warung A' },
  { kantor_id: 'k2', nama: 'Cabang', tenant_id: 't2', tenant: 'Toko B' },
]
const pasang = (data: unknown) =>
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => ({
      ok: true,
      status: 200,
      json: async () => ({ data }),
    })),
  )

test('akun dengan banyak usaha memilih gabungan, satu usaha, atau satu kantor lewat satu dropdown', async () => {
  pasang(kantor)
  const w = mount(FilterLaporan, {
    props: { modelValue: { ...filterAwal(), kantorId: 'k2' } },
  })
  const terakhir = () =>
    w.emitted<[Record<string, string>]>('update:modelValue')?.at(-1)?.[0]
  await flushPromises()
  await w.get('[data-testid=buka-filter]').trigger('click')
  expect(opsi(w, 'Kantor')).toEqual([
    'Semua usaha dan kantor (gabungan)',
    'Warung A (semua kantor)',
    'Warung A › Pusat',
    'Toko B (semua kantor)',
    'Toko B › Cabang',
  ])
  await pilih(w, 'Kantor', 't:t1')
  await w.get('[data-testid=terapkan-filter]').trigger('click')
  expect(terakhir()).toMatchObject({ tenantId: 't1', kantorId: '' })
  await w.get('[data-testid=buka-filter]').trigger('click')
  await pilih(w, 'Kantor', 'k:k2')
  await w.get('[data-testid=terapkan-filter]').trigger('click')
  expect(terakhir()).toMatchObject({ tenantId: '', kantorId: 'k2' })
})

test('satu usaha dengan satu kantor tidak melihat pilihan', async () => {
  pasang([kantor[0]])
  const w = mount(FilterLaporan, { props: { modelValue: filterAwal() } })
  await flushPromises()
  await w.get('[data-testid=buka-filter]').trigger('click')
  expect(adaPilihan(w, 'Kantor')).toBe(false)
})

test('usaha yang belum punya kantor tetap muncul di pilihan Usaha', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => ({
      ok: true,
      status: 200,
      json: async () => ({
        data: url.endsWith('/usaha')
          ? [
              { id: 't1', nama: 'tes', kantor: 1 },
              { id: 't2', nama: 'Kasim2', kantor: 0 },
            ]
          : [
              {
                kantor_id: 'k1',
                nama: 'Pusat',
                tenant_id: 't1',
                tenant: 'tes',
              },
            ],
      }),
    })),
  )
  const w = mount(FilterLaporan, { props: { modelValue: filterAwal() } })
  await flushPromises()
  await w.get('[data-testid=buka-filter]').trigger('click')
  expect(opsi(w, 'Kantor')).toEqual([
    'Semua usaha dan kantor (gabungan)',
    'tes (semua kantor)',
    'tes › Pusat',
    'Kasim2 (belum ada kantor)',
  ])
})

// Regresi: halaman laporan memegang filter lewat useFilterUrl (computed di URL). Menerapkan filter dulu hanya mengubah
// salinan sementara sehingga periode dan kantor tidak pernah berubah ("Periode: Bulan ini" tetap).
test('Terapkan memperbarui filter yang tersimpan di URL (periode dan kantor)', async () => {
  pasang(kantor)
  window.history.replaceState(null, '', '/panel/penjualan')
  const Halaman = {
    setup() {
      const f = useFilterUrl()
      return () =>
        h(FilterLaporan, {
          modelValue: f.value,
          'onUpdate:modelValue': (v: typeof f.value) => (f.value = v),
        })
    },
  }
  const w = mount(Halaman)
  await flushPromises()
  await w.get('[data-testid=buka-filter]').trigger('click')
  const tujuh = w.findAll('button').find((b) => b.text() === '7 hari')
  await tujuh?.trigger('click')
  await pilih(w as never, 'Kantor', 'k:k2')
  await w.get('[data-testid=terapkan-filter]').trigger('click')
  await flushPromises()
  expect(window.location.search).toContain('dari=')
  expect(window.location.search).toContain('kantor=k2')
  expect(w.text()).toContain('Periode: 7 hari')
  expect(w.text()).toContain('Kantor:')
  window.history.replaceState(null, '', '/')
})
