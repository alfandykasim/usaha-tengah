import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import { pasangToast } from './lib/toast'
import SistemLog from './SistemLog.vue'
import { jawabKonfirmasi } from './test-util'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
const metrik = (waktu: string) => ({
  interval_detik: 5,
  seri: [
    {
      kunci: 'cpu',
      label: 'CPU',
      satuan: '%',
      maks: 100,
      aman: 60,
      bahaya: 85,
    },
  ],
  info: {
    cpu_inti: 2,
    memori_total_mb: 512,
    disk_total_gb: 10,
    disk_terpakai_gb: 3,
    beban: 0.4,
    os: 'linux',
    arsitektur: 'x86_64',
    region: 'sin',
    mesin: 'abc',
  },
  sampel: [
    {
      waktu,
      cpu: 42,
      memori: 50,
      disk: 30,
      beban: 0.4,
      proses_mb: 40,
      koneksi_db: 3,
    },
  ],
})
const buka = (tab: string) =>
  window.history.replaceState(null, '', `/?tab=${tab}`)
afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
  window.history.replaceState(null, '', '/')
})

test('Sistem & log menampilkan status server, log tersimpan, dan tautan unduh cadangan', async () => {
  const diminta: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      diminta.push(url)
      if (url.endsWith('/admin/sistem/cadangan/otomatis'))
        return ok({
          simpan: 7,
          cadangan: [
            { id: 3, dibuat: '2026-12-17T01:00:00Z', ukuran: 2_097_152 },
          ],
        })
      if (url.endsWith('/admin/sistem/cadangan'))
        return {
          ok: false,
          status: 503,
          json: async () => ({
            error: { pesan: 'Cadangan database gagal dibuat.' },
          }),
        }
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
            koneksi_maks: 100,
            kueri_lama: 1,
            cache_hit: 99.5,
            tabel_terbesar: [
              { nama: 'data_sinkron', ukuran: '8 MB', baris: 1500 },
            ],
            migrasi: 19,
            galat_24_jam: 1,
            peringatan_24_jam: 2,
            baris: { data_sinkron: 1500, tenant: 2, kantor: 3, pengguna: 4 },
          },
        })
      if (url.includes('/metrik')) return ok(metrik('2026-12-17T01:00:00Z'))
      return ok({
        tersimpan: [
          {
            id: 1,
            waktu: '2026-12-16T02:00:00Z',
            tingkat: 'ERROR',
            sumber: 'usaha_pusat::api',
            pesan: 'galat database: putus',
            konteks: {},
            ada_jejak: false,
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
  expect(w.text()).toContain('x86_64')
  expect(diminta.some((u) => u.startsWith('/api/v1/admin/sistem/log'))).toBe(
    true,
  )

  await w.get('[data-testid=tab-log]').trigger('click')
  await flushPromises()
  expect(w.text()).toContain('production.ERROR: galat database: putus')
  expect(w.find('[data-testid=unduh-log]').exists()).toBe(true)

  await w.get('[data-testid=tab-database]').trigger('click')
  await flushPromises()
  const db = w.get('[data-testid=status-database]').text()
  expect(db).toContain('3 / 100')
  expect(db).toContain('99,5%')
  expect(w.text()).toContain('data_sinkron')

  await w.get('[data-testid=tab-cadangan]').trigger('click')
  await flushPromises()
  expect(w.get('[data-testid=cadangan-otomatis]').text()).toContain('2 MB')
  // Galat server saat membuat cadangan tampil sebagai toast, bukan halaman galat browser.
  const toast: string[] = []
  pasangToast((o) => toast.push(o.description ?? o.title))
  await w.get('[data-testid=unduh-cadangan]').trigger('click')
  await flushPromises()
  expect(diminta).toContain('/api/v1/admin/sistem/cadangan')
  expect(toast).toContain('Cadangan database gagal dibuat.')
  w.unmount()
})

test('pulihkan cadangan butuh file, ketik PULIHKAN, dan konfirmasi; file dikirim mentah', async () => {
  buka('cadangan')
  const kiriman: { url: string; init?: RequestInit }[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (init?.method === 'POST') kiriman.push({ url, init })
      if (url.includes('/admin/sistem/status')) return ok(null)
      if (url.includes('/metrik')) return ok(metrik('2026-12-17T01:00:00Z'))
      if (url.includes('/pulihkan')) return ok({ pulih: true, byte: 5 })
      return ok({ tersimpan: [], terbaru: [] })
    }),
  )
  const tanya = jawabKonfirmasi(true)
  const w = mount(SistemLog)
  await flushPromises()
  const tombol = () => w.get('[data-testid=pulihkan] button[type=submit]')
  expect(tombol().attributes('disabled')).toBeDefined()
  expect(w.get('[data-testid=zona-berkas]').text()).toContain(
    'Pilih file .dump atau seret ke sini',
  )
  const berkas = new File([new Uint8Array(2_097_152)], 'usaha.dump')
  const input = w.get('[data-testid=berkas-cadangan]')
  Object.defineProperty(input.element, 'files', { value: [berkas] })
  await input.trigger('change')
  expect(w.get('[data-testid=nama-berkas]').text()).toContain('usaha.dump')
  expect(w.get('[data-testid=nama-berkas]').text()).toContain('2 MB')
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
  w.unmount()
})

test('grafik menampilkan garis aman/bahaya; Jeda menghentikan polling', async () => {
  buka('grafik')
  vi.useFakeTimers()
  const minta: string[] = []
  let n = 0
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      if (url.includes('/metrik')) {
        minta.push(url)
        n++
        return ok(metrik(`2026-12-17T01:00:0${n}Z`))
      }
      if (url.includes('/status')) return ok(null)
      return ok({ tersimpan: [], terbaru: [] })
    }),
  )
  const w = mount(SistemLog)
  await flushPromises()
  expect(w.find('[data-testid=garis-aman]').exists()).toBe(true)
  expect(w.find('[data-testid=garis-bahaya]').exists()).toBe(true)
  expect(w.text()).toContain('42%')
  await vi.advanceTimersByTimeAsync(5_000)
  expect(minta.length).toBe(2)
  expect(minta[1]).toContain('sejak=2026-12-17T01%3A00%3A01Z')
  await w.get('[data-testid=putar-grafik]').trigger('click')
  await vi.advanceTimersByTimeAsync(20_000)
  expect(minta.length).toBe(2)
  w.unmount()
})

test('klik baris log membuka rincian dari /log/{id} dengan jejak di pre', async () => {
  buka('log')
  const diminta: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      diminta.push(url)
      if (url.includes('/sistem/log/7'))
        return ok({
          id: 7,
          waktu: '2026-12-16T02:00:00Z',
          tingkat: 'ERROR',
          sumber: 'usaha_pusat::api',
          pesan: 'galat database: putus',
          konteks: {
            lokasi: 'server/src/x.rs:12',
            kode: 7,
            jejak: '0: usaha_pusat::main\n1: tokio::runtime',
          },
        })
      if (url.includes('/status')) return ok(null)
      if (url.includes('/metrik')) return ok(metrik('2026-12-17T01:00:00Z'))
      return ok({
        tersimpan: [
          {
            id: 7,
            waktu: '2026-12-16T02:00:00Z',
            tingkat: 'ERROR',
            sumber: 'usaha_pusat::api',
            pesan: 'galat database: putus',
            konteks: { lokasi: 'server/src/x.rs:12' },
            ada_jejak: true,
          },
        ],
        terbaru: [],
      })
    }),
  )
  const w = mount(SistemLog, { attachTo: document.body })
  await flushPromises()
  await w.get('[data-testid=baris-log]').trigger('click')
  await flushPromises()
  expect(diminta).toContain('/api/v1/admin/sistem/log/7')
  const jejak = w.get('[data-testid=jejak-log]')
  expect(jejak.element.tagName).toBe('PRE')
  expect(jejak.text()).toContain('tokio::runtime')
  expect(w.get('[data-testid=detail-log]').text()).toContain(
    'server/src/x.rs:12',
  )
  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
  await flushPromises()
  expect(w.find('[data-testid=detail-log]').exists()).toBe(false)
  w.unmount()
})
