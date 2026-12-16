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

test('tab laundry, kos, dan booking menampilkan angka dan tabel masing-masing', async () => {
  const laporan: Record<string, unknown> = {
    laundry: {
      pesanan: 5,
      omzet: 79000,
      express: 1,
      terlambat: 2,
      kg: 11,
      hpp_bahan: 4000,
      diskon: 2500,
      per_layanan: [
        {
          nama: 'Cuci setrika',
          satuan: 'kg',
          qty: 3,
          total: 21000,
          pesanan: 1,
        },
      ],
      per_hari: [{ tanggal: '2026-12-03', pesanan: 2, omzet: 51000 }],
      upah: [{ pekerja: 'Sari', tahap: 'cuci', tugas: 1, kg: 3, upah: 3000 }],
    },
    kos: {
      kamar: 3,
      terisi: 2,
      diterima: 2650000,
      ditagih: 2600000,
      sisa: 400000,
      proyeksi_bulanan: 1300000,
      per_kamar: [
        { kamar: '10', penghuni: '', dibayar: 400000, belum_dibayar: 0 },
      ],
    },
    booking: {
      total: 7,
      selesai: 4,
      batal: 1,
      tidak_datang: 1,
      pendapatan: 300000,
      per_sumber: [
        {
          nama: 'Andi',
          selesai: 2,
          menit: 60,
          pendapatan: 100000,
          komisi: 10000,
        },
      ],
      per_layanan: [
        { nama: 'Potong', selesai: 3, menit: 120, pendapatan: 180000 },
      ],
      per_jam: [0, 0, 0, 0, 0, 0, 0, 0, 0, 2, ...Array(14).fill(0)],
    },
  }
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      const jenis = ['laundry', 'kos', 'booking'].find((j) =>
        url.includes(`/laporan/${j}?`),
      )
      return {
        ok: true,
        status: 200,
        json: async () => ({
          data: jenis
            ? { laporan: laporan[jenis], data_per: [] }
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
      }
    }),
  )
  const w = mount(LaporanKeuangan)
  await flushPromises()
  const buka = async (nama: string) => {
    await w
      .findAll('button')
      .find((b) => b.text() === nama)
      ?.trigger('click')
    await flushPromises()
  }
  await buka('Laundry')
  expect(w.get('[data-testid=ringkas-laundry]').text()).toContain(
    'Pesanan terlambat2',
  )
  expect(w.get('[data-testid=laporan-laundry-upah]').text()).toContain('Sari')
  await buka('Sewa kos')
  expect(w.get('[data-testid=ringkas-kos]').text()).toContain('Kamar terisi2')
  expect(w.get('[data-testid=laporan-kos-kamar]').text()).toContain('10')
  await buka('Booking')
  expect(w.get('[data-testid=laporan-booking-sumber]').text()).toContain('Andi')
  expect(w.get('[data-testid=laporan-booking-jam]').text()).toContain('09.00')
})

test('tab kasir merekap selisih kas per kasir; kop cetak memuat usaha dan periode', async () => {
  window.history.replaceState(
    null,
    '',
    '/?tab=kasir&dari=2026-12-01&sampai=2026-12-31',
  )
  const shift = (kasir: string, selisih: number | null) => ({
    kantor: 'Pusat',
    kasir,
    dibuka: '2026-12-02 08:00:00',
    ditutup: '2026-12-02 20:00:00',
    transaksi: 1,
    modal_awal: 0,
    seharusnya: 0,
    dihitung: 0,
    selisih,
  })
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => ({
      ok: true,
      status: 200,
      json: async () => ({
        data: {
          data_per: [{ kantor_id: 'k', nama: 'Pusat', tenant: 'Warung Ani' }],
          kasir: {
            kasir: [],
            shift: [
              shift('Budi', -5000),
              shift('Budi', -2000),
              shift('Ani', 0),
              shift('Ani', 1000),
            ],
          },
        },
      }),
    })),
  )
  const w = mount(LaporanKeuangan)
  await flushPromises()
  const teks = w.text()
  expect(teks).toContain('Selisih kas per kasir')
  expect(teks).toMatch(/Budi\s*2\s*2\s*Rp\s*7\.000/)
  expect(w.get('[data-testid=kop-cetak]').text()).toContain(
    'Warung Ani · Semua kantor',
  )
  expect(w.get('[data-testid=kop-cetak]').text()).toContain('1 Desember 2026')
  window.history.replaceState(null, '', '/')
})
