import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import App from './App.vue'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => vi.unstubAllGlobals())

const saya = (role: string) => ({
  email: 'p@x.id',
  role,
  tenant: role === 'owner' ? { nama: 'Warung' } : null,
  impersonated_by: null,
})
const kantor = [{ kantor_id: 'k1', nama: 'Pusat', terakhir_sinkron: null }]

function server(role: string) {
  const diminta: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn((url: string) => {
      diminta.push(url)
      if (url.includes('/auth/saya')) return Promise.resolve(ok(saya(role)))
      if (url.endsWith('/kantor')) return Promise.resolve(ok(kantor))
      if (url.includes('/laporan/kas'))
        return Promise.resolve(
          ok({
            total: { masuk: 500000, keluar: 100000, saldo: 400000 },
            per_metode: [{ metode: 'tunai', masuk: 500000, keluar: 100000 }],
            periode: [],
          }),
        )
      if (url.includes('/laporan/stok'))
        return Promise.resolve(
          ok({
            produk: [
              {
                kantor_id: 'k1',
                produk_id: 1,
                nama: 'Beras',
                kategori: 'Sembako',
                stok: 50,
                min_stok: 5,
                menipis: false,
              },
              {
                kantor_id: 'k1',
                produk_id: 2,
                nama: 'Gula',
                kategori: 'Sembako',
                stok: 3,
                min_stok: 10,
                menipis: true,
              },
            ],
          }),
        )
      if (url.includes('/laporan/penjualan'))
        return Promise.resolve(
          ok({
            baris: url.includes('per=barang')
              ? [{ nama: 'Beras', qty: 6, omzet: 105000, laba: 33000 }]
              : [
                  {
                    periode: '2026-12-13',
                    penjualan: 60000,
                    retur: 0,
                    jumlah_transaksi: 2,
                  },
                ],
          }),
        )
      if (url.includes('/laporan/dasbor'))
        return Promise.resolve(
          ok({
            dasbor: {
              pemasukan: 210000,
              pengeluaran: 0,
              bersih: 210000,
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
      if (url.includes('/laporan/ringkasan'))
        return Promise.resolve(
          ok({
            data_per: kantor,
            total: {
              omzet: 210000,
              jumlah_transaksi: 6,
              kas_masuk: 0,
              kas_keluar: 0,
            },
            periode: [
              {
                periode: '2026-12-13',
                omzet: 210000,
                jumlah_transaksi: 6,
                kas_masuk: 0,
                kas_keluar: 0,
              },
            ],
          }),
        )
      if (url.includes('/data/'))
        return Promise.resolve(
          ok({
            total: 12,
            baris: [
              {
                kantor_id: 'k1',
                row_id: 'p-1',
                data: { name: 'Kopi', price: 12000 },
              },
            ],
          }),
        )
      if (url.endsWith('/data') || url.includes('/data?'))
        return Promise.resolve(
          ok({ tabel: [{ nama: 'products', jumlah: 12 }] }),
        )
      if (url.includes('/laporan/produk'))
        return Promise.resolve(
          ok({
            produk: [
              {
                kantor_id: 'k1',
                produk_id: '1',
                nama: 'Kopi',
                sku: 'K1',
                barcode: '',
                kategori: 'Minuman',
                satuan: 'gelas',
                harga: 12000,
                modal: 8000,
                stok: 3,
                min_stok: 5,
                melacak_stok: true,
                menipis: true,
              },
            ],
          }),
        )
      if (url.includes('/laporan/absensi-gaji'))
        return Promise.resolve(
          ok({
            absensi_gaji: {
              bulan: '2025-03',
              karyawan: [
                { kantor_id: 'k1', user_id: 'u1', nama: 'Budi', berjadwal: true, wajib: 20, hadir: 18, terlambat: 2, tidak_hadir: 2, ada_slip: true, gaji_pokok: 3000000, komisi: 100000, bonus: 0, potongan: 50000, total_gaji: 3050000, dibayar: true },
                { kantor_id: 'k1', user_id: 'u2', nama: 'Sari', berjadwal: false, wajib: 0, hadir: 5, terlambat: 0, tidak_hadir: 0, ada_slip: false, gaji_pokok: 0, komisi: 0, bonus: 0, potongan: 0, total_gaji: 0, dibayar: false },
              ],
              total_gaji: 3050000,
              sudah_dibayar: 3050000,
            },
          }),
        )
      if (url.includes('/laporan/promo'))
        return Promise.resolve(ok({ promo: [{ kantor_id: 'k1', promo_id: 'p1', nama: 'Diskon Gajian', kode: 'GAJI', jenis: 'percent', nilai: 10, beli: 0, gratis: 0, belanja_min: 50000, mulai: '', selesai: '', hari: '', jam_mulai: '', jam_selesai: '', maks_pakai: 0, aktif: true }] }))
      if (url.includes('/laporan/pinjaman-aset'))
        return Promise.resolve(
          ok({
            pinjaman_aset: {
              pinjaman: [{ kantor_id: 'k1', pinjaman_id: 'l1', nama: 'KUR', pokok: 1200000, tenor: 12, bunga_per_bulan: 10000, tanggal_bayar: 5, sudah_dibayar: 3, sisa_pokok: 900000, lunas: false, cicilan_berikut: 110000, terakhir_dibayar: '' }],
              aset: [{ kantor_id: 'k1', aset_id: 'a1', nama: 'Mesin cuci', harga: 12000000, tanggal_beli: '2025-01-01', umur_bulan: 12, nilai_sisa: 0, susut_per_bulan: 1000000, akumulasi_susut: 6000000, nilai_buku: 6000000 }],
              biaya_berulang: [],
            },
          }),
        )
      if (url.includes('/laporan/jadwal-kerja'))
        return Promise.resolve(
          ok({
            jadwal_kerja: {
              jadwal: [
                { kantor_id: 'k1', user_id: 'u1', nama: 'Budi', hari: ['Senin', 'Selasa'], masuk: '08:00', pulang: '17:00', toleransi_menit: 10 },
              ],
              libur: [{ kantor_id: 'k1', libur_id: 'h1', tanggal: '2026-12-25', nama: 'Natal' }],
            },
          }),
        )
      if (url.includes('/laporan/pelanggan'))
        return Promise.resolve(
          ok({
            pelanggan: [
              {
                kantor_id: 'k1',
                pelanggan_id: 'c1',
                nama: 'Budi',
                telepon: '0812',
                alamat: '',
                email: '',
                no_member: 'M-1',
                grup: '',
                batas_kredit: 50000,
                ulang_tahun: '',
                catatan: '',
              },
            ],
          }),
        )
      return Promise.resolve(ok([]))
    }),
  )
  return diminta
}

test('pemilik punya menu Dasbor, Penjualan, Kas, Stok, Kantor', async () => {
  server('owner')
  const w = mount(App)
  await flushPromises()
  const nav = w.get('nav').text()
  for (const m of ['Dasbor', 'Penjualan', 'Kas', 'Stok', 'Kantor', 'Panduan'])
    expect(nav).toContain(m)
  expect(nav).not.toContain('Audit log')
  expect(w.get('[data-testid=ringkasan]').text()).toContain('210.000')
  expect(w.find('[data-testid=tren]').exists()).toBe(true)
  expect(w.get('[data-testid=menipis]').text()).toContain('Gula')
})

test('menu Kas dan Stok menampilkan data masing-masing; stok bisa disaring', async () => {
  const diminta = server('owner')
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-kas]').trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=kas-total]').text()).toContain('400.000')
  expect(diminta.some((u) => u.includes('/laporan/kas?dari='))).toBe(true)

  await w.get('[data-testid=buka-stok]').trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=tabel-stok]').text()).toContain('Beras')
  await w.get('[data-testid=buka-filter]').trigger('click')
  await w.get('input[type=checkbox]').setValue(true)
  expect(w.get('[data-testid=tabel-stok]').text()).not.toContain('Beras')
  expect(w.get('[data-testid=tabel-stok]').text()).toContain('Gula')
})

test('menu Penjualan memakai per=hari lalu per=barang saat tampilan diganti', async () => {
  const diminta = server('owner')
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-penjualan]').trigger('click')
  await flushPromises()
  expect(diminta.some((u) => u.includes('per=hari'))).toBe(true)
  await w.get('select[aria-label="Tampilkan per"]').setValue('barang')
  await flushPromises()
  expect(diminta.some((u) => u.includes('per=barang'))).toBe(true)
})

test('menu Kantor menandai kantor yang belum pernah sinkron', async () => {
  server('owner')
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-kantor]').trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=daftar-kantor]').text()).toContain('Data usang')
})

test('superadmin punya menu Tenant & serial, Audit log, Landing page, tanpa menu laporan', async () => {
  server('superadmin')
  const w = mount(App)
  await flushPromises()
  const nav = w.get('nav').text()
  for (const m of ['Tenant', 'Audit log', 'Landing page'])
    expect(nav).toContain(m)
  expect(nav).not.toContain('Penjualan')
  await w.get('[data-testid=buka-landing]').trigger('click')
  await flushPromises()
  expect(w.find('[data-testid=admin-landing]').exists()).toBe(true)
})

test('menu Produk dan Pelanggan menampilkan daftar hanya-baca', async () => {
  server('owner')
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-produk]').trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=tabel-produk]').text()).toContain('Kopi')
  expect(w.get('[data-testid=tabel-produk]').text()).toContain('Rp 12.000')
  expect(w.get('[data-testid=foto-produk]').attributes('src')).toBe('/api/v1/laporan/gambar/produk/1?kantor_id=k1')
  await w.get('[data-testid=buka-pelanggan]').trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=tabel-pelanggan]').text()).toContain('Budi')
  expect(
    w
      .find('button[aria-label*="Tambah"], button[aria-label*="Hapus"]')
      .exists(),
  ).toBe(false)
})

test('menu Semua data memuat tabel per halaman dari server', async () => {
  const diminta = server('owner')
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-data]').trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=tabel-data]').text()).toContain('Kopi')
  expect(w.get('[data-testid=paginasi]').text()).toContain('1–10 dari 12')
  expect(
    diminta.some((u) => u.includes('/data/products?') && u.includes('per=10')),
  ).toBe(true)
})

test('halaman bertema Laundry hanya menawarkan tabel laundry dan memberi nama kolom Indonesia', async () => {
  const diminta = server('owner')
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-laundry]').trigger('click')
  await flushPromises()
  expect(diminta.some((u) => u.includes('/data/laundry_orders?'))).toBe(true)
  expect(w.get('[data-testid=tabel-data]').text()).toContain('Nama')
  expect(w.get('[data-testid=tabel-data]').text()).toContain('Rp 12.000')
  expect(w.text()).toContain('Data laundry')
})

test('menu Jadwal kerja menampilkan nama karyawan, nama hari, dan hari libur', async () => {
  server('owner')
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-jadwal-kerja]').trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=tabel-jadwal-kerja]').text()).toContain('Budi')
  expect(w.get('[data-testid=tabel-jadwal-kerja]').text()).toContain('Senin, Selasa')
  expect(w.get('[data-testid=tabel-hari-libur]').text()).toContain('Natal')
})

test('menu Absensi dan gaji menampilkan kehadiran dan gaji per karyawan', async () => {
  server('owner')
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-absensi]').trigger('click')
  await flushPromises()
  const t = w.get('[data-testid=tabel-absensi-gaji]').text()
  expect(t).toContain('Budi')
  expect(t).toContain('Rp 3.050.000')
  expect(t).toContain('Belum ada slip')
})

test('menu Promo dan Pinjaman dan aset menampilkan daftar hanya-baca', async () => {
  server('owner')
  const w = mount(App)
  await flushPromises()
  await w.get('[data-testid=buka-promo]').trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=tabel-promo]').text()).toContain('Diskon Gajian')
  expect(w.get('[data-testid=tabel-promo]').text()).toContain('10%')
  await w.get('[data-testid=buka-pinjaman-aset]').trigger('click')
  await flushPromises()
  const t = w.text()
  expect(t).toContain('KUR')
  expect(t).toContain('Rp 900.000')
  expect(t).toContain('Mesin cuci')
  expect(t).toContain('Belum ada biaya berulang.')
})
