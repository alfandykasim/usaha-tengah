import { flushPromises, mount } from '@vue/test-utils'
import { expect, test, vi } from 'vitest'
import Panel from './Panel.vue'

const ok = { ok: true, status: 200, json: async () => ({ data: [] }) }

test('menu pemilik berkelompok: hanya kelompok halaman aktif terbuka, dan pencarian menyaring', async () => {
  vi.stubGlobal('fetch', vi.fn(async () => ok))
  const w = mount(Panel, { props: { role: 'owner', email: 'a@x.id', tenant: 'T', impersonasi: false, halaman: 'parkir' }, attachTo: document.body })
  await flushPromises()
  const tampil = (id: string) => (w.get(`[data-testid=${id}]`).element.parentElement as HTMLElement).style.display !== 'none'
  expect(tampil('buka-parkir')).toBe(true) // Layanan terbuka karena halaman aktif Parkir
  expect(tampil('buka-penjualan')).toBe(false)
  await w.get('[data-testid="kelompok-Penjualan & Kas"]').trigger('click')
  expect(tampil('buka-penjualan')).toBe(true)
  expect(tampil('buka-parkir')).toBe(false)
  await w.get('[data-testid=cari-menu]').setValue('jurnal')
  expect(tampil('buka-akuntansi')).toBe(true)
  expect(w.find('[data-testid=buka-parkir]').exists()).toBe(false)
  w.unmount()
  vi.unstubAllGlobals()
})
