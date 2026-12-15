import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import { reactive } from 'vue'
import { filterAwal } from '@/lib/muat'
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

test('akun dengan banyak usaha memilih usaha atau menggabungkan semuanya', async () => {
  pasang(kantor)
  const filter = reactive({ ...filterAwal(), kantorId: 'k2' })
  const w = mount(FilterLaporan, { props: { modelValue: filter } })
  await flushPromises()
  await w.get('[data-testid=buka-filter]').trigger('click')
  expect(adaPilihan(w, 'Usaha')).toBe(true)
  await pilih(w, 'Usaha', 't1')
  await w.get('[data-testid=terapkan-filter]').trigger('click')
  // Kantor milik usaha lain dilepas saat usaha diganti.
  expect(filter).toMatchObject({ tenantId: 't1', kantorId: '' })
  await w.get('[data-testid=buka-filter]').trigger('click')
  expect(opsi(w, 'Kantor')).toContain('Pusat (Warung A)')
})

test('akun satu usaha tidak melihat pilihan usaha', async () => {
  pasang([kantor[0]])
  const w = mount(FilterLaporan, { props: { modelValue: filterAwal() } })
  await flushPromises()
  await w.get('[data-testid=buka-filter]').trigger('click')
  expect(adaPilihan(w, 'Usaha')).toBe(false)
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
  expect(opsi(w, 'Usaha')).toEqual([
    'Semua usaha (gabungan)',
    'tes',
    'Kasim2 (belum ada kantor)',
  ])
})
