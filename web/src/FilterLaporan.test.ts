import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import { reactive } from 'vue'
import { filterAwal } from '@/lib/muat'
import FilterLaporan from './FilterLaporan.vue'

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
  const usaha = w.find('select[aria-label=Usaha]')
  expect(usaha.exists()).toBe(true)
  expect(usaha.text()).toContain('Semua usaha (gabungan)')
  await usaha.setValue('t1')
  await w.get('[data-testid=terapkan-filter]').trigger('click')
  // Kantor milik usaha lain dilepas saat usaha diganti.
  expect(filter).toMatchObject({ tenantId: 't1', kantorId: '' })
  await w.get('[data-testid=buka-filter]').trigger('click')
  expect(w.find('select[aria-label=Kantor]').text()).toContain(
    'Pusat (Warung A)',
  )
})

test('akun satu usaha tidak melihat pilihan usaha', async () => {
  pasang([kantor[0]])
  const w = mount(FilterLaporan, { props: { modelValue: filterAwal() } })
  await flushPromises()
  await w.get('[data-testid=buka-filter]').trigger('click')
  expect(w.find('select[aria-label=Usaha]').exists()).toBe(false)
})
