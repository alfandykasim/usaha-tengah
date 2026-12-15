import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import Perhatian from './Perhatian.vue'
import { pilih } from './test-util'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => {
  vi.unstubAllGlobals()
  window.history.replaceState(null, '', '/')
})
const banyak = [
  ...Array.from({ length: 12 }, (_, i) => ({
    jenis: 'serial_segera',
    tenant: `Usaha ${i + 1}`,
    tenant_id: `t${i + 1}`,
    pesan: `Serial ${i + 1} berakhir.`,
  })),
  {
    jenis: 'sinkron_terlambat',
    tenant: 'Toko Z',
    tenant_id: 'tz',
    pesan: 'Kantor Pusat belum mengirim data lebih dari 24 jam.',
  },
]

test('menu Perlu perhatian menampilkan semua catatan per halaman, bisa dicari dan disaring jenis', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => ok(banyak)),
  )
  const w = mount(Perhatian)
  await flushPromises()
  const tabel = () => w.get('[data-testid=tabel-perhatian]')
  expect(tabel().text()).toContain('(13)')
  expect(w.get('[data-testid=paginasi]').text()).toContain('1–10 dari 13')
  await w.get('input[type=search]').setValue('toko z')
  expect(tabel().text()).toContain('Kantor Pusat belum mengirim')
  expect(tabel().text()).not.toContain('Usaha 1 ')
  await w.get('input[type=search]').setValue('')
  await w.get('[data-testid=buka-filter]').trigger('click')
  await pilih(w, 'Jenis', 'sinkron_terlambat')
  expect(tabel().text()).toContain('Toko Z')
  expect(tabel().text()).not.toContain('Serial 1 berakhir')
})

test('tombol Buka membawa ke tenant dan tab yang bermasalah', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => ok(banyak)),
  )
  const w = mount(Perhatian)
  await flushPromises()
  await w.get('[data-testid=buka-serial_segera]').trigger('click')
  expect(window.location.pathname + window.location.search).toBe(
    '/panel/tenant?tenant=t1&tab=serial',
  )
})
