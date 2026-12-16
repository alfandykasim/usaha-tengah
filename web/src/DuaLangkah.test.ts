import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, test, vi } from 'vitest'
import AdminPengguna from './AdminPengguna.vue'
import DuaLangkah from './DuaLangkah.vue'
import Login from './Login.vue'
import { adaToast, jawabKonfirmasi, pantauToast } from './test-util'

afterEach(() => vi.unstubAllGlobals())
const ok = (data: unknown) => ({
  ok: true,
  status: 200,
  json: async () => ({ data }),
})
const tolak = (status: number, pesan: string) => ({
  ok: false,
  status,
  json: async () => ({ error: { pesan } }),
})
const isi = (init?: RequestInit) => JSON.parse(String(init?.body ?? '{}'))

test('login akun ber-2FA meminta kode dulu; kode salah tetap di langkah kode', async () => {
  const toast = pantauToast()
  const kiriman: { url: string; body: unknown }[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (url.endsWith('/auth/dev/akun')) return tolak(404, 'Tidak ada')
      kiriman.push({ url, body: isi(init) })
      if (url.endsWith('/auth/login'))
        return ok({ perlu_2fa: true, tantangan: 't-1' })
      return isi(init).kode === '123456'
        ? ok({ email: 'p@x.id' })
        : tolak(422, 'Kode verifikasi salah atau sudah dipakai.')
    }),
  )
  const w = mount(Login)
  await flushPromises()
  await w.get('input[type=email]').setValue('p@x.id')
  await w.get('input[type=password]').setValue('rahasia-panjang-1')
  await w.get('form').trigger('submit')
  await flushPromises()
  // Kata sandi benar belum berarti masuk.
  expect(w.emitted('masuk')).toBeUndefined()
  const langkah = w.get('[data-testid=langkah-2fa]')
  await langkah.get('input').setValue('000000')
  await langkah.trigger('submit')
  await flushPromises()
  expect(adaToast(toast, 'Kode verifikasi salah')).toBe(true)
  expect(w.find('[data-testid=langkah-2fa]').exists()).toBe(true)
  await w.get('[data-testid=langkah-2fa] input').setValue('123456')
  await w.get('[data-testid=langkah-2fa]').trigger('submit')
  await flushPromises()
  expect(w.emitted('masuk')).toHaveLength(1)
  expect(kiriman.at(-1)).toEqual({
    url: '/api/v1/auth/login/2fa',
    body: { tantangan: 't-1', kode: '123456' },
  })
})

test('tantangan habis (401) kembali ke isian kata sandi', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      if (url.endsWith('/auth/dev/akun')) return tolak(404, 'Tidak ada')
      if (url.endsWith('/auth/login'))
        return ok({ perlu_2fa: true, tantangan: 't-1' })
      return tolak(
        401,
        'Waktu verifikasi habis. Masuk lagi dengan email dan kata sandi.',
      )
    }),
  )
  const w = mount(Login)
  await flushPromises()
  await w.get('input[type=email]').setValue('p@x.id')
  await w.get('input[type=password]').setValue('rahasia-panjang-1')
  await w.get('form').trigger('submit')
  await flushPromises()
  await w.get('[data-testid=langkah-2fa] input').setValue('123456')
  await w.get('[data-testid=langkah-2fa]').trigger('submit')
  await flushPromises()
  expect(w.find('[data-testid=langkah-2fa]').exists()).toBe(false)
  expect(w.find('input[type=password]').exists()).toBe(true)
})

test('menyiapkan 2FA menampilkan QR dan kunci, lalu aktif setelah kode dikonfirmasi', async () => {
  const toast = pantauToast()
  let aktif = false
  const kiriman: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (url.endsWith('/auth/saya')) return ok({ dua_langkah: aktif })
      kiriman.push(`${url} ${init?.body ?? ''}`)
      if (url.endsWith('/auth/2fa/mulai'))
        return ok({
          rahasia: 'ABCDEFGHIJKLMNOP',
          uri: 'otpauth://x',
          qr_svg: '<svg/>',
        })
      if (url.endsWith('/kode-cadangan'))
        return ok({ kode_cadangan: ['WXYZ-2345'] })
      aktif = url.endsWith('/aktifkan')
      return ok({
        dua_langkah: aktif,
        kode_cadangan: ['ABCD-EFGH', 'IJKL-MNOP'],
      })
    }),
  )
  const w = mount(DuaLangkah)
  await flushPromises()
  expect(w.text()).toContain('Belum aktif')
  await w.get('[data-testid=mulai-2fa]').trigger('click')
  await flushPromises()
  expect(w.get('img').attributes('src')).toContain('data:image/svg+xml')
  expect(w.get('[data-testid=kunci-2fa]').text()).toBe('ABCD EFGH IJKL MNOP')
  await w.get('[data-testid=setel-2fa] input').setValue('123456')
  await w.get('[data-testid=setel-2fa]').trigger('submit')
  await flushPromises()
  expect(kiriman).toContain('/api/v1/auth/2fa/aktifkan {"kode":"123456"}')
  expect(w.text()).toContain('Aktif')
  expect(adaToast(toast, 'Verifikasi dua langkah aktif')).toBe(true)
  // Kode cadangan tampil sekali setelah aktif; bisa diganti dengan kode autentikator.
  expect(w.get('[data-testid=kode-cadangan]').text()).toContain('IJKL-MNOP')
  expect(w.get('[data-testid=sisa-cadangan]').text()).toContain('2')
  await w.get('[data-testid=tutup-cadangan]').trigger('click')
  expect(w.find('[data-testid=kode-cadangan]').exists()).toBe(false)
  await w.get('form').get('input').setValue('111111')
  await w.get('[data-testid=buat-cadangan]').trigger('click')
  await flushPromises()
  expect(kiriman).toContain('/api/v1/auth/2fa/kode-cadangan {"kode":"111111"}')
  expect(w.get('[data-testid=kode-cadangan]').text()).toContain('WXYZ-2345')
  // Mematikan juga butuh kode.
  await w.get('form').get('input').setValue('654321')
  await w.get('form').trigger('submit')
  await flushPromises()
  expect(kiriman).toContain('/api/v1/auth/2fa/nonaktifkan {"kode":"654321"}')
  expect(w.text()).toContain('Belum aktif')
})

test('superadmin mereset 2FA pengguna setelah konfirmasi', async () => {
  let akun = [
    {
      id: 'a',
      email: 'pakai@x.id',
      role: 'owner',
      aktif: true,
      dua_langkah: true,
      tenants: [],
    },
    {
      id: 'b',
      email: 'tanpa@x.id',
      role: 'owner',
      aktif: true,
      dua_langkah: false,
      tenants: [],
    },
  ]
  const hapus: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (init?.method === 'DELETE') {
        hapus.push(url)
        akun = akun.map((a) => ({ ...a, dua_langkah: false }))
        return ok({ dua_langkah: false })
      }
      return ok(akun)
    }),
  )
  const w = mount(AdminPengguna)
  await flushPromises()
  expect(w.find('[data-testid=reset-2fa-b]').exists()).toBe(false)
  jawabKonfirmasi(false)
  await w.get('[data-testid=reset-2fa-a]').trigger('click')
  await flushPromises()
  expect(hapus).toHaveLength(0)
  const tanya = jawabKonfirmasi(true)
  await w.get('[data-testid=reset-2fa-a]').trigger('click')
  await flushPromises()
  expect(tanya).toHaveBeenCalledWith(expect.objectContaining({ bahaya: true }))
  expect(hapus).toEqual(['/api/v1/admin/pengguna/a/2fa'])
  expect(w.find('[data-testid=reset-2fa-a]').exists()).toBe(false)
})
