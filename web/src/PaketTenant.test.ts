import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import DetailTenant from './DetailTenant.vue'

afterEach(() => vi.unstubAllGlobals())
const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})

test('superadmin menyimpan paket langganan tenant; kosong = tanpa batas', async () => {
  const kiriman: unknown[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (init?.method === 'PUT') kiriman.push(JSON.parse(String(init.body)))
      if (url.endsWith('/pratinjau')) return ok(null)
      return ok({
        id: 't1',
        nama: 'Warung',
        aktif: true,
        email_kontak: null,
        telepon: null,
        paket: 'Gratis',
        maks_kantor: 2,
        aktif_sampai: null,
        pengguna: [],
        kantor: [],
        serial: [],
      })
    }),
  )
  const w = mount(DetailTenant, { props: { tenantId: 't1' } })
  await flushPromises()
  expect(
    (w.get('[data-testid=paket-maks]').element as HTMLInputElement).value,
  ).toBe('2')
  await w.get('[data-testid=paket-maks]').setValue('')
  await w.get('[data-testid=form-paket]').trigger('submit')
  await flushPromises()
  expect(kiriman).toEqual([
    { paket: 'Gratis', maks_kantor: null, aktif_sampai: null },
  ])
  expect(w.get('[data-testid=ekspor-tenant]').attributes('href')).toBe(
    '/api/v1/admin/tenant/t1/ekspor',
  )
})
