import { computed, onScopeDispose, ref } from 'vue'

// Satu batas untuk seluruh web (rancangan P28): lebar CSS 1024 px ke atas memakai template desktop,
// di bawahnya template mobile. Template dipilih lewat JS agar hanya satu salinan navigasi dan data yang hidup.
export const KUERI_DESKTOP = '(min-width: 1024px)'

export type Tata = 'desktop' | 'mobile'

/**
 * Melacak template aktif dan ikut berubah saat jendela diubah ukurannya atau perangkat diputar.
 * Tanpa matchMedia (mis. lingkungan uji tertentu) dianggap desktop.
 */
export function useLayout() {
  const cocok = ref(true)
  if (
    typeof window !== 'undefined' &&
    typeof window.matchMedia === 'function'
  ) {
    const kueri = window.matchMedia(KUERI_DESKTOP)
    const perbarui = () => {
      cocok.value = kueri.matches
    }
    perbarui()
    kueri.addEventListener('change', perbarui)
    onScopeDispose(() => kueri.removeEventListener('change', perbarui))
  }
  const desktop = computed(() => cocok.value)
  const tata = computed<Tata>(() => (cocok.value ? 'desktop' : 'mobile'))
  return { desktop, tata }
}
