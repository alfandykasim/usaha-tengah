import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import App from './App.vue'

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

const admin = {
  email: 'a@x.id',
  role: 'superadmin',
  tenant: null,
  impersonated_by: null,
}
const pemilik = {
  email: 'p@x.id',
  role: 'owner',
  tenant: { nama: 'Warung' },
  impersonated_by: 'a',
}

afterEach(() => vi.unstubAllGlobals())

// Salinan seperti JSON dari jaringan; objek yang sama membuat Vue tidak melihat perubahan.
const salin = <T>(x: T): T => JSON.parse(JSON.stringify(x))

/** Server palsu bertingkah laku: menyimpan tenant/serial dan mencatat permintaan POST. */
function serverPalsu() {
  const tenant = [
    { id: 't1', nama: 'Warung', pemilik: [{ id: 'u1', email: 'p@x.id' }] },
  ]
  const serial: Record<string, unknown>[] = [
    {
      id: 's1',
      tenant_id: 't1',
      nama_di_serial: 'Warung',
      berakhir: '2030-01-31',
      maks_perangkat: 2,
      perangkat_terpakai: 1,
      status: 'aktif',
    },
  ]
  const posts: { url: string; body: unknown }[] = []
  let sebagai: Record<string, unknown> = admin
  const fetchMock = vi.fn((url: string, init?: RequestInit) => {
    if (init?.method === 'POST')
      posts.push({
        url,
        body: init.body ? JSON.parse(String(init.body)) : undefined,
      })
    if (url.endsWith('/auth/saya')) return Promise.resolve(ok(sebagai))
    if (url.endsWith('/admin/impersonate')) {
      sebagai = pemilik
      return Promise.resolve(ok(pemilik))
    }
    if (url.endsWith('/admin/tenant') && init?.method === 'POST') {
      tenant.push({
        id: 't2',
        nama: 'Toko Baru',
        pemilik: [{ id: 'u2', email: 'baru@x.id' }],
      })
      return Promise.resolve(ok({}))
    }
    if (url.endsWith('/admin/serial') && init?.method === 'POST')
      return Promise.resolve(
        tolak(400, 'Serial tidak valid. Periksa lagi huruf dan angkanya.'),
      )
    if (url.includes('/cabut')) {
      serial[0].status = 'dicabut'
      return Promise.resolve(ok({}))
    }
    if (url.endsWith('/admin/tenant')) return Promise.resolve(ok(salin(tenant)))
    if (url.endsWith('/admin/serial')) return Promise.resolve(ok(salin(serial)))
    if (url.includes('/kantor')) return Promise.resolve(ok([]))
    if (url.includes('/laporan/ringkasan'))
      return Promise.resolve(
        ok({
          data_per: [],
          total: { omzet: 0, jumlah_transaksi: 0, kas_masuk: 0, kas_keluar: 0 },
          periode: [],
        }),
      )
    if (url.includes('/laporan/penjualan'))
      return Promise.resolve(ok({ baris: [] }))
    return Promise.resolve(ok({ produk: [] }))
  })
  vi.stubGlobal('fetch', fetchMock)
  return { posts }
}

test('superadmin melihat tenant dan serial dengan pemakaian perangkat', async () => {
  serverPalsu()
  const w = mount(App)
  await flushPromises()
  expect(w.get('[data-testid=tenant]').text()).toContain('Warung')
  expect(w.get('[data-testid=tenant]').text()).toContain('p@x.id')
  expect(w.get('[data-testid=serial]').text()).toContain('perangkat 1/2')
})

test('membuat tenant mengirim isian dan memuat ulang daftar', async () => {
  const { posts } = serverPalsu()
  const w = mount(App)
  await flushPromises()
  await w.get('input[aria-label="Nama usaha"]').setValue('Toko Baru')
  await w.get('input[aria-label="Email pemilik"]').setValue('baru@x.id')
  await w
    .get('input[aria-label="Kata sandi sementara"]')
    .setValue('sementara-1')
  await w.findAll('form')[0].trigger('submit')
  await flushPromises()
  expect(posts.at(-1)).toEqual({
    url: '/api/v1/admin/tenant',
    body: { nama: 'Toko Baru', email: 'baru@x.id', kata_sandi: 'sementara-1' },
  })
  expect(w.get('[data-testid=tenant]').text()).toContain('Toko Baru')
})

test('galat server saat mendaftarkan serial ditampilkan', async () => {
  serverPalsu()
  const w = mount(App)
  await flushPromises()
  await w.get('select[aria-label="Tenant"]').setValue('t1')
  await w.get('textarea[aria-label="Serial"]').setValue('UK1.ngawur')
  await w.findAll('form')[1].trigger('submit')
  await flushPromises()
  expect(w.get('[role=alert]').text()).toBe(
    'Serial tidak valid. Periksa lagi huruf dan angkanya.',
  )
})

test('mencabut serial meminta konfirmasi lalu memuat ulang', async () => {
  const { posts } = serverPalsu()
  const konfirmasi = vi
    .fn()
    .mockReturnValueOnce(false)
    .mockReturnValueOnce(true)
  vi.stubGlobal('confirm', konfirmasi)
  const w = mount(App)
  await flushPromises()
  const tombol = () => w.get('[data-testid=serial] button')
  await tombol().trigger('click')
  await flushPromises()
  expect(posts.some((p) => p.url.includes('/cabut'))).toBe(false)
  await tombol().trigger('click')
  await flushPromises()
  expect(posts.at(-1)?.url).toBe('/api/v1/admin/serial/s1/cabut')
  expect(w.get('[data-testid=serial]').text()).toContain('dicabut')
  expect(w.find('[data-testid=serial] button').exists()).toBe(false)
})

test('Lihat sebagai memulai impersonate dan menampilkan spanduk', async () => {
  const { posts } = serverPalsu()
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=tenant] button').trigger('click')
  await flushPromises()
  expect(posts.at(-1)).toEqual({
    url: '/api/v1/admin/impersonate',
    body: { user_id: 'u1' },
  })
  expect(w.get('[data-testid=spanduk]').text()).toContain('p@x.id')
})
