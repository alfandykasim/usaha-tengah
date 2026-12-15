import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import PengaturanSmtp from './PengaturanSmtp.vue'
import PulihSandi from './PulihSandi.vue'
import { adaToast, pantauToast } from './test-util'

const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
afterEach(() => {
  vi.unstubAllGlobals()
  window.history.replaceState(null, '', '/')
})

test('lupa kata sandi mengirim email ke server lalu menampilkan pemberitahuan netral', async () => {
  const fetchMock = vi.fn(() => Promise.resolve(ok({ diproses: true })))
  vi.stubGlobal('fetch', fetchMock)
  const w = mount(PulihSandi, { props: { mode: 'lupa' } })
  await w.get('input[type=email]').setValue('a@x.id')
  await w.get('form').trigger('submit')
  await flushPromises()
  expect(fetchMock).toHaveBeenCalledWith(
    '/api/v1/auth/lupa-sandi',
    expect.objectContaining({
      method: 'POST',
      body: JSON.stringify({ email: 'a@x.id' }),
    }),
  )
  expect(w.get('[data-testid=pulih-selesai]').text()).toContain('Periksa email')
})

test('atur ulang memakai token dari URL dan menolak pengulangan yang tidak sama', async () => {
  window.history.replaceState(null, '', '/atur-ulang?token=abc123')
  const toast = pantauToast()
  const fetchMock = vi.fn(() => Promise.resolve(ok({})))
  vi.stubGlobal('fetch', fetchMock)
  const w = mount(PulihSandi, { props: { mode: 'atur' } })
  const [a, b] = w.findAll('input[type=password]')
  await a?.setValue('sandi-baru-123')
  await b?.setValue('beda-sekali-1')
  await w.get('form').trigger('submit')
  expect(fetchMock).not.toHaveBeenCalled()
  expect(adaToast(toast, 'tidak sama')).toBe(true)
  await b?.setValue('sandi-baru-123')
  await w.get('form').trigger('submit')
  await flushPromises()
  expect(fetchMock).toHaveBeenCalledWith(
    '/api/v1/auth/atur-ulang',
    expect.objectContaining({
      body: JSON.stringify({
        token: 'abc123',
        kata_sandi_baru: 'sandi-baru-123',
      }),
    }),
  )
  expect(w.get('[data-testid=pulih-selesai]').text()).toContain(
    'Kata sandi diganti',
  )
})

test('tab SMTP: kata sandi tersimpan tidak ditampilkan dan tidak dikirim bila kosong', async () => {
  const diminta: { url: string; body?: string }[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn((url: string, init?: { body?: string }) => {
      diminta.push({ url, body: init?.body })
      if (url.endsWith('/admin/smtp') && !init?.body)
        return Promise.resolve(
          ok({
            aktif: true,
            host: 'smtp.x.id',
            port: 587,
            mode: 'starttls',
            username: 'u',
            ada_kata_sandi: true,
            dari_email: 'n@x.id',
            dari_nama: 'UsahaKu',
            url_publik: 'https://x.id',
            enkripsi: true,
          }),
        )
      return Promise.resolve(ok({ tersimpan: true }))
    }),
  )
  const w = mount(PengaturanSmtp)
  await flushPromises()
  expect(w.text()).toContain('Sudah tersimpan terenkripsi')
  expect(
    (w.get('input[type=password]').element as HTMLInputElement).value,
  ).toBe('')
  await w.get('[data-testid=form-smtp]').trigger('submit')
  await flushPromises()
  const put = diminta.find((d) => d.body)
  expect(put).toBeTruthy()
  expect(JSON.parse(put?.body ?? '{}')).not.toHaveProperty('kata_sandi')
  expect(JSON.parse(put?.body ?? '{}')).toMatchObject({
    host: 'smtp.x.id',
    port: 587,
    aktif: true,
  })
})
