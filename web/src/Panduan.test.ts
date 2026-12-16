import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import App from './App.vue'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
const pemilik = {
  email: 'p@x.id',
  role: 'owner',
  tenant: { nama: 'Warung' },
  impersonated_by: null,
}
const admin = {
  email: 'a@x.id',
  role: 'superadmin',
  tenant: null,
  impersonated_by: null,
}
const laporan = {
  data_per: [],
  total: { omzet: 0, jumlah_transaksi: 0, kas_masuk: 0, kas_keluar: 0 },
  periode: [],
}

afterEach(() => vi.unstubAllGlobals())

function sebagai(saya: Record<string, unknown>) {
  vi.stubGlobal(
    'fetch',
    vi.fn((url: string) => {
      if (url.endsWith('/auth/saya')) return Promise.resolve(ok(saya))
      if (url.includes('/laporan/ringkasan'))
        return Promise.resolve(ok(laporan))
      if (url.includes('/laporan/penjualan'))
        return Promise.resolve(ok({ baris: [] }))
      if (url.includes('/kantor') || url.includes('/admin/'))
        return Promise.resolve(ok([]))
      return Promise.resolve(ok({ produk: [] }))
    }),
  )
}

const buka = async (w: ReturnType<typeof mount>) => {
  await w.get('[data-testid=buka-panduan]').trigger('click')
  return w.get('[data-testid=panduan]')
}

test('pemilik membuka panduan tanpa bagian superadmin, lalu kembali ke laporan', async () => {
  sebagai(pemilik)
  const w = mount(App)
  await flushPromises()
  const panduan = await buka(w)
  expect(panduan.text()).toContain('Ganti kata sandi')
  expect(panduan.text()).toContain('Menyalakan verifikasi dua langkah')
  expect(panduan.text()).toContain('Membaca laporan')
  expect(panduan.text()).toContain('Unduh CSV (Excel) dan cetak PDF')
  expect(panduan.find('#p-perhatian').text()).toContain('Perlu perhatian')
  expect(panduan.text()).not.toContain('Superadmin:')
  expect(panduan.findAll('img').map((i) => i.attributes('src'))).toEqual([
    '/panduan/masuk.png',
    '/panduan/ganti-sandi.png',
    '/panduan/dua-langkah.png',
    '/panduan/laporan.png',
    '/panduan/perhatian.png',
  ])
  expect(w.find('[data-testid=ringkasan]').exists()).toBe(false)
  await panduan.get('button').trigger('click')
  expect(w.find('[data-testid=panduan]').exists()).toBe(false)
})

test('superadmin melihat bagian superadmin dan semua gambar mengarah ke /panduan/', async () => {
  sebagai(admin)
  const w = mount(App)
  await flushPromises()
  const panduan = await buka(w)
  expect(panduan.text()).toContain('Superadmin: tenant dan serial')
  expect(panduan.text()).toContain('Lihat sebagai')
  expect(panduan.text()).toContain('Superadmin: menu Pengguna')
  expect(panduan.text()).toContain('Superadmin: pengaturan sistem')
  expect(panduan.find('#p-perhatian').exists()).toBe(false)
  const gambar = panduan.findAll('img').map((i) => i.attributes('src'))
  expect(gambar).toEqual([
    '/panduan/masuk.png',
    '/panduan/ganti-sandi.png',
    '/panduan/dua-langkah.png',
    '/panduan/laporan.png',
    '/panduan/superadmin.png',
    '/panduan/lihat-sebagai.png',
    '/panduan/aplikasi.png',
  ])
  expect(panduan.findAll('img').every((i) => i.attributes('alt'))).toBe(true)
})

test('sesi impersonate melihat panduan tanpa bagian superadmin', async () => {
  sebagai({ ...pemilik, impersonated_by: 'admin-id' })
  const w = mount(App)
  await flushPromises()
  expect((await buka(w)).text()).not.toContain('Superadmin:')
})
