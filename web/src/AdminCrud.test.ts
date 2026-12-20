import { flushPromises, mount } from '@vue/test-utils'
import { expect, test, vi } from 'vitest'
import BilahAlat from './components/BilahAlat.vue'
import TabelRekaman from './components/TabelRekaman.vue'

const kolom = ['A', 'B', 'C', 'D', 'E', 'F', 'G'].map((label) => ({
  label,
  value: (r: Record<string, string>) => r[label],
}))
const baris = [{ A: '1', B: '2', C: '3', D: '4', E: '5', F: '6', G: '7' }]

test('pemilih kolom: sembunyikan, 5 kolom utama, kosongkan, dan pilihan tersimpan', async () => {
  const w = mount(TabelRekaman, {
    props: {
      resource: 'uji-kolom',
      label: 'uji',
      rows: baris,
      columns: kolom as never,
    },
    attachTo: document.body,
  })
  await flushPromises()
  await w.get('button[data-testid=pilih-kolom]').trigger('click')
  const th = () => w.findAll('th').map((x) => x.text()).filter((x) => x !== 'Aksi')
  expect(th()).toHaveLength(7)
  await w.findAll('[data-testid=daftar-kolom] input')[2].setValue(false)
  expect(th()).toEqual(['A', 'B', 'D', 'E', 'F', 'G'])
  expect(
    JSON.parse(localStorage.getItem('usahaku.kolom.uji-kolom') ?? 'null'),
  ).toEqual(['A', 'B', 'D', 'E', 'F', 'G'])
  await w
    .findAll('button')
    .find((b) => b.text() === '5 kolom utama')
    ?.trigger('click')
  expect(th()).toEqual(['A', 'B', 'C', 'D', 'E'])
  await w
    .findAll('button')
    .find((b) => b.text() === 'Kosongkan semua')
    ?.trigger('click')
  expect(th()).toEqual([])
  await w.setProps({ rows: baris })
  await w.get('[data-testid=detail-baris]').trigger('click')
  await flushPromises()
  expect(document.body.querySelector('[data-testid=isi-detail]')?.textContent).toContain('C')
  expect(w.text()).toContain('Tidak ada kolom yang dipilih')
  await w
    .findAll('button')
    .find((b) => b.text() === 'Pilih semua')
    ?.trigger('click')
  expect(th()).toHaveLength(7)
  w.unmount()
  localStorage.removeItem('usahaku.kolom.uji-kolom')
})

test('tabel dengan kolom sedikit tidak menampilkan tombol Kolom', async () => {
  const w = mount(TabelRekaman, {
    props: {
      resource: 'uji-sedikit',
      label: 'uji',
      rows: baris,
      columns: kolom.slice(0, 3) as never,
    },
  })
  await flushPromises()
  expect(w.find('[data-testid=pilih-kolom]').exists()).toBe(false)
})

test('bilah alat: Muat ulang memanggil pemuat dan menampilkan status memuat', async () => {
  let selesai = () => {}
  const muat = vi.fn(() => new Promise<void>((r) => (selesai = r)))
  const w = mount(BilahAlat, { props: { muat } })
  await w.get('[data-testid=muat-ulang]').trigger('click')
  expect(muat).toHaveBeenCalledOnce()
  expect(w.get('[data-testid=muat-ulang]').text()).toContain('Memuat')
  selesai()
  await flushPromises()
  expect(w.get('[data-testid=muat-ulang]').text()).toContain('Muat ulang')
})

test('grafik batang: urut dari terbesar, angka tetap teks, dan kosong memberi pesan', async () => {
  const { default: GrafikBatang } = await import(
    './components/GrafikBatang.vue'
  )
  const w = mount(GrafikBatang, {
    props: {
      judul: 'Uji',
      data: [
        { label: 'kecil', nilai: 1 },
        { label: 'besar', nilai: 9 },
      ],
    },
  })
  const baris = w.findAll('li')
  expect(baris[0].text()).toContain('besar')
  expect(baris[0].text()).toContain('9')
  expect(baris[1].text()).toContain('kecil')
  const kosong = mount(GrafikBatang, { props: { judul: 'Uji', data: [] } })
  expect(kosong.text()).toContain('Belum ada data')
})
