import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import { KUERI_DESKTOP } from './lib/layout'
import Pengguna from './Pengguna.vue'

afterEach(() => vi.unstubAllGlobals())

function layar(desktop: boolean) {
  const asli = window.matchMedia.bind(window)
  vi.stubGlobal('matchMedia', (q: string) =>
    q === KUERI_DESKTOP
      ? Object.assign(new EventTarget(), { matches: desktop })
      : asli(q),
  )
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => ({
      ok: true,
      status: 200,
      json: async () => ({ data: [] }),
    })),
  )
}

test('Pengguna mobile: tambah pengguna dibuka di panel, bukan formulir sebaris', async () => {
  layar(false)
  const w = mount(Pengguna, {
    props: { saya: 'a@x.id' },
    attachTo: document.body,
  })
  await flushPromises()
  expect(w.find('form').exists()).toBe(false)
  await w.get('[data-testid=buka-tambah-pengguna]').trigger('click')
  expect(document.body.textContent).toContain('Tambah pengguna')
  expect(w.find('form').exists()).toBe(true)
  expect(w.find('table').exists()).toBe(false) // matriks hak berupa kartu
  w.unmount()
})

test('Pengguna desktop: formulir sebaris dan matriks berupa tabel', async () => {
  layar(true)
  const w = mount(Pengguna, {
    props: { saya: 'a@x.id' },
    attachTo: document.body,
  })
  await flushPromises()
  expect(w.find('form').exists()).toBe(true)
  expect(w.find('table').exists()).toBe(true)
  expect(w.find('[data-testid=buka-tambah-pengguna]').exists()).toBe(false)
  w.unmount()
})
