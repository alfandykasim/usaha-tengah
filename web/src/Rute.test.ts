import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import App from './App.vue'
import TabelRekaman from './components/TabelRekaman.vue'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => vi.unstubAllGlobals())

function server(role: string) {
  const kosong = {
    total: {
      omzet: 0,
      jumlah_transaksi: 0,
      kas_masuk: 0,
      kas_keluar: 0,
      masuk: 0,
      keluar: 0,
      saldo: 0,
    },
    per_metode: [],
    periode: [],
    produk: [],
    baris: [],
    data_per: [],
  }
  const detail = {
    id: 't1',
    nama: 'Warung',
    aktif: true,
    email_kontak: null,
    telepon: null,
    pengguna: [],
    kantor: [],
    serial: [],
  }
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      if (url.includes('/auth/saya'))
        return ok({
          email: 'p@x.id',
          role,
          tenant: role === 'owner' ? { nama: 'Warung' } : null,
          impersonated_by: null,
        })
      if (url.endsWith('/admin/tenant/t1')) return ok(detail)
      if (url.includes('/admin/') || url.endsWith('/kantor')) return ok([])
      return ok(kosong)
    }),
  )
}

test('masuk ke alamat awal mengarahkan ke halaman panel; menu mengubah URL', async () => {
  server('owner')
  const w = mount(App)
  await flushPromises()
  expect(window.location.pathname).toBe('/panel/dasbor')
  await w.get('[data-testid=buka-kas]').trigger('click')
  await flushPromises()
  expect(window.location.pathname).toBe('/panel/kas')
  expect(w.get('h1').text()).toBe('Kas')
})

test('alamat panel dibuka langsung (muat ulang) dan tombol Kembali memulihkan halaman', async () => {
  server('owner')
  window.history.replaceState(null, '', '/panel/stok')
  const w = mount(App)
  await flushPromises()
  expect(w.get('h1').text()).toBe('Stok')
  await w.get('[data-testid=buka-kas]').trigger('click')
  await flushPromises()
  expect(w.get('h1').text()).toBe('Kas')
  window.history.back()
  window.dispatchEvent(new PopStateEvent('popstate'))
  await flushPromises()
  expect(window.location.pathname).toBe('/panel/stok')
  expect(w.get('h1').text()).toBe('Stok')
})

test('tab dan filter tersimpan di URL dan dibaca saat dibuka', async () => {
  server('owner')
  window.history.replaceState(
    null,
    '',
    '/panel/keuangan?tab=kasir&dari=2026-12-01&sampai=2026-12-14',
  )
  const w = mount(App)
  await flushPromises()
  expect(w.get('[data-tab=kasir]').attributes('aria-selected')).toBe('true')
  await w.get('[data-tab=pajak]').trigger('click')
  await flushPromises()
  expect(window.location.search).toContain('tab=pajak')
  expect(window.location.search).toContain('dari=2026-12-01')
})

test('superadmin: detail tenant dan tabnya ada di URL', async () => {
  server('superadmin')
  window.history.replaceState(null, '', '/panel/tenant?tenant=t1&tab=serial')
  mount(App)
  await flushPromises()
  expect(window.location.search).toBe('?tenant=t1&tab=serial')
})

test('login punya alamat sendiri', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) =>
      url.includes('/auth/saya')
        ? {
            ok: false,
            status: 401,
            json: async () => ({ error: { pesan: 'x' } }),
          }
        : ok([]),
    ),
  )
  window.history.replaceState(null, '', '/masuk')
  const w = mount(App)
  await flushPromises()
  expect(w.text()).toContain('Masuk dengan akun usaha Anda')
})

test('tabel memecah daftar panjang per 20 baris dengan pengatur halaman seragam', async () => {
  const rows = Array.from({ length: 45 }, (_, i) => ({ n: `Baris ${i + 1}` }))
  const w = mount(TabelRekaman, {
    props: {
      resource: 'uji',
      label: 'uji',
      rows,
      columns: [{ label: 'Nama', value: (r: { n: string }) => r.n }] as never,
    },
    attachTo: document.body,
  })
  await flushPromises()
  const hitung = () => w.findAll('tbody tr, li.kartu').length
  expect(hitung()).toBe(20)
  expect(w.get('[data-testid=paginasi]').text()).toContain('1–20 dari 45')
  await w.get('[aria-label="Halaman berikutnya"]').trigger('click')
  await w.get('[aria-label="Halaman berikutnya"]').trigger('click')
  expect(hitung()).toBe(5)
  expect(w.get('[data-testid=paginasi]').text()).toContain('41–45 dari 45')
})
