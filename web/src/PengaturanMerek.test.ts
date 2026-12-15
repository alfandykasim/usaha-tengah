import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import { aplikasi, muatAplikasi } from '@/lib/aplikasi'
import Login from './Login.vue'
import PengaturanMerek from './PengaturanMerek.vue'
import { adaToast, jawabKonfirmasi, pantauToast } from './test-util'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => {
  vi.unstubAllGlobals()
  Object.assign(aplikasi, { nama: 'UsahaKu', deskripsi: '', logoUrl: null })
})

test('nama, deskripsi, dan logo dimuat dari server dan dipakai di judul tab serta halaman Masuk', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async () =>
      ok({
        nama: 'Toko Pusat',
        deskripsi: 'Kasir offline',
        logo_url: '/api/v1/aplikasi/logo?v=1',
      }),
    ),
  )
  await muatAplikasi()
  expect(document.title).toBe('Toko Pusat')
  expect(
    document.querySelector('meta[name=description]')?.getAttribute('content'),
  ).toBe('Kasir offline')
  const w = mount(Login)
  await flushPromises()
  expect(w.get('[data-testid=merek]').text()).toContain('Toko Pusat')
  expect(w.get('[data-testid=merek] img').attributes('src')).toBe(
    '/api/v1/aplikasi/logo?v=1',
  )
})

test('pengaturan aplikasi: simpan nama, tolak logo terlalu besar, unggah, dan hapus dengan konfirmasi', async () => {
  const panggilan: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (init?.method) panggilan.push(`${init.method} ${url}`)
      return ok({
        nama: 'Baru',
        deskripsi: '',
        logo_url:
          init?.method === 'DELETE' ? null : '/api/v1/aplikasi/logo?v=2',
      })
    }),
  )
  const toast = pantauToast()
  const w = mount(PengaturanMerek)
  await w.get('input[maxlength="60"]').setValue('Baru')
  await w.get('[data-testid=form-merek]').trigger('submit')
  await flushPromises()
  expect(panggilan).toContain('PUT /api/v1/admin/aplikasi')
  // Logo > 512 KB ditolak di klien tanpa permintaan.
  const input = w.get('[data-testid=berkas-logo]')
  const besar = new File([new Uint8Array(512 * 1024 + 1)], 'x.png', {
    type: 'image/png',
  })
  Object.defineProperty(input.element, 'files', {
    value: [besar],
    configurable: true,
  })
  await input.trigger('change')
  expect(adaToast(toast, 'maksimal 512 KB')).toBe(true)
  expect(panggilan.some((p) => p.includes('/logo'))).toBe(false)
  // Unggah yang sah.
  const kecil = new File([new Uint8Array([0x89, 0x50, 0x4e, 0x47])], 'x.png', {
    type: 'image/png',
  })
  Object.defineProperty(input.element, 'files', {
    value: [kecil],
    configurable: true,
  })
  await input.trigger('change')
  await flushPromises()
  expect(panggilan).toContain('POST /api/v1/admin/aplikasi/logo')
  // Hapus: Batal = tidak ada permintaan; setuju = DELETE.
  jawabKonfirmasi(false)
  await w.get('[data-testid=hapus-logo]').trigger('click')
  await flushPromises()
  expect(panggilan.some((p) => p.startsWith('DELETE'))).toBe(false)
  jawabKonfirmasi(true)
  await w.get('[data-testid=hapus-logo]').trigger('click')
  await flushPromises()
  expect(panggilan).toContain('DELETE /api/v1/admin/aplikasi/logo')
})
