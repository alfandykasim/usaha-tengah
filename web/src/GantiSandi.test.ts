import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import App from './App.vue'
import { adaToast, pantauToast } from './test-util'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
const tolak = (status: number, pesan: string) => ({
  ok: false,
  status,
  json: async () => ({ error: { pesan } }),
})
const pemilik = {
  email: 'p@x.id',
  role: 'owner',
  tenant: { nama: 'Warung' },
  impersonated_by: null,
}
const laporan = {
  data_per: [],
  total: { omzet: 0, jumlah_transaksi: 0, kas_masuk: 0, kas_keluar: 0 },
  periode: [],
}

afterEach(() => vi.unstubAllGlobals())

function server(saya: Record<string, unknown>, balasanGanti: () => unknown) {
  const posts: { url: string; body: unknown }[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn((url: string, init?: RequestInit) => {
      if (url.endsWith('/auth/ganti-kata-sandi')) {
        posts.push({ url, body: JSON.parse(String(init?.body)) })
        return Promise.resolve(balasanGanti())
      }
      if (url.endsWith('/auth/saya')) return Promise.resolve(ok(saya))
      if (url.includes('/laporan/ringkasan'))
        return Promise.resolve(ok(laporan))
      if (url.includes('/laporan/penjualan'))
        return Promise.resolve(ok({ baris: [] }))
      if (url.includes('/kantor')) return Promise.resolve(ok([]))
      if (url.includes('/admin/')) return Promise.resolve(ok([]))
      return Promise.resolve(ok({ produk: [] }))
    }),
  )
  return posts
}

const isi = async (
  w: ReturnType<typeof mount>,
  lama: string,
  baru: string,
  ulang: string,
) => {
  await w.get('[data-testid=buka-ganti-sandi]').trigger('click')
  await w.get('input[aria-label="Kata sandi lama"]').setValue(lama)
  await w.get('input[aria-label="Kata sandi baru"]').setValue(baru)
  await w.get('input[aria-label="Ulangi kata sandi baru"]').setValue(ulang)
  await w.get('form').trigger('submit')
  await flushPromises()
}

test('mengirim kata sandi lama dan baru lalu menampilkan keberhasilan', async () => {
  const posts = server(pemilik, () => ok({}))
  const w = mount(App)
  await flushPromises()
  await isi(w, 'lama-12345', 'baru-12345', 'baru-12345')
  expect(posts).toEqual([
    {
      url: '/api/v1/auth/ganti-kata-sandi',
      body: { kata_sandi_lama: 'lama-12345', kata_sandi_baru: 'baru-12345' },
    },
  ])
  expect(w.get('[role=status]').text()).toContain('Kata sandi diganti')
  expect(
    (w.get('input[aria-label="Kata sandi lama"]').element as HTMLInputElement)
      .value,
  ).toBe('')
})

test('pengulangan tidak sama tidak dikirim ke server', async () => {
  const toast = pantauToast()
  const posts = server(pemilik, () => ok({}))
  const w = mount(App)
  await flushPromises()
  await isi(w, 'lama-12345', 'baru-12345', 'beda-12345')
  expect(posts).toHaveLength(0)
  expect(adaToast(toast, 'tidak sama')).toBe(true)
})

test('galat server (kata sandi lama salah) ditampilkan', async () => {
  const toast = pantauToast()
  server(pemilik, () => tolak(403, 'Kata sandi lama salah.'))
  const w = mount(App)
  await flushPromises()
  await isi(w, 'salah-12345', 'baru-12345', 'baru-12345')
  expect(adaToast(toast, 'Kata sandi lama salah.')).toBe(true)
  expect(w.find('[role=alert]').exists()).toBe(false) // hanya toast, tanpa pesan di dalam form
})

test('sesi impersonate tidak melihat tombol ganti kata sandi', async () => {
  server({ ...pemilik, impersonated_by: 'admin-id' }, () => ok({}))
  const w = mount(App)
  await flushPromises()
  expect(w.find('[data-testid=buka-ganti-sandi]').exists()).toBe(false)
})

test('panel ganti kata sandi tidak terbawa ke akun berikutnya setelah keluar', async () => {
  server(pemilik, () => ok({}))
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-ganti-sandi]').trigger('click')
  expect(w.find('input[aria-label="Kata sandi lama"]').exists()).toBe(true)
  const keluar = w.findAll('button').find((b) => b.text() === 'Keluar')
  await keluar?.trigger('click')
  await flushPromises()
  await w.get('[data-testid=masuk]').trigger('click') // landing → form login
  await w.get('input[type=email]').setValue('p@x.id')
  await w.get('input[type=password]').setValue('apa-saja-123')
  await w.get('form').trigger('submit')
  await flushPromises()
  expect(w.find('[data-testid=buka-ganti-sandi]').exists()).toBe(true)
  expect(w.find('input[aria-label="Kata sandi lama"]').exists()).toBe(false)
})
