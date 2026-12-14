import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import LaporanKeuangan from './LaporanKeuangan.vue'

afterEach(() => vi.unstubAllGlobals())

test('laporan keuangan menampilkan laba rugi lalu piutang tanpa filter tanggal', async () => {
  const urls: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      urls.push(url)
      const data = url.includes('/laba-rugi')
        ? {
            penjualan: 18000,
            retur: 1500,
            penjualan_bersih: 16500,
            hpp: 6000,
            laba_kotor: 10500,
            pendapatan_lain: 4000,
            biaya: [{ nama: 'Listrik', jumlah: 2000 }],
            biaya_total: 2000,
            pembelian: 10000,
            laba_bersih: 12500,
            data_per: [],
          }
        : url.includes('/piutang')
          ? {
              baris: [
                {
                  pihak_id: 'c1',
                  nama: 'Bu Ani',
                  telepon: '',
                  total: 5000,
                  jumlah: 1,
                  tertua: '2026-12-01',
                  umur_0_30: 5000,
                  umur_31_60: 0,
                  umur_60_lebih: 0,
                },
              ],
              data_per: [],
            }
          : []
      return { ok: true, status: 200, json: async () => ({ data }) }
    }),
  )
  const w = mount(LaporanKeuangan)
  await flushPromises()
  expect(w.get('[data-testid=laba-rugi]').text()).toContain('Laba bersih')
  expect(w.text()).toContain('Listrik')
  await w
    .findAll('button')
    .find((b) => b.text() === 'Piutang pelanggan')
    ?.trigger('click')
  await flushPromises()
  expect(urls.at(-1)).toMatch(/\/laporan\/piutang(\?kantor_id=.*)?$/)
  expect(w.text()).toContain('Bu Ani')
})

test('laporan lanjutan: arus kas, kasir dan kerugian tampil dari data server', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      const data = url.includes('/arus-kas')
        ? {
            arus: {
              masuk: 15000,
              keluar: 2000,
              per_metode: [{ nama: 'tunai', jumlah: 11000 }],
              per_rekening: [],
              modal_masuk: 5000,
              prive_keluar: 500,
              pembelian: 0,
              refund: 1500,
              isi_saldo: 0,
              bayar_saldo: 0,
              saldo_member: 48000,
            },
            data_per: [],
          }
        : url.includes('/kasir')
          ? {
              kasir: {
                kasir: [
                  {
                    nama: 'Sari',
                    transaksi: 1,
                    penjualan: 10000,
                    batal: 1,
                    per_metode: [{ nama: 'tunai', jumlah: 6000 }],
                  },
                ],
                shift: [
                  {
                    kantor: 'A',
                    kasir: 'Sari',
                    dibuka: '2026-12-14 09:30:00',
                    ditutup: '2026-12-14 17:00:00',
                    transaksi: 3,
                    modal_awal: 100000,
                    seharusnya: 150000,
                    dihitung: 149000,
                    selisih: -1000,
                  },
                ],
              },
              data_per: [],
            }
          : url.includes('/kerugian')
            ? {
                kerugian: {
                  rugi: 6000,
                  kelebihan: 0,
                  rincian: [
                    {
                      produk: 'Kopi',
                      jenis: 'keluar',
                      catatan: 'rusak',
                      qty: -2,
                      nilai: -6000,
                      waktu: '2026-12-14 09:30:00',
                    },
                  ],
                  opname: [],
                },
                data_per: [],
              }
            : { data_per: [] }
      return { ok: true, status: 200, json: async () => ({ data }) }
    }),
  )
  const w = mount(LaporanKeuangan)
  await flushPromises()
  const buka = async (label: string) => {
    await w
      .findAll('button')
      .find((b) => b.text() === label)
      ?.trigger('click')
    await flushPromises()
  }
  await buka('Arus kas')
  expect(w.get('[data-testid=ringkas-arus-kas]').text()).toContain('Uang masuk')
  expect(w.get('[data-testid=ringkas-arus-kas]').text()).toContain(
    'Saldo member',
  )
  expect(w.text()).toContain('tunai')
  await buka('Kasir & shift')
  expect(w.text()).toContain('Sari')
  expect(w.text()).toContain('Dibatalkan')
  await buka('Kerugian barang')
  expect(w.get('[data-testid=laporan-kerugian]').text()).toContain('Kopi')
  expect(w.text()).toContain('belum ada data')
})

test('tab laundry, kos, booking menampilkan ringkasan tiap modul', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => ({
      ok: true,
      status: 200,
      json: async () => ({
        data: url.includes('/jenis-usaha')
          ? {
              ringkasan: {
                laundry: {
                  pesanan: 2,
                  total: 21000,
                  per_status: [{ status: 'selesai', jumlah: 1 }],
                },
                kos: { kamar: 2, terisi: 1, tagihan: 1, total_tagihan: 500000 },
                booking: { jumlah: 2, pendapatan: 35000, per_status: [] },
              },
              data_per: [],
            }
          : {
              penjualan: 0,
              retur: 0,
              penjualan_bersih: 0,
              hpp: 0,
              laba_kotor: 0,
              pendapatan_lain: 0,
              biaya: [],
              biaya_total: 0,
              pembelian: 0,
              laba_bersih: 0,
              data_per: [],
            },
      }),
    })),
  )
  const w = mount(LaporanKeuangan)
  await flushPromises()
  await w
    .findAll('button')
    .find((b) => b.text() === 'Laundry, kos, booking')
    ?.trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=jenis-usaha]').text()).toContain(
    'Kamar terisi 1 dari 2',
  )
})
