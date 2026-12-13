import { createApp } from 'vue'
import '@fontsource/inter/latin-400.css'
import '@fontsource/inter/latin-500.css'
import '@fontsource/inter/latin-600.css'
import '@fontsource/inter/latin-700.css'
import { setCustomTheme } from '@idds/vue'
import './style.css'
import App from './App.vue'

setCustomTheme({
  name: 'usahaku',
  colors: {
    'primary-25': '#fdfaff',
    'primary-50': '#fdfaff',
    'primary-100': '#faf5fe',
    'primary-200': '#efddfd',
    'primary-300': '#cc9ef0',
    'primary-400': '#b56bf0',
    'primary-500': '#8935cb',
    'primary-600': '#631f99',
    'primary-700': '#3e135f',
    'primary-800': '#1c042f',
    'primary-900': '#11021d',
    'primary-primary': '#8935cb',
    'brand-hover': '#631f99',
  },
})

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
