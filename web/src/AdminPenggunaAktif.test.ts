import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import AdminPengguna from './AdminPengguna.vue'
import { jawabKonfirmasi } from './test-util'

afterEach(() => vi.unstubAllGlobals())
const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})

test('akun bisa dinonaktifkan (dengan konfirmasi) dan diaktifkan kembali, termasuk yang tanpa tenant', async () => {
  let akun = [
    {
      id: 'a',
      email: 'aktif@x.id',
      role: 'owner',
      aktif: true,
      tenants: [{ id: 't', nama: 'Warung' }],
    },
    { id: 'b', email: 'yatim@x.id', role: 'owner', aktif: false, tenants: [] },
  ]
  const panggilan: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (init?.method === 'PUT') {
        panggilan.push(`PUT ${url}`)
        const aktif = JSON.parse(String(init.body)).aktif
        akun = akun.map((a) =>
          url.includes(`/${a.id}/`) ? { ...a, aktif } : a,
        )
        return ok({ aktif })
      }
      return ok(akun)
    }),
  )
  const w = mount(AdminPengguna)
  await flushPromises()
  expect(w.text()).toContain('Tanpa tenant')
  // Aktifkan akun yang nonaktif: langsung, tanpa dialog.
  await w.get('[data-testid=aktif-b]').trigger('click')
  await flushPromises()
  expect(panggilan).toContain('PUT /api/v1/admin/pengguna/b/aktif')
  expect(w.get('[data-testid=aktif-b]').text()).toBe('Nonaktifkan')
  // Nonaktifkan: dialog dulu; Batal = tidak ada permintaan.
  jawabKonfirmasi(false)
  await w.get('[data-testid=aktif-a]').trigger('click')
  await flushPromises()
  expect(panggilan).toHaveLength(1)
  const tanya = jawabKonfirmasi(true)
  await w.get('[data-testid=aktif-a]').trigger('click')
  await flushPromises()
  expect(tanya).toHaveBeenCalledWith(
    expect.objectContaining({ judul: 'Nonaktifkan akun?', bahaya: true }),
  )
  expect(panggilan).toContain('PUT /api/v1/admin/pengguna/a/aktif')
  expect(w.get('[data-testid=aktif-a]').text()).toBe('Aktifkan')
})
