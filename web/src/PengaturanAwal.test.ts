import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import Login from './Login.vue'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => vi.unstubAllGlobals())

test('server tanpa superadmin menampilkan pengaturan awal lalu langsung masuk', async () => {
  const kirim: unknown[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (url.endsWith('/auth/awal') && init?.method === 'POST') {
        kirim.push(JSON.parse(String(init.body)))
        return ok({ role: 'superadmin' })
      }
      if (url.endsWith('/auth/awal')) return ok({ perlu: true })
      return { ok: false, status: 404, json: async () => ({}) }
    }),
  )
  const w = mount(Login)
  await flushPromises()
  const form = w.get('[data-testid=pengaturan-awal]')
  await form.get('input[type=email]').setValue('admin@x.id')
  const [a, b] = form.findAll('input[type=password]')
  await a.setValue('rahasia-panjang-1')
  await b.setValue('rahasia-panjang-1')
  await form.trigger('submit')
  await flushPromises()
  expect(kirim).toEqual([
    { email: 'admin@x.id', kata_sandi: 'rahasia-panjang-1' },
  ])
  expect(w.emitted('masuk')).toHaveLength(1)
})
