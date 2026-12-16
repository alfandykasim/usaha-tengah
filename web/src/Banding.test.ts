import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import Dasbor from './Dasbor.vue'
import { filterAwal } from './lib/muat'
import { opsi } from './test-util'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => vi.unstubAllGlobals())
const dasbor = (pemasukan: number) => ({
  dasbor: {
    pemasukan,
    pengeluaran: 50_000,
    bersih: 0,
    transaksi: 3,
    piutang: 0,
    laba_kotor: 0,
    per_modul: [],
    terlaris: [],
    stok_menipis: [],
    laundry_berjalan: 0,
    jadwal_hari_ini: 0,
    tagihan_sewa_belum: 0,
  },
})
const kantor = [
  { kantor_id: 'k1', nama: 'Pusat', terakhir_sinkron: null, aktif: true },
  {
    kantor_id: 'k2',
    nama: 'Cabang lama',
    terakhir_sinkron: null,
    aktif: false,
  },
]

test('Dasbor membandingkan dengan periode sebelumnya dan menandai kantor nonaktif', async () => {
  const awal = filterAwal().dari
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      if (url.includes('/laporan/dasbor'))
        return ok(
          dasbor(
            new URLSearchParams(url.split('?')[1]).get('dari') === awal
              ? 120_000
              : 100_000,
          ),
        )
      if (url.includes('/laporan/ringkasan'))
        return ok({
          data_per: kantor,
          total: { omzet: 0, jumlah_transaksi: 0, kas_masuk: 0, kas_keluar: 0 },
          periode: [],
        })
      if (url.endsWith('/kantor')) return ok(kantor)
      return ok([])
    }),
  )
  const w = mount(Dasbor)
  await flushPromises()
  const kartu = w.get('[data-testid=ringkasan]').text()
  expect(kartu).toContain('3 transaksi · ▲ 20% dari periode sebelumnya')
  expect(kartu).toContain('Sama dengan periode sebelumnya')
  expect(w.get('[data-testid=status-kantor]').text()).toContain(
    'Nonaktif (tidak disinkron)',
  )
  await w.get('[data-testid=buka-filter]').trigger('click')
  expect(opsi(w, 'Kantor')).toEqual([
    'Semua kantor (gabungan)',
    'Pusat',
    'Cabang lama (nonaktif)',
  ])
})
