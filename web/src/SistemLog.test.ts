import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import SistemLog from './SistemLog.vue'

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
