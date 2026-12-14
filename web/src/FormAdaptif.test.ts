import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import { KUERI_DESKTOP } from './lib/layout'
import PengaturanAplikasi from './PengaturanAplikasi.vue'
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

test('Pengguna desktop: tambah pengguna dibuka di panel dan matriks berupa tabel', async () => {
  layar(true)
  const w = mount(Pengguna, {
    props: { saya: 'a@x.id' },
    attachTo: document.body,
  })
  await flushPromises()
  expect(w.find('form').exists()).toBe(false)
  expect(w.find('table').exists()).toBe(true)
  await w.get('[data-testid=buka-tambah-pengguna]').trigger('click')
  expect(w.find('[data-testid=lembar] form').exists()).toBe(true)
})

test('Pengaturan aplikasi: akun tampil dan pilihan tampilan bisa diatur ulang', async () => {
  localStorage.setItem('usahaku.tampilan.kas', 'kartu')
  const w = mount(PengaturanAplikasi, {
    props: {
      email: 'p@x.id',
      role: 'owner',
      tenant: 'Warung',
      impersonasi: false,
    },
  })
  expect(w.text()).toContain('p@x.id')
  expect(w.text()).toContain('Pemilik')
  await w.get('[data-testid=atur-ulang-tampilan]').trigger('click')
  expect(localStorage.getItem('usahaku.tampilan.kas')).toBeNull()
  await w.get('[data-testid=ganti-sandi]').trigger('click')
  expect(w.emitted('sandi')).toHaveLength(1)
})
