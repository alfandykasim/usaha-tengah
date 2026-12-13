import { expect, test } from 'vitest'
import { periksaForm } from './validasi'

function pasang(html: string) {
  document.body.innerHTML = `<form>${html}</form>`
  return document.querySelector('form') as HTMLFormElement
}

test('isian kosong ditandai dengan pesan Indonesia dan fokus ke yang pertama', () => {
  const f = pasang(
    '<label><span class="font-medium">Nama usaha</span><input required></label><label><span class="font-medium">Email pemilik</span><input type="email" required></label>',
  )
  expect(periksaForm(f)).toBe(false)
  const [a, b] = f.querySelectorAll('input')
  expect(a.getAttribute('aria-invalid')).toBe('true')
  expect(a.nextElementSibling?.textContent).toBe('Nama usaha wajib diisi.')
  expect(b.getAttribute('aria-invalid')).toBe('true')
  expect(document.activeElement).toBe(a)
})

test('email salah dan terlalu pendek diberi pesan khusus; tanda hilang saat diperbaiki', () => {
  const f = pasang(
    '<label><span class="font-medium">Email</span><input type="email" required value="abc"></label><label><span class="font-medium">Kata sandi</span><input type="password" minlength="8" value="123"></label>',
  )
  periksaForm(f)
  const [e, p] = f.querySelectorAll('input')
  expect(e.nextElementSibling?.textContent).toContain('alamat email yang valid')
  expect(p.nextElementSibling?.textContent).toBe(
    'Kata sandi minimal 8 karakter (sekarang 3).',
  )
  e.value = 'a@b.id'
  p.value = '12345678'
  expect(periksaForm(f)).toBe(true)
  expect(f.querySelector('.lyn-galat')).toBeNull()
  expect(e.hasAttribute('aria-invalid')).toBe(false)
})
