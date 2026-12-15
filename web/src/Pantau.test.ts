import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import DasborAdmin from './DasborAdmin.vue'
import PerangkatSinkron from './PerangkatSinkron.vue'
import RiwayatSinkron from './RiwayatSinkron.vue'
import { jawabKonfirmasi } from './test-util'

const kirim = (data: unknown) =>
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => ({
      ok: true,
      status: 200,
      json: async () => ({
        data: url.includes('/notifikasi')
          ? [
              {
                jenis: 'serial_segera',
                tenant: 'Warung',
                pesan: 'Serial Lama berakhir 2026-12-20.',
              },
            ]
          : data,
      }),
    })),
  )
afterEach(() => vi.unstubAllGlobals())

test('dasbor admin menampilkan angka dan serial segera berakhir', async () => {
  kirim({
    tenant_aktif: 3,
    tenant_nonaktif: 0,
    serial_aktif: 5,
    serial_hampir_habis: 1,
    serial_kedaluwarsa: 0,
    serial_dicabut: 0,
    kantor: 4,
    kantor_terikat: 2,
    sinkron_terlambat: 1,
    belum_sinkron: 1,
    serial_segera: [
      {
        id: 's1',
        tenant: 'Warung',
        nama: 'Warung Maju',
        berakhir: '2026-12-30',
      },
    ],
  })
  const w = mount(DasborAdmin)
  await flushPromises()
  expect(w.get('[data-testid=ringkasan]').text()).toContain('Tenant aktif3')
  expect(w.text()).toContain('Warung Maju · Warung')
  expect(w.get('[data-testid=notifikasi]').text()).toContain(
    'Serial Lama berakhir',
  )
})

test('perangkat sinkron meminta konfirmasi sebelum melepas ikatan', async () => {
  kirim([
    {
      tenant_id: 't',
      tenant: 'Warung',
      kantor_id: 'k',
      kantor: 'Pusat',
      mesin: 'Kasir 1',
      terhubung_pada: '2026-12-13T08:00:00Z',
      terakhir_pada: '2026-12-13T09:00:00Z',
    },
  ])
  const tanya = jawabKonfirmasi(false)
  const w = mount(PerangkatSinkron)
  await flushPromises()
  expect(w.text()).toContain('Kasir 1')
  await w
    .findAll('button')
    .find((b) => b.text() === 'Lepas ikatan')
    ?.trigger('click')
  await flushPromises()
  expect(tanya).toHaveBeenCalledWith(
    expect.objectContaining({ judul: 'Lepas ikatan?', bahaya: true }),
  )
  expect(tanya.mock.calls[0]?.[0].pesan).toContain('berhenti mengirim')
})

test('riwayat sinkron menampilkan jumlah ditolak', async () => {
  kirim([
    {
      id: 1,
      waktu: '2026-12-13T08:00:00Z',
      tenant: 'Warung',
      kantor: 'Pusat',
      tabel: 'products',
      diterima: 3,
      dilewati: 1,
      ditolak: 2,
      skema_versi: 42,
    },
  ])
  const w = mount(RiwayatSinkron)
  await flushPromises()
  expect(w.get('[data-testid=riwayat] tbody').text()).toContain('products')
})
