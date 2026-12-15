import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import App from './App.vue'
import Landing from './Landing.vue'
import { kosong } from './lib/landing'
import { KUERI_DESKTOP } from './lib/layout'
import { jawabKonfirmasi, pilih } from './test-util'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})

let terpasang: VueWrapper | null = null
afterEach(() => {
  terpasang?.unmount()
  terpasang = null
  vi.unstubAllGlobals()
})

/** Mengganti matchMedia agar lebar layar bisa diatur dari tes (P28: 1024 px ke atas = desktop). */
function layar(awal: 'mobile' | 'desktop') {
  const kueri = new EventTarget() as MediaQueryList
  let desktop = awal === 'desktop'
  Object.defineProperty(kueri, 'matches', { get: () => desktop })
  const asli = window.matchMedia.bind(window)
  vi.stubGlobal('matchMedia', (q: string) =>
    q === KUERI_DESKTOP ? kueri : asli(q),
  )
  return async (tujuan: 'mobile' | 'desktop') => {
    desktop = tujuan === 'desktop'
    kueri.dispatchEvent(new Event('change'))
    await flushPromises()
  }
}

function pasang<T>(komponen: T) {
  // biome-ignore lint/suspicious/noExplicitAny: komponen SFC apa saja
  const w = mount(komponen as any, { attachTo: document.body })
  terpasang = w
  return w
}

const pemilik = {
  email: 'p@x.id',
  role: 'owner',
  tenant: { nama: 'Warung' },
  impersonated_by: null,
}

function serverPemilik(saya: Record<string, unknown> = pemilik) {
  const fetchMock = vi.fn((url: string) => {
    if (url.endsWith('/auth/saya')) return Promise.resolve(ok(saya))
    if (url.endsWith('/kantor'))
      return Promise.resolve(
        ok([
          { kantor_id: 'k1', nama: 'Pusat' },
          { kantor_id: 'k2', nama: 'Cabang' },
        ]),
      )
    if (url.includes('/laporan/ringkasan'))
      return Promise.resolve(
        ok({
          data_per: [
            { kantor_id: 'k1', nama: 'Pusat', terakhir_sinkron: null },
          ],
          total: {
            omzet: 1000,
            jumlah_transaksi: 2,
            kas_masuk: 0,
            kas_keluar: 0,
          },
          periode: [],
        }),
      )
    if (url.includes('/laporan/dasbor'))
      return Promise.resolve(
        ok({
          dasbor: {
            pemasukan: 0,
            pengeluaran: 0,
            bersih: 0,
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
    if (url.includes('/laporan/penjualan'))
      return Promise.resolve(
        ok({
          baris: [
            {
              kantor_id: 'k1',
              produk_id: 'a',
              nama: 'Kopi',
              qty: 3,
              omzet: 9000,
              laba: 3000,
            },
          ],
        }),
      )
    if (url.includes('/laporan/stok'))
      return Promise.resolve(
        ok({
          produk: [
            {
              kantor_id: 'k1',
              produk_id: 1,
              nama: 'Gula',
              stok: 1,
              min_stok: 5,
              menipis: true,
            },
          ],
        }),
      )
    return Promise.resolve(ok([]))
  })
  vi.stubGlobal('fetch', fetchMock)
  return fetchMock
}

test('mobile: bilah atas berisi judul halaman dan menu yang bisa ditutup dengan Escape', async () => {
  layar('mobile')
  serverPemilik()
  const w = pasang(App)
  await flushPromises()
  expect(w.find('[data-testid=bilah-desktop]').exists()).toBe(false)
  expect(w.get('[data-testid=judul-halaman]').text()).toBe('Dasbor')
  const tombol = w.get('button[aria-label="Buka menu"]')
  expect(tombol.attributes('aria-expanded')).toBe('false')
  await tombol.trigger('click')
  await flushPromises()
  expect(tombol.attributes('aria-expanded')).toBe('true')
  expect(document.activeElement?.getAttribute('aria-label')).toBe('Tutup menu')
  await w.get('#sidebar-panel').trigger('keydown', { key: 'Escape' })
  await flushPromises()
  expect(tombol.attributes('aria-expanded')).toBe('false')
  expect(document.activeElement).toBe(tombol.element)
})

test('menu terbuka di mobile tertutup saat layout beralih ke desktop', async () => {
  const ubah = layar('mobile')
  serverPemilik()
  const w = pasang(App)
  await flushPromises()
  await w.get('button[aria-label="Buka menu"]').trigger('click')
  await ubah('desktop')
  expect(w.find('[data-testid=bilah-mobile]').exists()).toBe(false)
  expect(w.get('[data-testid=bilah-desktop]').text()).toContain('Dasbor')
  await ubah('mobile')
  expect(
    w.get('button[aria-label="Buka menu"]').attributes('aria-expanded'),
  ).toBe('false')
})

test('dasbor mobile memakai kartu untuk barang terlaris, stok menipis, dan status kantor', async () => {
  layar('mobile')
  serverPemilik()
  const w = pasang(App)
  await flushPromises()
  expect(w.find('table').exists()).toBe(false)
  expect(w.get('[data-testid=terlaris]').text()).toContain('Kopi')
  expect(w.get('[data-testid=menipis]').text()).toContain('Gula')
  expect(w.get('[data-testid=menipis]').text()).toContain('Minimum')
  expect(w.get('[data-testid=status-kantor]').text()).toContain('Pusat')
})

test('filter: menutup tanpa Terapkan membuang draf, Terapkan memuat ulang, chip menampilkan filter aktif', async () => {
  const ubah = layar('mobile')
  const fetchMock = serverPemilik()
  const w = pasang(App)
  await flushPromises()
  const ringkas = () => w.get('[data-testid=chip-filter]').text()
  const urlRingkasan = () =>
    fetchMock.mock.calls
      .map(([url]) => url)
      .filter((url) => url.includes('/laporan/ringkasan'))
  expect(ringkas()).not.toContain('Kantor:')

  await w.get('[data-testid=buka-filter]').trigger('click')
  await pilih(w, 'Kantor', 'k:k2')
  await w.get('[aria-label="Tutup panel"]').trigger('click')
  await flushPromises()
  expect(w.find('[data-testid=lembar]').exists()).toBe(false)
  expect(ringkas()).not.toContain('Kantor:')
  expect(urlRingkasan().some((url) => url.includes('k2'))).toBe(false)

  await w.get('[data-testid=buka-filter]').trigger('click')
  await pilih(w, 'Kantor', 'k:k2')
  await w.get('[data-testid=terapkan-filter]').trigger('click')
  await flushPromises()
  expect(ringkas()).toContain('Cabang')
  expect(urlRingkasan().at(-1)).toContain('k2')

  await ubah('desktop')
  expect(ringkas()).toContain('Cabang')
  expect(
    fetchMock.mock.calls.filter(([url]) => url.endsWith('/kantor')),
  ).toHaveLength(1)
})

test('mobile: identitas Lihat sebagai tampil di bawah bilah atas dengan tombol Berhenti', async () => {
  layar('mobile')
  serverPemilik({ ...pemilik, impersonated_by: 'a' })
  const w = pasang(App)
  await flushPromises()
  const spanduk = w.get('[data-testid=spanduk]')
  expect(spanduk.text()).toContain('Melihat sebagai')
  expect(spanduk.text()).toContain('p@x.id')
  expect(spanduk.get('button').text()).toBe('Berhenti')
})

test('landing mobile: menu bagian terbuka di panel, Escape menutup, fokus kembali ke tombolnya', async () => {
  layar('mobile')
  const konten = {
    ...kosong(),
    whatsapp: '6281234567890',
    paket: [
      {
        nama: 'Dasar',
        harga: 'Rp 150.000',
        periode: 'per tahun',
        fitur: ['Kasir'],
        sorot: true,
      },
      {
        nama: 'Plus',
        harga: 'Rp 250.000',
        periode: 'per tahun',
        fitur: ['Kasir'],
        sorot: false,
      },
    ],
  }
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(ok(konten)))
  const w = pasang(Landing)
  await flushPromises()
  expect(w.get('[data-testid=masuk]').text()).toBe('Masuk')
  expect(w.findAll('[data-testid=harga] h3').length).toBeGreaterThan(0)
  const tombol = w.get('[data-testid=buka-bagian]')
  await tombol.trigger('click')
  await flushPromises()
  const lembar = w.get('[data-testid=lembar]')
  expect(lembar.text()).toContain('Harga')
  expect(lembar.text()).toContain('Kontak')
  await w.get('[role=dialog]').trigger('keydown', { key: 'Escape' })
  await flushPromises()
  expect(w.find('[data-testid=lembar]').exists()).toBe(false)
  expect(document.activeElement).toBe(tombol.element)
})

const admin = {
  email: 'a@x.id',
  role: 'superadmin',
  tenant: null,
  impersonated_by: null,
}

function serverAdmin() {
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
  const posts: string[] = []
  const fetchMock = vi.fn((url: string, init?: RequestInit) => {
    if (init?.method === 'POST') posts.push(url)
    if (url.endsWith('/auth/saya')) return Promise.resolve(ok(admin))
    if (url.includes('/cabut')) {
      serial[0].status = 'dicabut'
      return Promise.resolve(ok({}))
    }
    if (url.endsWith('/admin/tenant') && init?.method === 'POST')
      return Promise.resolve(ok({}))
    if (url.endsWith('/admin/tenant/t1'))
      return Promise.resolve(
        ok({
          id: 't1',
          nama: 'Warung',
          aktif: true,
          email_kontak: null,
          telepon: null,
          pengguna: [],
          kantor: [],
          serial: serial.map((x) => ({
            id: x.id,
            nama: x.nama_di_serial,
            berakhir: x.berakhir,
            status: x.status,
            maks_perangkat: x.maks_perangkat,
            perangkat_terpakai: x.perangkat_terpakai,
          })),
        }),
      )
    if (url.endsWith('/admin/tenant'))
      return Promise.resolve(
        ok([
          {
            id: 't1',
            nama: 'Warung',
            pemilik: [{ id: 'u1', email: 'p@x.id' }],
          },
        ]),
      )
    if (url.endsWith('/admin/serial'))
      return Promise.resolve(ok(JSON.parse(JSON.stringify(serial))))
    if (url.includes('/admin/audit-log'))
      return Promise.resolve(
        ok([
          {
            id: 1,
            waktu: '2026-12-13T08:00:00Z',
            aktor: { email: 'a@x.id' },
            aksi: 'tenant.buat',
            target: 't1',
            ip: '1.2.3.4',
          },
        ]),
      )
    if (url.endsWith('/admin/pengguna'))
      return Promise.resolve(
        ok([
          {
            id: 'm1',
            email: 'manajer@x.id',
            role: 'manajer',
            aktif: true,
            tenants: [{ id: 't1', nama: 'Warung' }],
          },
        ]),
      )
    return Promise.resolve(ok([]))
  })
  vi.stubGlobal('fetch', fetchMock)
  return posts
}

test('superadmin: formulir tenant di panel dan isiannya bertahan saat beralih layout', async () => {
  const ubah = layar('mobile')
  const posts = serverAdmin()
  const w = pasang(App)
  await flushPromises()
  expect(w.find('input[aria-label="Nama usaha"]').exists()).toBe(false)
  await w.get('[data-testid=buka-tambah-tenant]').trigger('click')
  await w
    .get('[data-testid=lembar] input[aria-label="Nama usaha"]')
    .setValue('Toko Baru')
  await ubah('desktop')
  expect(
    (
      w.get('[data-testid=lembar] input[aria-label="Nama usaha"]')
        .element as HTMLInputElement
    ).value,
  ).toBe('Toko Baru')
  await ubah('mobile')
  await w.get('input[aria-label="Email pemilik"]').setValue('baru@x.id')
  await w
    .get('input[aria-label="Kata sandi sementara"]')
    .setValue('sementara-1')
  await w.get('[data-testid=lembar] form').trigger('submit')
  await flushPromises()
  expect(posts.at(-1)).toBe('/api/v1/admin/tenant')
  expect(w.find('[data-testid=lembar]').exists()).toBe(false)
})

test('superadmin mobile: mencabut serial lewat dialog konfirmasi aplikasi, bukan dialog peramban', async () => {
  layar('mobile')
  const posts = serverAdmin()
  const tanya = jawabKonfirmasi(true)
  const bawaan = vi.fn(() => true)
  vi.stubGlobal('confirm', bawaan)
  const w = pasang(App)
  await flushPromises()
  await w.get('[aria-label="Kelola Warung"]').trigger('click')
  await flushPromises()
  await w.get('[data-testid=tab-serial]').trigger('click')
  await w.get('[aria-label="Cabut serial Warung"]').trigger('click')
  await flushPromises()
  expect(tanya).toHaveBeenCalledWith(
    expect.objectContaining({ judul: 'Cabut serial?' }),
  )
  expect(bawaan).not.toHaveBeenCalled()
  expect(posts.at(-1)).toBe('/api/v1/admin/serial/s1/cabut')
  expect(w.get('[data-testid=serial]').text()).toContain('Dicabut')
})

test('superadmin mobile: audit log tampil sebagai kartu lengkap', async () => {
  layar('mobile')
  serverAdmin()
  const w = pasang(App)
  await flushPromises()
  await w.get('[data-testid=buka-audit]').trigger('click')
  await flushPromises()
  const daftar = w.get('[data-testid=audit]').text()
  expect(daftar).toContain('tenant.buat')
  expect(daftar).toContain('a@x.id')
  expect(daftar).toContain('1.2.3.4')
})

test('superadmin mobile: reset kata sandi dibuka di panel terpisah', async () => {
  layar('mobile')
  serverAdmin()
  const w = pasang(App)
  await flushPromises()
  await w.get('[data-testid=buka-admin-pengguna]').trigger('click')
  await flushPromises()
  expect(w.find('input[type=password]').exists()).toBe(false)
  await w
    .findAll('[data-testid=akun-tenant] li button')
    .find((b) => b.text() === 'Reset kata sandi')
    ?.trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=lembar]').text()).toContain('manajer@x.id')
  expect(document.activeElement).toBe(
    w.get('[data-testid=lembar] input[type=password]').element,
  )
  await w
    .get('[data-testid=lembar] input[type=password]')
    .setValue('sementara-2')
  await w.get('[data-testid=lembar] form').trigger('submit')
  await flushPromises()
  expect(w.find('[data-testid=lembar]').exists()).toBe(false)
  expect(w.get('[role=status]').text()).toContain('manajer@x.id')
})
