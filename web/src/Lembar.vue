<script setup lang="ts">
import { X } from '@lucide/vue'
import { nextTick, onBeforeUnmount, onMounted, ref, useId } from 'vue'

// Drawer kanan untuk semua formulir, filter, konfirmasi, dan rincian (desktop dan ponsel).
// Escape menutup, fokus dijaga di dalam panel, dan saat ditutup fokus kembali ke tombol pembukanya.
// Bila tombol itu sudah hilang (mis. layout beralih ke desktop) atau tidak pernah mendapat fokus
// (Safari tidak memfokuskan tombol saat diklik), fokus pindah ke `cadangan`.
const props = withDefaults(defineProps<{ judul: string; cadangan?: string }>(), { cadangan: '#konten-panel' })
const emit = defineEmits<{ tutup: [] }>()
const panel = ref<HTMLElement | null>(null)
const isi = ref<HTMLElement | null>(null)
const idJudul = useId()
let pemicu: HTMLElement | null = null
const lebar = ref<number | null>(null)
const batas = (px: number) => Math.min(window.innerWidth * 0.9, Math.max(352, Math.round(px)))
function mulaiSeret(e: PointerEvent) {
  e.preventDefault()
  const x0 = e.clientX
  const w0 = panel.value?.getBoundingClientRect().width ?? 0
  const gerak = (ev: PointerEvent) => (lebar.value = batas(w0 + x0 - ev.clientX))
  const selesai = () => {
    window.removeEventListener('pointermove', gerak)
    window.removeEventListener('pointerup', selesai)
  }
  window.addEventListener('pointermove', gerak)
  window.addEventListener('pointerup', selesai)
}
function kunciLebar(e: KeyboardEvent) {
  const w = panel.value?.getBoundingClientRect().width ?? 0
  if (e.key === 'ArrowLeft') lebar.value = batas(w + 24)
  else if (e.key === 'ArrowRight') lebar.value = batas(w - 24)
  else return
  e.preventDefault()
}

const FOKUS = 'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex="-1"])'

onMounted(async () => {
  pemicu = document.activeElement instanceof HTMLElement && document.activeElement !== document.body ? document.activeElement : null
  await nextTick()
  const pertama = isi.value?.querySelector<HTMLElement>(FOKUS) ?? panel.value
  pertama?.focus()
})

onBeforeUnmount(() => {
  const asal = pemicu
  const cadangan = props.cadangan
  void nextTick(() => {
    const tujuan = asal?.isConnected ? asal : document.querySelector<HTMLElement>(cadangan)
    tujuan?.focus()
  })
})

function tanganiTombol(e: KeyboardEvent) {
  if (e.key === 'Escape') {
    e.stopPropagation()
    emit('tutup')
    return
  }
  if (e.key !== 'Tab' || !panel.value) return
  const daftar = [...panel.value.querySelectorAll<HTMLElement>(FOKUS)]
  const pertama = daftar[0]
  const terakhir = daftar[daftar.length - 1]
  if (!pertama || !terakhir) return
  if (e.shiftKey && (document.activeElement === pertama || document.activeElement === panel.value)) {
    e.preventDefault()
    terakhir.focus()
  } else if (!e.shiftKey && document.activeElement === terakhir) {
    e.preventDefault()
    pertama.focus()
  }
}
</script>

<template>
  <!-- Drawer kanan seperti PeekDrawer aplikasi Layanan: tanpa modal, latar tetap terbaca, lebar bisa diseret (desktop), penuh di ponsel. -->
  <div class="fixed inset-0 z-50 sm:pointer-events-none" data-testid="lembar">
    <div class="absolute inset-0 bg-black/30 sm:hidden" @click="emit('tutup')"></div>
    <aside
      ref="panel"
      role="dialog"
      aria-modal="true"
      :aria-labelledby="idJudul"
      tabindex="-1"
      :style="{ '--lebar-drawer': lebar ? `${lebar}px` : '40%' }"
      class="drawer-lembar pointer-events-auto absolute inset-y-0 right-0 flex w-screen flex-col border-l bg-background text-foreground shadow-xl outline-none sm:w-[var(--lebar-drawer)] sm:max-w-[90vw] sm:min-w-[22rem]"
      @keydown="tanganiTombol"
    >
      <div
        role="separator"
        tabindex="0"
        aria-orientation="vertical"
        aria-label="Ubah lebar panel"
        title="Seret untuk mengubah lebar (klik ganda untuk bawaan)"
        class="absolute inset-y-0 -left-1.5 z-10 hidden w-3 cursor-ew-resize items-center justify-center sm:flex"
        @pointerdown="mulaiSeret"
        @keydown="kunciLebar"
        @dblclick="lebar = null"
      >
        <span class="h-12 w-1.5 rounded-full bg-border"></span>
      </div>
      <header class="flex shrink-0 items-center justify-between gap-2 border-b px-5 py-3">
        <h2 :id="idJudul" class="min-w-0 truncate text-lg font-semibold">{{ judul }}</h2>
        <button type="button" class="grid size-9 shrink-0 place-items-center rounded-lg hover:bg-accent" aria-label="Tutup panel" @click="emit('tutup')">
          <X :size="20" aria-hidden="true" />
        </button>
      </header>
      <div ref="isi" class="min-h-0 flex-1 overflow-y-auto px-5 py-4"><slot /></div>
      <footer v-if="$slots.aksi" class="action-group shrink-0 border-t bg-muted/40 px-5 py-3 pb-[max(.75rem,env(safe-area-inset-bottom))]"><slot name="aksi" /></footer>
    </aside>
  </div>
</template>
