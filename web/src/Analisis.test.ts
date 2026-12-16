import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import Analisis from './Analisis.vue'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => {
  vi.unstubAllGlobals()
  window.history.replaceState(null, '', '/')
})

test('tab analisis memuat perbandingan kantor, pelanggan, dan prediksi stok', async () => {
  const diminta: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      diminta.push(url)
      if (url.includes('/analisis/kantor'))
        return ok({
          kantor: [
            {
              kantor_id: 'a',
              nama: 'Pusat',
              penjualan: 80000,
              transaksi: 2,
              retur: 0,
              rata_nota: 40000,
              persen_retur: 0,
              shift: 1,
              shift_selisih: 1,
              kurang_kas: 10000,
            },
          ],
        })
      if (url.includes('/analisis/pelanggan'))
        return ok({
          pelanggan: {
            jumlah: 3,
            aktif: 2,
            belanja: 80000,
            teratas: [
              {
                pelanggan_id: 'c1',
                nama: 'Ani',
                telepon: '',
                kunjungan: 1,
                belanja: 50000,
                terakhir: '2026-12-10',
              },
            ],
            tidak_kembali: [
              {
                pelanggan_id: 'c3',
                nama: 'Cici',
                telepon: '08',
                kunjungan: 1,
                terakhir: '2026-10-01',
                hari: 80,
              },
            ],
          },
        })
      if (url.includes('/analisis/stok'))
        return ok({
          barang: [
            {
              produk_id: 'p1',
              kantor: 'Pusat',
              nama: 'Gula',
              satuan: 'kg',
              stok: 2,
              min_stok: 0,
              terjual: 10,
              per_hari: 0.5,
              sisa_hari: 4,
            },
          ],
        })
      return ok([])
    }),
  )
  const w = mount(Analisis)
  await flushPromises()
  expect(w.get('[data-testid=analisis-kantor]').text()).toContain('40.000')
  const tabs = w.findAll('[role=tab]')
  await tabs[1].trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=pelanggan-hilang]').text()).toContain('80 hari')
  await w.findAll('[role=tab]')[2].trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=prediksi-stok]').text()).toContain('± 4 hari')
  expect(diminta.some((u) => u.includes('/analisis/stok?dari='))).toBe(true)
})
