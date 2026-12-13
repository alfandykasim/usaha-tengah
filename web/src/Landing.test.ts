import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import AdminLanding from './AdminLanding.vue'
import Landing from './Landing.vue'
import { kosong } from './lib/landing'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => vi.unstubAllGlobals())

test('tanpa konfigurasi: teks bawaan, tanpa harga dan kontak', async () => {
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(ok(kosong())))
  const w = mount(Landing)
  await flushPromises()
  expect(w.get('h1').text()).toContain('Kasir untuk usaha kecil')
  expect(w.find('[data-testid=harga]').exists()).toBe(false)
  expect(w.find('[data-testid=kontak]').exists()).toBe(false)
})

test('dengan konfigurasi: judul, paket harga, dan tautan WhatsApp tampil', async () => {
  const konten = {
    ...kosong(),
    judul: 'Judul Saya',
    whatsapp: '6281234567890',
    paket: [
      {
        nama: 'Dasar',
        harga: 'Rp 150.000',
        periode: 'per tahun',
        fitur: ['Kasir'],
        sorot: true,
      },
    ],
  }
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(ok(konten)))
  const w = mount(Landing)
  await flushPromises()
  expect(w.get('h1').text()).toBe('Judul Saya')
  expect(w.get('[data-testid=harga]').text()).toContain('Rp 150.000')
  expect(w.get('[data-testid=harga] a').attributes('href')).toContain(
    'https://wa.me/6281234567890?text=',
  )
})

test('gagal memuat konfigurasi: tetap tampil dengan teks bawaan', async () => {
  vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new Error('mati')))
  const w = mount(Landing)
  await flushPromises()
  expect(w.get('h1').text()).toContain('Kasir untuk usaha kecil')
})

test('editor menyimpan paket baru lewat PUT /admin/landing', async () => {
  const fetchMock = vi.fn((_url: string, init?: RequestInit) =>
    Promise.resolve(
      ok(init?.method === 'PUT' ? JSON.parse(String(init.body)) : kosong()),
    ),
  )
  vi.stubGlobal('fetch', fetchMock)
  const w = mount(AdminLanding)
  await flushPromises()
  await w
    .findAll('button')
    .find((b) => b.text() === 'Tambah paket')
    ?.trigger('click')
  await w.get('[aria-label="Nama paket"]').setValue('Dasar')
  await w.get('[aria-label=Harga]').setValue('Rp 99.000')
  await w.get('form').trigger('submit')
  await flushPromises()
  const put = fetchMock.mock.calls.find(([, i]) => i?.method === 'PUT')
  expect(put?.[0]).toBe('/api/v1/admin/landing')
  expect(JSON.parse(String(put?.[1]?.body)).paket[0]).toMatchObject({
    nama: 'Dasar',
    harga: 'Rp 99.000',
  })
  expect(w.get('[role=status]').text()).toBe('Tersimpan.')
})
