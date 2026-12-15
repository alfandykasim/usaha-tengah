import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import Admin from './Admin.vue'
import { jawabKonfirmasi } from './test-util'

afterEach(() => vi.unstubAllGlobals())
const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})

test('tenant bisa dinonaktifkan; hanya yang belum berdata punya tombol Hapus dan meminta konfirmasi', async () => {
  let tenant = [
    {
      id: 'a',
      nama: 'Kosong',
      aktif: true,
      kantor: 0,
      serial: 0,
      bisa_dihapus: true,
      pemilik: [{ id: 'u1', email: 'a@x.id' }],
    },
    {
      id: 'b',
      nama: 'Berdata',
      aktif: true,
      kantor: 1,
      serial: 1,
      bisa_dihapus: false,
      pemilik: [{ id: 'u2', email: 'b@x.id' }],
    },
  ]
  const panggilan: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (init?.method) panggilan.push(`${init.method} ${url}`)
      if (init?.method === 'DELETE')
        tenant = tenant.filter((t) => !url.endsWith(`/${t.id}`))
      if (init?.method === 'PUT')
        tenant = tenant.map((t) =>
          url.includes(`/${t.id}/`)
            ? { ...t, aktif: JSON.parse(String(init.body)).aktif }
            : t,
        )
      return ok(
        url.includes('/admin/tenant') && !init?.method
          ? tenant
          : url.includes('audit-log')
            ? []
            : {},
      )
    }),
  )
  const w = mount(Admin, { props: { bagian: 'utama' } })
  await flushPromises()
  // Yang sudah berdata tidak punya tombol Hapus.
  expect(w.find('[data-testid=hapus-b]').exists()).toBe(false)
  expect(w.text()).toContain('Hanya bisa dinonaktifkan')
  // Nonaktifkan: dialog konfirmasi dulu; Batal = tidak ada permintaan.
  jawabKonfirmasi(false)
  await w.get('[data-testid=aktif-b]').trigger('click')
  await flushPromises()
  expect(panggilan.some((p) => p.startsWith('PUT'))).toBe(false)
  let tanya = jawabKonfirmasi(true)
  await w.get('[data-testid=aktif-b]').trigger('click')
  await flushPromises()
  expect(tanya).toHaveBeenCalledWith(
    expect.objectContaining({ judul: 'Nonaktifkan tenant?' }),
  )
  expect(panggilan).toContain('PUT /api/v1/admin/tenant/b/aktif')
  expect(w.get('[data-testid=aktif-b]').text()).toBe('Aktifkan')
  // Hapus: dialog konfirmasi (merah); Batal = tidak ada permintaan.
  jawabKonfirmasi(false)
  await w.get('[data-testid=hapus-a]').trigger('click')
  await flushPromises()
  expect(panggilan.some((p) => p.startsWith('DELETE'))).toBe(false)
  tanya = jawabKonfirmasi(true)
  await w.get('[data-testid=hapus-a]').trigger('click')
  await flushPromises()
  expect(tanya).toHaveBeenCalledWith(
    expect.objectContaining({ judul: 'Hapus tenant?', bahaya: true }),
  )
  expect(panggilan).toContain('DELETE /api/v1/admin/tenant/a')
  expect(w.text()).not.toContain('Kosong')
})
