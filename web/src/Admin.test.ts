import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import App from './App.vue'
import { adaToast, jawabKonfirmasi, pantauToast, pilih } from './test-util'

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
    {
      id: 't1',
      nama: 'Warung',
      aktif: true,
      kantor: 1,
      serial: 1,
      bisa_dihapus: false,
      pemilik: [{ id: 'u1', email: 'p@x.id' }],
    },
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
  const catatan = [
    {
      id: 2,
      waktu: '2026-12-13T09:00:00Z',
      aktor: null,
      aksi: 'login.gagal',
      target: null,
      ip: '1.2.3.4',
    },
    {
      id: 1,
      waktu: '2026-12-13T08:00:00Z',
      aktor: { email: 'a@x.id' },
      aksi: 'tenant.buat',
      target: 't1',
      ip: null,
    },
  ]
  const posts: { url: string; body: unknown }[] = []
  const diminta: string[] = []
  let sebagai: Record<string, unknown> = admin
  const fetchMock = vi.fn((url: string, init?: RequestInit) => {
    if (init?.method === 'POST')
      posts.push({
        url,
        body: init.body ? JSON.parse(String(init.body)) : undefined,
      })
    if (url.includes('/admin/audit-log')) {
      diminta.push(url)
      const aksi = new URL(url, 'http://x').searchParams.get('aksi')
      return Promise.resolve(
        ok(catatan.filter((c) => !aksi || c.aksi === aksi)),
      )
    }
    if (url.endsWith('/auth/saya')) return Promise.resolve(ok(sebagai))
    if (url.endsWith('/admin/impersonate')) {
      sebagai = pemilik
      return Promise.resolve(ok(pemilik))
    }
    if (url.endsWith('/admin/tenant') && init?.method === 'POST') {
      tenant.push({
        id: 't2',
        nama: 'Toko Baru',
        aktif: true,
        kantor: 0,
        serial: 0,
        bisa_dihapus: true,
        pemilik: [{ id: 'u2', email: 'baru@x.id' }],
      })
      return Promise.resolve(ok({}))
    }
    if (url.endsWith('/admin/serial') && init?.method === 'POST')
      return Promise.resolve(
        tolak(400, 'Serial tidak valid. Periksa lagi huruf dan angkanya.'),
      )
    if (url.endsWith('/admin/serial/buat'))
      return Promise.resolve(ok({ serial: 'UK1.abc' }))
    if (url.includes('/cabut')) {
      serial[0].status = 'dicabut'
      return Promise.resolve(ok({}))
    }
    if (url.endsWith('/admin/tenant/t1'))
      return Promise.resolve(
        ok({
          id: 't1',
          nama: 'Warung',
          aktif: true,
          email_kontak: null,
          telepon: null,
          pengguna: [{ id: 'u1', email: 'p@x.id', role: 'owner', aktif: true }],
          kantor: [],
          serial: salin(serial).map((x: Record<string, unknown>) => ({
            id: x.id,
            nama: x.nama_di_serial,
            berakhir: x.berakhir,
            status: x.status,
            maks_perangkat: x.maks_perangkat,
            perangkat_terpakai: x.perangkat_terpakai,
          })),
        }),
      )
    if (url.endsWith('/admin/tenant')) return Promise.resolve(ok(salin(tenant)))
    if (url.endsWith('/admin/serial')) return Promise.resolve(ok(salin(serial)))
    if (url.endsWith('/pratinjau'))
      return Promise.resolve(
        ok({
          dari: '2026-12-01',
          sampai: '2026-12-14',
          total: {
            omzet: 12000,
            jumlah_transaksi: 3,
            kas_masuk: 12000,
            kas_keluar: 0,
          },
        }),
      )
    if (url.endsWith('/sinkron'))
      return Promise.resolve(ok({ kantor: [], token: [] }))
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
  return { posts, diminta, fetchMock }
}

async function bukaTab(w: ReturnType<typeof mount>, tab: string) {
  await w.get('[aria-label="Kelola Warung"]').trigger('click')
  await flushPromises()
  await w.get(`[data-testid=tab-${tab}]`).trigger('click')
  await flushPromises()
}

test('superadmin melihat tenant dan serial dengan pemakaian perangkat', async () => {
  serverPalsu()
  const w = mount(App)
  await flushPromises()
  expect(w.get('[data-testid=tenant]').text()).toContain('Warung')
  expect(w.get('[data-testid=tenant]').text()).toContain('p@x.id')
  await bukaTab(w, 'serial')
  expect(w.get('[data-testid=serial]').text()).toContain('1 dari 2')
})

test('membuat tenant mengirim isian dan memuat ulang daftar', async () => {
  const { posts } = serverPalsu()
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-tambah-tenant]').trigger('click')
  await w.get('input[aria-label="Nama usaha"]').setValue('Toko Baru')
  await w.get('input[aria-label="Email pemilik"]').setValue('baru@x.id')
  await w
    .get('input[aria-label="Kata sandi sementara"]')
    .setValue('sementara-1')
  await w.get('[data-testid=lembar] form').trigger('submit')
  await flushPromises()
  expect(posts.at(-1)).toEqual({
    url: '/api/v1/admin/tenant',
    body: {
      nama: 'Toko Baru',
      email: 'baru@x.id',
      kata_sandi: 'sementara-1',
      akun_ada: false,
    },
  })
  expect(w.get('[data-testid=tenant]').text()).toContain('Toko Baru')
})

test('galat server saat mendaftarkan serial ditampilkan', async () => {
  const toast = pantauToast()
  serverPalsu()
  const w = mount(App)
  await flushPromises()
  await bukaTab(w, 'serial')
  await w.get('[data-testid=buka-daftar-serial]').trigger('click')
  await w.get('[data-testid=lembar] textarea').setValue('UK1.ngawur')
  await w.get('[data-testid=lembar] form').trigger('submit')
  await flushPromises()
  expect(
    adaToast(toast, 'Serial tidak valid. Periksa lagi huruf dan angkanya.'),
  ).toBe(true)
  expect(w.find('[data-testid=lembar] [role=alert]').exists()).toBe(false)
})

test('mencabut serial meminta konfirmasi lewat dialog lalu memuat ulang', async () => {
  const { posts } = serverPalsu()
  const toast = pantauToast()
  const w = mount(App)
  await flushPromises()
  await bukaTab(w, 'serial')
  // Dijawab Batal: tidak ada yang dicabut.
  let tanya = jawabKonfirmasi(false)
  await w.get('[aria-label="Cabut serial Warung"]').trigger('click')
  await flushPromises()
  expect(tanya).toHaveBeenCalledWith(
    expect.objectContaining({ judul: 'Cabut serial?', bahaya: true }),
  )
  expect(posts.some((p) => p.url.includes('/cabut'))).toBe(false)
  tanya = jawabKonfirmasi(true)
  await w.get('[aria-label="Cabut serial Warung"]').trigger('click')
  await flushPromises()
  expect(posts.at(-1)?.url).toBe('/api/v1/admin/serial/s1/cabut')
  expect(adaToast(toast, 'Serial Warung dicabut.')).toBe(true)
  expect(w.get('[data-testid=serial]').text()).toContain('Dicabut')
  expect(w.find('[aria-label="Cabut serial Warung"]').exists()).toBe(false)
})

test('Lihat sebagai memulai impersonate dan menampilkan spanduk', async () => {
  const { posts } = serverPalsu()
  const w = mount(App)
  await flushPromises()
  await w.get('[aria-label="Lihat sebagai p@x.id"]').trigger('click')
  await flushPromises()
  expect(posts.at(-1)).toEqual({
    url: '/api/v1/admin/impersonate',
    body: { user_id: 'u1' },
  })
  expect(w.get('[data-testid=spanduk]').text()).toContain('p@x.id')
})

test('audit log tampil dan filter aksi meminta ulang ke server', async () => {
  const { diminta } = serverPalsu()
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-audit]').trigger('click')
  await flushPromises()
  const awal = w.get('[data-testid=audit]').text()
  expect(awal).toContain('login.gagal')
  expect(awal).toContain('1.2.3.4')
  expect(awal).toContain('a@x.id')
  await w.get('[data-testid=buka-filter]').trigger('click')
  await pilih(w, 'Filter aksi', 'tenant.buat')
  await flushPromises()
  expect(diminta.at(-1)).toBe('/api/v1/admin/audit-log?aksi=tenant.buat')
  const disaring = w.get('[data-testid=audit]').text()
  expect(disaring).toContain('tenant.buat')
  expect(disaring).not.toContain('login.gagal')
})

test('superadmin mencari akun tenant dan mereset kata sandi akun terpilih', async () => {
  const data = [
    {
      id: 'p1',
      email: 'pemilik@x.id',
      role: 'owner',
      aktif: true,
      tenants: [{ id: 't1', nama: 'Toko A' }],
    },
    {
      id: 'm1',
      email: 'manajer@x.id',
      role: 'manajer',
      aktif: false,
      tenants: [{ id: 't2', nama: 'Toko B' }],
    },
  ]
  const fetchMock = vi.fn((url: string, init?: RequestInit) => {
    if (url.endsWith('/auth/saya')) return Promise.resolve(ok(admin))
    if (url.endsWith('/admin/pengguna')) return Promise.resolve(ok(data))
    if (url.endsWith('/reset-kata-sandi') && init?.method === 'POST')
      return Promise.resolve(ok({ id: 'm1' }))
    return Promise.resolve(ok([]))
  })
  vi.stubGlobal('fetch', fetchMock)
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-admin-pengguna]').trigger('click')
  await flushPromises()
  await w.get('input[type=search]').setValue('Toko B')
  expect(w.get('[data-testid=akun-tenant]').text()).not.toContain(
    'pemilik@x.id',
  )
  expect(w.get('[data-testid=akun-tenant]').text()).toContain('Nonaktif')
  await w
    .findAll('[data-testid=akun-tenant] tbody button')
    .find((b) => b.text() === 'Reset kata sandi')
    ?.trigger('click')
  await w.get('input[type=password]').setValue('sementara-2')
  await w.get('form').trigger('submit')
  await flushPromises()
  expect(
    fetchMock.mock.calls.find(([, init]) => init?.method === 'POST'),
  ).toEqual([
    '/api/v1/admin/pengguna/m1/reset-kata-sandi',
    expect.objectContaining({
      body: JSON.stringify({ kata_sandi: 'sementara-2' }),
    }),
  ])
  expect(w.get('[role=status]').text()).toContain('manajer@x.id')
  expect(w.find('input[type=password]').exists()).toBe(false)
  w.unmount()
})

test('monitor sinkron menyaring status dan mempertahankan filter saat layout beralih', async () => {
  const monitor = new EventTarget() as MediaQueryList
  let desktop = false
  Object.defineProperty(monitor, 'matches', { get: () => desktop })
  const originalMatchMedia = window.matchMedia.bind(window)
  vi.stubGlobal('matchMedia', (query: string) =>
    query === '(min-width: 1024px)' ? monitor : originalMatchMedia(query),
  )
  const fetchMock = vi.fn((url: string) => {
    if (url.endsWith('/auth/saya')) return Promise.resolve(ok(admin))
    if (url.endsWith('/admin/monitor-sinkron')) {
      return Promise.resolve(
        ok([
          {
            tenant_id: 't1',
            tenant: 'Warung',
            kantor_id: 'k1',
            kantor: 'Pusat',
            terakhir_sinkron: null,
            skema_versi: null,
            status: 'belum_sinkron',
          },
          {
            tenant_id: 't2',
            tenant: 'Toko',
            kantor_id: 'k2',
            kantor: 'Cabang',
            terakhir_sinkron: '2026-12-11T00:00:00Z',
            skema_versi: 42,
            status: 'terlambat',
          },
        ]),
      )
    }
    return Promise.resolve(ok([]))
  })
  vi.stubGlobal('fetch', fetchMock)
  const wrapper = mount(App)
  await flushPromises()
  await wrapper.get('[data-testid=buka-monitor-sinkron]').trigger('click')
  await flushPromises()
  expect(wrapper.get('[data-testid=sinkron-mobile]').text()).toContain('Pusat')
  await wrapper.get('[data-testid=buka-filter]').trigger('click')
  await wrapper.get('select[aria-label=Status]').setValue('terlambat')
  expect(wrapper.get('[data-testid=sinkron-mobile]').text()).not.toContain(
    'Pusat',
  )

  desktop = true
  monitor.dispatchEvent(new Event('change'))
  await flushPromises()
  expect(wrapper.find('[data-testid=sinkron-mobile]').exists()).toBe(false)
  expect(wrapper.get('[data-testid=sinkron-desktop]').text()).toContain(
    'Cabang',
  )
  expect(wrapper.get('[data-testid=sinkron-desktop]').text()).not.toContain(
    'Pusat',
  )
  expect(
    fetchMock.mock.calls.filter(([url]) =>
      url.endsWith('/admin/monitor-sinkron'),
    ),
  ).toHaveLength(1)
  wrapper.unmount()
})

test('detail tenant terbuka dari Kartu dan pilihan mode tetap tersimpan', async () => {
  const { fetchMock: base } = serverPalsu()
  const response = {
    id: 't1',
    nama: 'Warung',
    aktif: true,
    email_kontak: 'kontak@x.id',
    telepon: null,
    pengguna: [{ id: 'u1', email: 'p@x.id', role: 'owner', aktif: true }],
    kantor: [{ id: 'k1', nama: 'Cabang Utama', terakhir_sinkron: null }],
    serial: [],
  }
  const fetchMock = vi.fn((url: string, init?: RequestInit) =>
    url.endsWith('/admin/tenant/t1')
      ? Promise.resolve(ok(response))
      : base(url, init),
  )
  vi.stubGlobal('fetch', fetchMock)
  const key = 'usahaku.tampilan.admin-tenant'
  try {
    const wrapper = mount(App)
    await flushPromises()
    const toggle = wrapper.get('[aria-label="Tampilan tenant"]')
    await toggle.get('button[aria-pressed="true"]').trigger('click')
    const card = toggle
      .findAll('button')
      .find((button) => button.text() === 'Kartu')
    await card?.trigger('click')
    expect(localStorage.getItem(key)).toBe('kartu')

    await wrapper.get('[aria-label="Kelola Warung"]').trigger('click')
    await flushPromises()
    expect(wrapper.get('h1').text()).toBe('Warung')
    expect(wrapper.text()).toContain('kontak@x.id')
    expect(wrapper.get('[data-testid=pratinjau]').text()).toContain(
      'Laporan bulan ini',
    )
    await wrapper.get('[data-testid=tab-kantor]').trigger('click')
    expect(wrapper.text()).toContain('Cabang Utama')
    const back = wrapper
      .findAll('button')
      .find((button) => button.text() === 'Semua tenant')
    await back?.trigger('click')
    expect(wrapper.get('h1').text()).toBe('Tenant')
    expect(toggle.get('button[aria-pressed="true"]').text()).toBe('Kartu')
    wrapper.unmount()
  } finally {
    localStorage.removeItem(key)
  }
})

test('membuat serial menampilkan teks serial sekali', async () => {
  const { posts } = serverPalsu()
  const w = mount(App)
  await flushPromises()
  await bukaTab(w, 'serial')
  await w.get('[data-testid=buka-buat-serial]').trigger('click')
  await w.get('input[maxlength="80"]').setValue('Warung Maju')
  await w.get('input[type=date]').setValue('2030-01-31')
  await w.get('[data-testid=lembar] form').trigger('submit')
  await flushPromises()
  expect(posts.some((p) => p.url.includes('/admin/serial/buat'))).toBe(true)
  expect(
    (w.get('textarea[readonly]').element as HTMLTextAreaElement).value,
  ).toBe('UK1.abc')
})
