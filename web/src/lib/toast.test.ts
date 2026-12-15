import { afterEach, expect, test, vi } from 'vitest'
import { api } from './api'
import { pasangToast } from './toast'

afterEach(() => vi.unstubAllGlobals())
const jawab = (status: number, body: unknown) =>
  vi.fn(async () => ({ ok: status < 400, status, json: async () => body }))

test('permintaan yang mengubah data menampilkan toast berhasil; pembacaan tidak', async () => {
  const toast = vi.fn()
  pasangToast(toast)
  vi.stubGlobal('fetch', jawab(200, { data: {} }))
  await api('/x')
  expect(toast).not.toHaveBeenCalled()
  await api('/x', { method: 'PUT', body: '{}' })
  expect(toast).toHaveBeenLastCalledWith({
    state: 'positive',
    title: 'Berhasil',
    description: 'Perubahan tersimpan.',
  })
  await api('/x', { method: 'POST', body: '{}', sukses: 'Kantor ditambahkan.' })
  expect(toast).toHaveBeenLastCalledWith(
    expect.objectContaining({ description: 'Kantor ditambahkan.' }),
  )
  const n = toast.mock.calls.length
  await api('/x', { method: 'POST', sukses: false })
  await api('/auth/login', { method: 'POST' })
  expect(toast.mock.calls.length).toBe(n)
})

test('galat pada permintaan yang mengubah data menampilkan toast merah dengan pesan server', async () => {
  const toast = vi.fn()
  pasangToast(toast)
  vi.stubGlobal(
    'fetch',
    jawab(409, {
      error: {
        pesan: 'Nama kantor sudah dipakai di usaha ini. Gunakan nama lain.',
      },
    }),
  )
  await expect(api('/x', { method: 'POST', body: '{}' })).rejects.toThrow(
    'Nama kantor sudah dipakai',
  )
  expect(toast).toHaveBeenCalledWith({
    state: 'destructive',
    title: 'Gagal',
    description: 'Nama kantor sudah dipakai di usaha ini. Gunakan nama lain.',
  })
  toast.mockClear()
  vi.stubGlobal(
    'fetch',
    jawab(401, { error: { pesan: 'Silakan masuk lagi.' } }),
  )
  await expect(api('/x', { method: 'POST' })).rejects.toThrow()
  expect(toast).not.toHaveBeenCalled()
  await expect(api('/auth/login', { method: 'POST' })).rejects.toThrow()
  expect(toast).toHaveBeenCalledWith({
    state: 'destructive',
    title: 'Gagal',
    description: 'Silakan masuk lagi.',
  })
})
