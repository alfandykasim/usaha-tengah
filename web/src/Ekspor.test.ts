import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import Data from './Data.vue'
import { unduhCsv } from './lib/ekspor'

vi.mock('./lib/ekspor', () => ({ unduhCsv: vi.fn() }))
afterEach(() => {
  vi.unstubAllGlobals()
  window.history.replaceState(null, '', '/')
})
const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
const baris = (n: number, mulai: number) =>
  Array.from({ length: n }, (_, i) => ({
    kantor_id: 'k1',
    row_id: String(mulai + i),
    data: { name: `Barang ${mulai + i}`, price: 1000 },
  }))

test('Unduh CSV di Semua data mengambil seluruh baris tabel (1.000 per permintaan), bukan hanya halaman yang tampil', async () => {
  const diminta: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      if (url.includes('/kantor'))
        return ok([
          { kantor_id: 'k1', nama: 'Pusat', tenant_id: 't1', tenant: 'Warung' },
        ])
      if (url.includes('/data/products')) {
        diminta.push(url)
        const q = new URLSearchParams(url.split('?')[1])
        if (q.get('per') === '10')
          return ok({ total: 1500, baris: baris(10, 1) })
        return ok({
          total: 1500,
          baris: q.get('halaman') === '1' ? baris(1000, 1) : baris(500, 1001),
        })
      }
      if (url.includes('/data'))
        return ok({ data_per: [], tabel: [{ nama: 'products', jumlah: 1500 }] })
      return ok([])
    }),
  )
  const w = mount(Data)
  await flushPromises()
  const tombol = w
    .findAll('button')
    .find((b) => b.text() === 'Unduh CSV (Excel)')
  if (!tombol) throw new Error('tombol unduh tidak ada')
  await tombol.trigger('click')
  await flushPromises()
  const unduhan = diminta.filter((u) => u.includes('per=1000'))
  expect(
    unduhan.map((u) => new URLSearchParams(u.split('?')[1]).get('halaman')),
  ).toEqual(['1', '2'])
  expect(unduhCsv).toHaveBeenCalledTimes(1)
  const [nama, kolom, isi] = vi.mocked(unduhCsv).mock.calls[0] as [
    string,
    { label: string; value: (b: unknown) => unknown }[],
    unknown[],
  ]
  expect(nama).toBe('data-products')
  expect(isi).toHaveLength(1500)
  expect(kolom[0].label).toBe('Kantor')
  expect(kolom[0].value(isi[0])).toBe('Pusat')
})
