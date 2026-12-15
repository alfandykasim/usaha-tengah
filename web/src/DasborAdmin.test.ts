import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import DasborAdmin from './DasborAdmin.vue'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => {
  vi.unstubAllGlobals()
  window.history.replaceState(null, '', '/')
})
const ringkasan = {
  tenant_aktif: 2,
  tenant_nonaktif: 0,
  serial_aktif: 2,
  serial_hampir_habis: 1,
  serial_kedaluwarsa: 1,
  serial_dicabut: 0,
  kantor: 3,
  kantor_terikat: 2,
  sinkron_terlambat: 1,
  belum_sinkron: 0,
  serial_segera: [],
}
const notif = [
  {
    jenis: 'serial_kedaluwarsa',
    tenant: 'Warung A',
    tenant_id: 't1',
    pesan: 'Serial Lama sudah kedaluwarsa (2026-12-01).',
  },
  {
    jenis: 'token_segera',
    tenant: 'Toko B',
    tenant_id: 't2',
    pesan: 'Token A (Pusat) berakhir 2026-12-20.',
  },
]
const pasang = (daftar: unknown[]) =>
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) =>
      url.includes('/admin/notifikasi') ? ok(daftar) : ok(ringkasan),
    ),
  )

test('Perlu perhatian tersembunyi saat Dasbor dibuka, hitungan tampil, dan dibuka lewat tombol', async () => {
  pasang(notif)
  const w = mount(DasborAdmin)
  await flushPromises()
  const tombol = w.get('[data-testid=buka-notif]')
  expect(tombol.attributes('aria-expanded')).toBe('false')
  expect(tombol.text()).toContain('1 mendesak')
  expect(tombol.text()).toContain('1 segera')
  expect(
    (w.get('[data-testid=daftar-notif]').element as HTMLElement).style.display,
  ).toBe('none')
  await tombol.trigger('click')
  expect(
    (w.get('[data-testid=daftar-notif]').element as HTMLElement).style.display,
  ).not.toBe('none')
  // Dibuka ulang (komponen baru) kembali tersembunyi.
  const baru = mount(DasborAdmin)
  await flushPromises()
  expect(
    (baru.get('[data-testid=daftar-notif]').element as HTMLElement).style
      .display,
  ).toBe('none')
})

test('klik catatan membuka tenant dan tab yang bermasalah', async () => {
  pasang(notif)
  const w = mount(DasborAdmin)
  await flushPromises()
  await w.get('[data-testid=buka-notif]').trigger('click')
  await w.get('[data-testid=notif-serial_kedaluwarsa]').trigger('click')
  expect(window.location.pathname + window.location.search).toBe(
    '/panel/tenant?tenant=t1&tab=serial',
  )
  await w.get('[data-testid=notif-token_segera]').trigger('click')
  expect(window.location.search).toBe('?tenant=t2&tab=sinkron')
})

test('tanpa masalah tampil Semua aman', async () => {
  pasang([])
  const w = mount(DasborAdmin)
  await flushPromises()
  expect(w.get('[data-testid=notifikasi]').text()).toContain('Semua aman')
  expect(w.find('[data-testid=buka-notif]').exists()).toBe(false)
})

test('Dasbor hanya menampilkan 10 catatan dan mengarahkan sisanya ke menu Perlu perhatian', async () => {
  const banyak = Array.from({ length: 13 }, (_, i) => ({
    jenis: 'serial_segera',
    tenant: `Usaha ${i + 1}`,
    tenant_id: `t${i + 1}`,
    pesan: `Serial ${i + 1} berakhir.`,
  }))
  pasang(banyak)
  const w = mount(DasborAdmin)
  await flushPromises()
  expect(
    w.findAll('[data-testid=daftar-notif] [data-testid^=notif-]'),
  ).toHaveLength(10)
  expect(w.get('[data-testid=buka-notif]').text()).toContain('(13)')
  const semua = w.get('[data-testid=lihat-semua-notif]')
  expect(semua.text()).toContain('3 lainnya')
  await semua.trigger('click')
  expect(window.location.pathname).toBe('/panel/perhatian')
})
