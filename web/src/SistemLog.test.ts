import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import SistemLog from './SistemLog.vue'
import { jawabKonfirmasi } from './test-util'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => {
  vi.unstubAllGlobals()
  window.history.replaceState(null, '', '/')
})

test('Sistem & log menampilkan status server, log tersimpan, dan tautan unduh cadangan', async () => {
  const diminta: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      diminta.push(url)
      if (url.includes('/admin/sistem/status'))
        return ok({
          versi: '0.1.2',
          mulai: '2026-12-16T01:00:00Z',
          uptime_detik: 7_500,
          memori_mb: 42.5,
          database: {
            versi: '17.12',
            ukuran: '12 MB',
            koneksi: 3,
            migrasi: 19,
            galat_24_jam: 1,
            peringatan_24_jam: 2,
            baris: { data_sinkron: 1500, tenant: 2, kantor: 3, pengguna: 4 },
          },
        })
      return ok({
        tersimpan: [
          {
            id: 1,
            waktu: '2026-12-16T02:00:00Z',
            tingkat: 'ERROR',
            sumber: 'usaha_pusat::api',
            pesan: 'galat database: putus',
          },
        ],
        terbaru: [],
      })
    }),
  )
  const w = mount(SistemLog)
  await flushPromises()
  const status = w.get('[data-testid=status-sistem]').text()
  expect(status).toContain('0.1.2')
  expect(status).toContain('Menyala 2 jam 5 menit')
  expect(status).toContain('12 MB')
  expect(w.text()).toContain('galat database: putus')
  expect(w.get('[data-testid=unduh-cadangan]').attributes('href')).toBe(
    '/api/v1/admin/sistem/cadangan',
  )
  expect(diminta.some((u) => u.startsWith('/api/v1/admin/sistem/log'))).toBe(
    true,
  )
})

test('pulihkan cadangan butuh file, ketik PULIHKAN, dan konfirmasi; file dikirim mentah', async () => {
  const kiriman: { url: string; init?: RequestInit }[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (init?.method === 'POST') kiriman.push({ url, init })
      if (url.includes('/admin/sistem/status')) return ok(null)
      if (url.includes('/pulihkan')) return ok({ pulih: true, byte: 5 })
      return ok({ tersimpan: [], terbaru: [] })
    }),
  )
  const tanya = jawabKonfirmasi(true)
  const w = mount(SistemLog)
  await flushPromises()
  const tombol = () => w.get('[data-testid=pulihkan] button[type=submit]')
  expect(tombol().attributes('disabled')).toBeDefined()
  const berkas = new File(['PGDMP…'], 'usaha.dump')
  const input = w.get('[data-testid=berkas-cadangan]')
  Object.defineProperty(input.element, 'files', { value: [berkas] })
  await input.trigger('change')
  await w.get('[data-testid=ketik-pulihkan]').setValue('pulihkan')
  expect(tombol().attributes('disabled')).toBeDefined()
  await w.get('[data-testid=ketik-pulihkan]').setValue('PULIHKAN')
  await w.get('[data-testid=pulihkan]').trigger('submit')
  await flushPromises()
  expect(tanya).toHaveBeenCalledOnce()
  expect(kiriman).toHaveLength(1)
  expect(kiriman[0].init?.body).toBe(berkas)
  expect(
    (kiriman[0].init?.headers as Record<string, string> | undefined)?.[
      'X-Konfirmasi'
    ],
  ).toBe('PULIHKAN')
})
