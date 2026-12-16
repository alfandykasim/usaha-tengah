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
const laporan = {
  data_per: [{ kantor_id: 'k1', nama: 'Pusat', terakhir_sinkron: null }],
  total: { omzet: 150000, jumlah_transaksi: 3, kas_masuk: 0, kas_keluar: 0 },
  periode: [],
}

afterEach(() => vi.unstubAllGlobals())

test('tanpa sesi menampilkan landing, tombol Masuk membuka form login', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn().mockResolvedValue(tolak(401, 'Sesi tidak valid')),
  )
  const w = mount(App)
  await flushPromises()
  expect(w.find('input[type=email]').exists()).toBe(false)
  expect(w.get('h1').text()).toContain('Kasir untuk usaha kecil')
  await w.get('[data-testid=masuk]').trigger('click')
  expect(w.find('input[type=email]').exists()).toBe(true)
  expect(w.find('h1').text()).toBe('Masuk')
})

test('tanpa sesi menampilkan login, galat server ditampilkan sebagai toast', async () => {
  const toast = pantauToast()
  const fetchMock = vi.fn((url: string) =>
    Promise.resolve(
      url.includes('/auth/login')
        ? tolak(401, 'Email atau kata sandi salah')
        : tolak(401, 'Sesi tidak valid'),
    ),
  )
  vi.stubGlobal('fetch', fetchMock)
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=masuk]').trigger('click')
  await w.get('input[type=email]').setValue('a@b.id')
  await w.get('input[type=password]').setValue('salah')
  await w.get('form').trigger('submit')
  await flushPromises()
  expect(adaToast(toast, 'Email atau kata sandi salah')).toBe(true)
  expect(w.find('form [role=alert]').exists()).toBe(false)
})

test('dengan sesi menampilkan ringkasan laporan dalam rupiah', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn((url: string) => {
      if (url.includes('/auth/saya'))
        return Promise.resolve(
          ok({
            email: 'p@x.id',
            role: 'owner',
            tenant: null,
            impersonated_by: null,
          }),
        )
      if (url.includes('/kantor')) return Promise.resolve(ok([]))
      if (url.includes('/laporan/dasbor'))
        return Promise.resolve(
          ok({
            dasbor: {
              pemasukan: 150000,
              pengeluaran: 0,
              bersih: 150000,
              transaksi: 3,
              piutang: 0,
              laba_kotor: 0,
              per_modul: [],
              terlaris: [{ nama: 'Kopi', qty: 3, total: 9000 }],
              stok_menipis: [
                { produk_id: '1', nama: 'Gula', stok: 3, min_stok: 10 },
              ],
              laundry_berjalan: 0,
              jadwal_hari_ini: 0,
              tagihan_sewa_belum: 0,
            },
          }),
        )
      if (url.includes('/laporan/ringkasan'))
        return Promise.resolve(ok(laporan))
      if (url.includes('/laporan/penjualan'))
        return Promise.resolve(ok({ baris: [] }))
      return Promise.resolve(ok({ produk: [] }))
    }),
  )
  const w = mount(App)
  await flushPromises()
  expect(w.get('[data-testid=ringkasan]').text()).toContain('150.000')
  expect(w.text()).not.toContain('Kasir untuk usaha kecil')
})

test('sesi impersonate menampilkan spanduk, berhenti kembali ke superadmin', async () => {
  const pemilik = {
    email: 'p@x.id',
    role: 'owner',
    tenant: { nama: 'Warung' },
    impersonated_by: 'a',
  }
  const admin = {
    email: 'a@x.id',
    role: 'superadmin',
    tenant: null,
    impersonated_by: null,
  }
  vi.stubGlobal(
    'fetch',
    vi.fn((url: string) => {
      if (url.includes('/auth/saya')) return Promise.resolve(ok(pemilik))
      if (url.includes('/impersonate/berhenti'))
        return Promise.resolve(ok(admin))
      if (url.includes('/admin/')) return Promise.resolve(ok([]))
      if (url.includes('/kantor')) return Promise.resolve(ok([]))
      if (url.includes('/laporan/ringkasan'))
        return Promise.resolve(ok(laporan))
      if (url.includes('/laporan/penjualan'))
        return Promise.resolve(ok({ baris: [] }))
      return Promise.resolve(ok({ produk: [] }))
    }),
  )
  const w = mount(App)
  await flushPromises()
  expect(w.get('[data-testid=spanduk]').text()).toContain('p@x.id')
  await w.get('[data-testid=spanduk] button').trigger('click')
  await flushPromises()
  expect(w.find('[data-testid=spanduk]').exists()).toBe(false)
  expect(w.text()).toContain('Superadmin')
})

test('server mati: login menampilkan pesan yang jelas, bukan "Terjadi kesalahan"', async () => {
  const mati = {
    ok: false,
    status: 502,
    json: async () => Promise.reject(new Error('bukan JSON')),
  }
  const toast = pantauToast()
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(mati))
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=masuk]').trigger('click') // landing → form login
  await w.get('input[type=email]').setValue('a@b.id')
  await w.get('input[type=password]').setValue('x')
  await w.get('form').trigger('submit')
  await flushPromises()
  expect(adaToast(toast, 'Server tidak terjangkau')).toBe(true)
  vi.stubGlobal(
    'fetch',
    vi.fn().mockRejectedValue(new TypeError('Failed to fetch')),
  )
  await w.get('form').trigger('submit')
  await flushPromises()
  expect(
    toast.mock.calls.filter(([o]) =>
      String(o.description).includes('Server tidak terjangkau'),
    ),
  ).toHaveLength(2)
})

test('login dev: akun seed tampil bila server mengaktifkannya, klik masuk tanpa kata sandi', async () => {
  const fetchMock = vi.fn((url: string, _init?: RequestInit) => {
    if (url.includes('/auth/dev/akun'))
      return Promise.resolve(
        ok([{ email: 'pemilik@contoh.id', role: 'owner' }]),
      )
    if (url.includes('/auth/dev/masuk')) return Promise.resolve(ok({}))
    return Promise.resolve(tolak(401, 'Sesi tidak valid'))
  })
  vi.stubGlobal('fetch', fetchMock)
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=masuk]').trigger('click')
  await flushPromises()
  await w.get('[data-testid=akun-dev] button').trigger('click')
  await flushPromises()
  const post = fetchMock.mock.calls.find(([u]) =>
    String(u).includes('/auth/dev/masuk'),
  )
  expect(JSON.parse(String(post?.[1]?.body))).toEqual({
    email: 'pemilik@contoh.id',
  })
})

test('login dev: tanpa DEV_LOGIN (404) bagian dev tidak tampil', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn().mockResolvedValue(tolak(404, 'Tidak ditemukan')),
  )
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=masuk]').trigger('click')
  await flushPromises()
  expect(w.find('[data-testid=akun-dev]').exists()).toBe(false)
})

test.each([
  ['owner', null, true],
  ['manajer', null, false],
  ['owner', 'admin-id', false],
] as const)(
  'menu Pengguna untuk %s dengan impersonasi %s',
  async (role, impersonated_by, visible) => {
    const fetchMock = vi.fn((url: string) =>
      Promise.resolve(
        url.endsWith('/auth/saya')
          ? ok({
              email: 'pemilik@contoh.id',
              role,
              tenant: { nama: 'Toko' },
              impersonated_by,
            })
          : url.endsWith('/pengguna')
            ? ok([{ id: '1', email: 'pemilik@contoh.id', role, aktif: true }])
            : ok({ ...laporan, baris: [], produk: [] }),
      ),
    )
    vi.stubGlobal('fetch', fetchMock)
    const w = mount(App)
    await flushPromises()
    const menu = w.find('[data-testid=buka-pengguna]')
    expect(menu.exists()).toBe(visible)
    expect(w.find('[data-testid=buka-pengaturan]').exists()).toBe(visible)
    if (visible) {
      await menu.trigger('click')
      await flushPromises()
      expect(w.get('[data-testid=matriks]').text()).toContain('Manajer')
      expect(w.get('[data-testid=pengguna]').text()).toContain('(Anda)')
    } else {
      expect(
        fetchMock.mock.calls.some(([url]) => url.endsWith('/pengguna')),
      ).toBe(false)
    }
    w.unmount()
  },
)

test('pemilik dapat menyimpan profil usaha dan nama di sidebar ikut berubah', async () => {
  const fetchMock = vi.fn((url: string, options?: RequestInit) => {
    if (url.endsWith('/auth/saya')) {
      return Promise.resolve(
        ok({
          email: 'pemilik@contoh.id',
          role: 'owner',
          tenant: { nama: 'Toko Lama' },
          impersonated_by: null,
        }),
      )
    }
    if (url.endsWith('/tenant/profil')) {
      return Promise.resolve(
        ok(
          options?.method === 'PUT'
            ? {
                nama: 'Toko Baru',
                email_kontak: 'toko@contoh.id',
                telepon: null,
              }
            : { nama: 'Toko Lama', email_kontak: null, telepon: null },
        ),
      )
    }
    return Promise.resolve(ok({ ...laporan, baris: [], produk: [] }))
  })
  vi.stubGlobal('fetch', fetchMock)
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-pengaturan]').trigger('click')
  await flushPromises()
  expect(
    (w.get('input[autocomplete=organization]').element as HTMLInputElement)
      .value,
  ).toBe('Toko Lama')
  expect(w.get('button[type=submit]').attributes('disabled')).toBeDefined()
  expect(w.get('[data-testid=ekspor-usaha]').attributes('href')).toBe(
    '/api/v1/usaha/ekspor',
  )
  await w.get('input[autocomplete=organization]').setValue('Toko Baru')
  await w.get('input[type=email]').setValue('toko@contoh.id')
  await w.get('form').trigger('submit')
  await flushPromises()
  expect(
    fetchMock.mock.calls.find(([, options]) => options?.method === 'PUT')?.[1]
      ?.body,
  ).toBe(
    JSON.stringify({
      nama: 'Toko Baru',
      email_kontak: 'toko@contoh.id',
      telepon: '',
    }),
  )
  expect(w.get('aside').text()).toContain('Toko Baru')
  expect(w.get('[role=status]').text()).toContain('Profil usaha tersimpan.')
  w.unmount()
})
