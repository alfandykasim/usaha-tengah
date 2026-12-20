import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import RincianStruk from './RincianStruk.vue'

afterEach(() => vi.unstubAllGlobals())

test('rincian struk menampilkan kasir, barang, dan pembayaran dari kantor yang dipilih', async () => {
  const urls: string[] = []
  vi.stubGlobal('fetch', vi.fn(async (url: string) => {
    urls.push(url)
    const struk = { id: 't1', waktu: '2025-03-04 10:00:00', kasir: 'Sari', keterangan: '', jumlah: 30000, batal: false,
      item: [{ nama: 'Beras', qty: 2, harga: 15000, diskon: 0, subtotal: 30000 }], pembayaran: [{ metode: 'tunai', jumlah: 30000 }] }
    return new Response(JSON.stringify({ data: { struk } }), { status: 200, headers: { 'content-type': 'application/json' } })
  }))
  const w = mount(RincianStruk, { props: { id: 't1', kantorId: 'k1' }, attachTo: document.body })
  await flushPromises()
  const teks = document.body.querySelector('[data-testid=isi-struk]')?.textContent ?? ''
  expect(urls[0]).toContain('/laporan/transaksi/t1?kantor_id=k1')
  expect(teks).toContain('Sari')
  expect(teks).toContain('Beras')
  expect(teks).toContain('tunai')
  w.unmount()
})
