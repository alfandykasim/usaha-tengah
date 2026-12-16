import { flushPromises, mount } from '@vue/test-utils'
import { expect, test, vi } from 'vitest'
import Dasbor from './Dasbor.vue'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: () => Promise.resolve({ ok: true, data }),
})
const dasbor = {
  pemasukan: 0,
  pengeluaran: 0,
  bersih: 0,
  transaksi: 0,
  piutang: 0,
  laba_kotor: 0,
  per_modul: [],
  terlaris: [],
  stok_menipis: [],
  laundry_berjalan: 0,
  jadwal_hari_ini: 0,
  tagihan_sewa_belum: 0,
}

test('grafik tren bisa dikelompokkan per bulan dan menampilkan omzet per kantor', async () => {
  const fetch = vi.fn((url: string) => {
    if (url.includes('/laporan/dasbor')) return Promise.resolve(ok({ dasbor }))
    if (url.includes('/laporan/penjualan'))
      return Promise.resolve(
        ok({
          baris: [
            { nama: 'Pusat', penjualan: 90000 },
            { nama: 'Cabang', penjualan: 40000 },
          ],
        }),
      )
    const bulan = url.includes('kelompok=bulan')
    return Promise.resolve(
      ok({
        data_per: [],
        total: {},
        periode: [
          {
            periode: bulan ? '2026-11' : '2026-11-03',
            omzet: 5000,
            jumlah_transaksi: 1,
            kas_masuk: 0,
            kas_keluar: 0,
          },
        ],
      }),
    )
  })
  vi.stubGlobal('fetch', fetch)
  const w = mount(Dasbor)
  await flushPromises()
  expect(w.get('[data-testid=grafik-kantor]').text()).toContain('90.000')
  await w.get('[data-testid=kelompok-bulan]').trigger('click')
  await flushPromises()
  expect(
    fetch.mock.calls.some(([u]) => String(u).includes('kelompok=bulan')),
  ).toBe(true)
  expect(w.get('[data-testid=tren]').text()).toContain('Nov')
})
