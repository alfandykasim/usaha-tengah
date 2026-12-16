import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import App from './App.vue'
import PerhatianUsaha from './PerhatianUsaha.vue'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => {
  vi.unstubAllGlobals()
  window.history.replaceState(null, '', '/')
})
const catatan = [
  {
    jenis: 'sinkron_terlambat',
    kantor_id: 'k1',
    kantor: 'Pusat',
    tenant_id: 't1',
    tenant: 'Warung',
    pesan: 'Belum mengirim data lebih dari 24 jam.',
  },
  {
    jenis: 'stok_menipis',
    kantor_id: 'k1',
    kantor: 'Pusat',
    tenant_id: 't1',
    tenant: 'Warung',
    pesan: '2 barang stoknya menipis: Gula, Kopi.',
  },
  {
    jenis: 'selisih_kas',
    kantor_id: 'k1',
    kantor: 'Pusat',
    tenant_id: 't1',
    tenant: 'Warung',
    pesan: 'Shift Budi ditutup 15/12/2026: uang laci kurang Rp 20.000.',
    dari: '2026-12-09',
    sampai: '2026-12-15',
  },
]

test('Perlu perhatian pemilik menampilkan catatan dan membuka halaman yang bersangkutan', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => ok(catatan)),
  )
  const w = mount(PerhatianUsaha)
  await flushPromises()
  const daftar = w.get('[data-testid=perhatian-usaha]')
  expect(daftar.text()).toContain('Stok menipis · Pusat')
  expect(daftar.text()).toContain('uang laci kurang Rp 20.000')
  const tombol = (teks: string) => {
    const b = w.findAll('button').find((x) => x.text() === teks)
    if (!b) throw new Error(`tombol ${teks} tidak ada`)
    return b
  }
  await tombol('Lihat stok').trigger('click')
  expect(`${window.location.pathname}${window.location.search}`).toBe(
    '/panel/stok?menipis=1&kantor=k1&usaha=t1',
  )
  await tombol('Lihat shift').trigger('click')
  expect(`${window.location.pathname}${window.location.search}`).toBe(
    '/panel/keuangan?tab=kasir&dari=2026-12-09&sampai=2026-12-15&usaha=t1',
  )
  await tombol('Lihat kantor').trigger('click')
  expect(window.location.pathname).toBe('/panel/kantor')
})

test('lonceng di panel pemilik menunjukkan jumlah catatan dan membuka Perlu perhatian', async () => {
  window.history.replaceState(null, '', '/panel/dasbor')
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      if (url.includes('/auth/saya'))
        return ok({
          email: 'p@x.id',
          role: 'owner',
          tenant: { nama: 'Warung' },
          impersonated_by: null,
        })
      if (url.includes('/laporan/perhatian')) return ok(catatan)
      return ok([])
    }),
  )
  const w = mount(App)
  await flushPromises()
  const lonceng = w.get('[data-testid=lonceng]')
  expect(lonceng.attributes('aria-label')).toBe('Perlu perhatian: 3 catatan')
  expect(lonceng.text()).toBe('3')
  await lonceng.trigger('click')
  await flushPromises()
  expect(window.location.pathname).toBe('/panel/perhatian-usaha')
  expect(w.get('[data-testid=perhatian-usaha]').text()).toContain(
    'Sinkron terlambat',
  )
})
