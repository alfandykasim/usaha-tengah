import { enableAutoUnmount } from '@vue/test-utils'
import { afterEach } from 'vitest'

// Komponen yang masih terpasang ikut bereaksi pada perubahan URL tes berikutnya; lepas otomatis setelah tiap tes.
enableAutoUnmount(afterEach)
// URL (halaman, tab, filter) tersimpan di window; kembalikan ke awal agar tes tidak saling mempengaruhi.
afterEach(() => window.history.replaceState(null, '', '/'))
