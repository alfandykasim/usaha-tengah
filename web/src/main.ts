import '@fontsource/inter/latin-400.css'
import '@fontsource/inter/latin-500.css'
import '@fontsource/inter/latin-600.css'
import '@fontsource/inter/latin-700.css'
import { ConfirmationProvider, setCustomTheme, ToastProvider } from '@idds/vue'
import { createApp, h } from 'vue'
import PenyajiKonfirmasi from './components/PenyajiKonfirmasi.vue'
import PenyajiToast from './components/PenyajiToast.vue'
import './style.css'
import App from './App.vue'
import { muatAplikasi } from './lib/aplikasi'
import { pasangValidasi } from './lib/validasi'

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

pasangValidasi()
void muatAplikasi()

createApp({
  render: () =>
    h(ToastProvider, null, {
      default: () => [
        h(PenyajiToast),
        h(ConfirmationProvider, null, {
          default: () => [h(PenyajiKonfirmasi), h(App)],
        }),
      ],
    }),
}).mount('#app')
