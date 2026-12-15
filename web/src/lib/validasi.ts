// Validasi form berbahasa Indonesia (pola Layanan): isian salah diberi tanda merah dan pesan di bawahnya,
// lalu fokus pindah ke isian salah pertama. Tanda hilang begitu isian diubah.
type Isian = HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement

const adaIsian = (el: Element): el is Isian =>
  el instanceof HTMLElement &&
  ['INPUT', 'SELECT', 'TEXTAREA'].includes(el.tagName)

/** Nama isian untuk pesan: label Bidang, aria-label, atau nama generik. */
export function namaIsian(el: Isian): string {
  const dariLabel = el
    .closest('label')
    ?.querySelector('span.font-medium')
    ?.textContent?.trim()
  return (dariLabel || el.getAttribute('aria-label') || 'Isian ini').replace(
    /\s*\(opsional\)\s*$/i,
    '',
  )
}

export function pesanGalat(el: Isian): string {
  const v = el.validity
  const nama = namaIsian(el)
  const input = el as HTMLInputElement
  if (v.valueMissing)
    return el.tagName === 'SELECT'
      ? `Pilih ${nama.toLowerCase()}.`
      : `${nama} wajib diisi.`
  if (v.typeMismatch)
    return input.type === 'email'
      ? `${nama} harus berupa alamat email yang valid, contoh nama@usaha.id.`
      : `Format ${nama.toLowerCase()} tidak sesuai.`
  if (v.tooShort)
    return `${nama} minimal ${input.minLength} karakter (sekarang ${input.value.length}).`
  if (v.tooLong) return `${nama} maksimal ${input.maxLength} karakter.`
  if (v.rangeUnderflow) return `${nama} minimal ${input.min}.`
  if (v.rangeOverflow) return `${nama} maksimal ${input.max}.`
  if (v.badInput) return `${nama} harus berupa angka yang valid.`
  if (v.patternMismatch)
    return el.title || `Format ${nama.toLowerCase()} tidak sesuai.`
  return v.customError ? el.validationMessage : `${nama} tidak valid.`
}

let urut = 0
function tandai(el: Isian) {
  bersihkan(el)
  const id = `galat-${++urut}`
  const p = document.createElement('p')
  p.id = id
  p.className = 'lyn-galat'
  p.setAttribute('role', 'alert')
  p.textContent = pesanGalat(el)
  el.after(p)
  el.setAttribute('aria-invalid', 'true')
  el.setAttribute(
    'aria-describedby',
    [el.getAttribute('aria-describedby'), id].filter(Boolean).join(' '),
  )
}

function bersihkan(el: Isian) {
  const id = el.nextElementSibling?.classList.contains('lyn-galat')
    ? el.nextElementSibling.id
    : ''
  if (!id) return
  el.nextElementSibling?.remove()
  el.removeAttribute('aria-invalid')
  const sisa = (el.getAttribute('aria-describedby') ?? '')
    .split(' ')
    .filter((x) => x && x !== id)
    .join(' ')
  if (sisa) el.setAttribute('aria-describedby', sisa)
  else el.removeAttribute('aria-describedby')
}

import { toastGalat } from './toast'

/** Periksa satu form; true bila semua isian sah. Isian salah ditandai dan yang pertama difokuskan. */
export function periksaForm(form: HTMLFormElement): boolean {
  const semua = [...form.elements].filter(adaIsian)
  semua.forEach(bersihkan)
  const salah = semua.filter((el) => el.willValidate && !el.checkValidity())
  salah.forEach(tandai)
  const pertama = salah[0]
  if (pertama) {
    toastGalat(
      salah.length > 1
        ? `${pesanGalat(pertama)} (+${salah.length - 1} isian lain)`
        : pesanGalat(pertama),
      'Isian belum benar',
    )
    pertama.scrollIntoView?.({ block: 'center' })
    pertama.focus({ preventScroll: true })
  }
  return !pertama
}

export function pasangValidasi() {
  // Matikan balon validasi bawaan peramban (bahasa mengikuti peramban) sebelum ia sempat tampil.
  const matikanBalon = (e: Event) =>
    (e.target as Element | null)
      ?.closest?.('form')
      ?.setAttribute('novalidate', '')
  document.addEventListener('focusin', matikanBalon, true)
  document.addEventListener('pointerdown', matikanBalon, true)
  document.addEventListener(
    'submit',
    (e) => {
      const form = e.target
      if (form instanceof HTMLFormElement && !periksaForm(form)) {
        e.preventDefault()
        e.stopImmediatePropagation()
      }
    },
    true,
  )
  const hapus = (e: Event) =>
    adaIsian(e.target as Element) && bersihkan(e.target as Isian)
  document.addEventListener('input', hapus, true)
  document.addEventListener('change', hapus, true)
}
