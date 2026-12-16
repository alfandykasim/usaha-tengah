import { mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import PilihTampilan from './components/PilihTampilan.vue'
import { aturBahasa, aturTema } from './lib/tampilan'
import Panel from './Panel.vue'

afterEach(() => {
  aturTema('terang')
  aturBahasa('id')
  vi.unstubAllGlobals()
})

test('pilihan tema Gelap memberi kelas dark di <html> dan tersimpan', async () => {
  const w = mount(PilihTampilan)
  await w.get('[data-testid=pilih-tema]').setValue('gelap')
  expect(document.documentElement.classList.contains('dark')).toBe(true)
  expect(document.documentElement.dataset.theme).toBe('dark')
  expect(localStorage.getItem('tema')).toBe('gelap')
  await w.get('[data-testid=pilih-tema]').setValue('terang')
  expect(document.documentElement.classList.contains('dark')).toBe(false)
  expect(localStorage.getItem('tema')).toBe('terang')
})

test('bahasa English mengganti label menu panel dan tersimpan', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(() =>
      Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ data: [] }),
      }),
    ),
  )
  const w = mount(Panel, {
    props: {
      role: 'owner',
      email: 'p@x.id',
      tenant: 'Warung',
      impersonasi: false,
      halaman: 'utama',
    },
  })
  expect(w.get('[data-testid=buka-penjualan]').text()).toBe('Penjualan')
  const pilih = mount(PilihTampilan)
  await pilih.get('[data-testid=pilih-bahasa]').setValue('en')
  expect(w.get('[data-testid=buka-penjualan]').text()).toBe('Sales')
  expect(w.get('[data-testid=buka-ganti-sandi]').text()).toBe(
    'Account security',
  )
  expect(localStorage.getItem('bahasa')).toBe('en')
  expect(document.documentElement.lang).toBe('en')
})

test('sakelar bilah atas mengganti tema dan bahasa', async () => {
  const { default: SakelarTampilan } = await import(
    './components/SakelarTampilan.vue'
  )
  aturTema('terang')
  const w = mount(SakelarTampilan)
  const tema = w.get('[data-testid=sakelar-tema]')
  expect(tema.attributes('aria-checked')).toBe('false')
  await tema.trigger('click')
  expect(document.documentElement.classList.contains('dark')).toBe(true)
  expect(tema.attributes('aria-checked')).toBe('true')
  await w.get('[data-testid=sakelar-bahasa]').trigger('click')
  expect(localStorage.getItem('bahasa')).toBe('en')
  expect(w.get('[data-testid=sakelar-bahasa]').attributes('aria-checked')).toBe(
    'true',
  )
})
