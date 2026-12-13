import { createApp } from 'vue'
import './style.css'
import App from './App.vue'

// Pesan validasi bawaan peramban mengikuti bahasa peramban (sering Inggris); ganti ke bahasa aplikasi.
document.addEventListener(
  'invalid',
  (e) => {
    const el = e.target as HTMLInputElement
    const v = el.validity
    el.setCustomValidity(
      v.valueMissing
        ? 'Isian ini wajib diisi.'
        : v.typeMismatch
          ? 'Format isian tidak sesuai, periksa lagi.'
          : v.tooShort
            ? `Minimal ${el.minLength} karakter.`
            : v.rangeUnderflow
              ? `Nilai minimal ${el.min}.`
              : v.rangeOverflow
                ? `Nilai maksimal ${el.max}.`
                : '',
    )
  },
  true,
)
document.addEventListener(
  'input',
  (e) => (e.target as HTMLInputElement).setCustomValidity?.(''),
  true,
)

createApp(App).mount('#app')
