import { flushPromises, mount } from '@vue/test-utils'
import { expect, test, vi } from 'vitest'
import Pengguna from './Pengguna.vue'
import { adaPilihan, pilih } from './test-util'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})

test('akun banyak usaha memilih usaha dan daftar pengguna dimuat untuk usaha itu', async () => {
  const diminta: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn((url: string) => {
      diminta.push(url)
      return Promise.resolve(ok([]))
    }),
  )
  const usaha = [
    { id: 'u1', nama: 'Warung A' },
    { id: 'u2', nama: 'Warung B' },
  ]
  const w = mount(Pengguna, {
    props: { saya: 'p@x.id', usaha },
    attachTo: document.body,
  })
  await flushPromises()
  expect(diminta.at(-1)).toBe('/api/v1/pengguna')
  await pilih(w, 'Usaha', 'u2')
  await flushPromises()
  expect(diminta.at(-1)).toBe('/api/v1/pengguna?usaha=u2')
  w.unmount()
})

test('akun satu usaha tidak melihat pemilih usaha', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(() => Promise.resolve(ok([]))),
  )
  const w = mount(Pengguna, {
    props: { saya: 'p@x.id', usaha: [{ id: 'u1', nama: 'Warung A' }] },
  })
  await flushPromises()
  expect(adaPilihan(w, 'Usaha')).toBe(false)
})
