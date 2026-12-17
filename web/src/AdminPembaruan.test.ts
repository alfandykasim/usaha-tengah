import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import AdminPembaruan from './AdminPembaruan.vue'

const RILIS = {
  id: 7,
  versi: '0.7.18',
  platform: 'linux-x86_64',
  nama: 'UsahaKu.AppImage',
  ukuran: 5242880,
  sha256: 'abc',
  catatan: '',
  dibuat: '2026-12-17T10:00:00Z',
  url: '/api/v1/pembaruan/berkas/7/UsahaKu.AppImage',
}
afterEach(() => vi.unstubAllGlobals())

test('daftar rilis tampil dengan platform dan ukuran', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => ({
      ok: true,
      status: 200,
      json: async () => ({ data: [RILIS] }),
    })),
  )
  const w = mount(AdminPembaruan)
  await flushPromises()
  expect(w.text()).toContain('0.7.18')
  expect(w.text()).toContain('Linux (AppImage)')
  expect(w.text()).toContain('5.0 MB')
})

test('unggah desktop tanpa berkas tanda tangan ditolak di formulir', async () => {
  const fetchMock = vi.fn(async (_u: string, _o?: RequestInit) => ({
    ok: true,
    status: 200,
    json: async () => ({ data: [] }),
  }))
  vi.stubGlobal('fetch', fetchMock)
  const w = mount(AdminPembaruan)
  await flushPromises()
  await w.find('input[value="berkas"]').setValue()
  const berkas = w.find('input[aria-label="Berkas installer"]')
  Object.defineProperty(berkas.element, 'files', {
    value: [new File(['x'], 'a.AppImage')],
  })
  await berkas.trigger('change')
  await w.find('input[aria-label="Versi"]').setValue('0.7.18')
  await w.find('[data-testid=form-pembaruan]').trigger('submit')
  await flushPromises()
  expect(w.text()).toContain('tanda tangan')
  expect(
    fetchMock.mock.calls.some(
      ([u, o]) =>
        String(u).includes('/admin/pembaruan?') && o?.method === 'POST',
    ),
  ).toBe(false)
})

test('rilis lewat link luar dikirim sebagai JSON', async () => {
  const fetchMock = vi.fn(async (_u: string, _o?: RequestInit) => ({
    ok: true,
    status: 200,
    json: async () => ({ data: [] }),
  }))
  vi.stubGlobal('fetch', fetchMock)
  const w = mount(AdminPembaruan)
  await flushPromises()
  await w.find('input[aria-label="Versi"]').setValue('0.7.18')
  await w.find('select[aria-label="Platform"]').setValue('android')
  await w
    .find('input[aria-label="Link unduhan"]')
    .setValue('https://contoh.id/UsahaKu.apk')
  await w.find('[data-testid=form-pembaruan]').trigger('submit')
  await flushPromises()
  const kirim = fetchMock.mock.calls.find(([u]) =>
    String(u).endsWith('/admin/pembaruan/tautan'),
  )
  expect(JSON.parse(String(kirim?.[1]?.body))).toMatchObject({
    versi: '0.7.18',
    platform: 'android',
    url: 'https://contoh.id/UsahaKu.apk',
  })
})
