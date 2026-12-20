import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import RincianPembelian from './RincianPembelian.vue'

afterEach(() => vi.unstubAllGlobals())

test('rincian pesanan pembelian menampilkan barang, diterima, dan sisa', async () => {
  const urls: string[] = []
  vi.stubGlobal('fetch', vi.fn(async (url: string) => {
    urls.push(url)
    const pesanan = { id: 'po1', waktu: '', pemasok: 'PT Maju', catatan: '', nomor: 'PO-1', status: 'sent',
      item: [{ nama: 'Beras', qty: 10, diterima: 4, sisa: 6, harga: 5000, subtotal: 50000 }] }
    return new Response(JSON.stringify({ data: { pesanan } }), { status: 200, headers: { 'content-type': 'application/json' } })
  }))
  const w = mount(RincianPembelian, { props: { jenis: 'pesanan-pembelian', id: 'po1', kantorId: 'k1' }, attachTo: document.body })
  await flushPromises()
  const teks = document.body.querySelector('[data-testid=isi-pembelian]')?.textContent ?? ''
  expect(urls[0]).toContain('/laporan/pesanan-pembelian/po1?kantor_id=k1')
  expect(teks).toContain('PT Maju')
  expect(teks).toContain('Beras')
  expect(teks).toContain('Sisa')
  w.unmount()
})
