<script setup lang="ts">
import { X } from '@lucide/vue'
import { nextTick, onBeforeUnmount, onMounted, ref, useId } from 'vue'

// Panel terpisah untuk template mobile (filter, formulir, konfirmasi, rincian).
// Escape menutup, fokus dijaga di dalam panel, dan saat ditutup fokus kembali ke tombol pembukanya.
// Bila tombol itu sudah hilang (mis. layout beralih ke desktop) atau tidak pernah mendapat fokus
// (Safari tidak memfokuskan tombol saat diklik), fokus pindah ke `cadangan`.
const props = withDefaults(defineProps<{ judul: string; cadangan?: string }>(), { cadangan: '#konten-panel' })
const emit = defineEmits<{ tutup: [] }>()
const panel = ref<HTMLElement | null>(null)
const isi = ref<HTMLElement | null>(null)
const idJudul = useId()
let pemicu: HTMLElement | null = null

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
  <div class="fixed inset-0 z-50 flex flex-col justify-end bg-black/40 lg:items-center lg:justify-center lg:p-6" data-testid="lembar" @click.self="emit('tutup')">
    <div
      ref="panel"
      role="dialog"
      aria-modal="true"
      :aria-labelledby="idJudul"
      tabindex="-1"
      class="flex max-h-[90dvh] w-full flex-col rounded-t-2xl bg-background text-foreground shadow-xl outline-none lg:max-w-xl lg:rounded-2xl"
      @keydown="tanganiTombol"
    >
      <header class="flex shrink-0 items-center justify-between gap-2 border-b py-1 pr-1 pl-4">
        <h2 :id="idJudul" class="min-w-0 truncate text-lg font-semibold">{{ judul }}</h2>
        <button type="button" class="grid size-11 shrink-0 place-items-center rounded-lg hover:bg-accent" aria-label="Tutup panel" @click="emit('tutup')">
          <X :size="20" aria-hidden="true" />
        </button>
      </header>
      <div ref="isi" class="min-h-0 flex-1 overflow-y-auto p-4"><slot /></div>
      <footer v-if="$slots.aksi" class="action-group shrink-0 border-t p-4 pb-[max(1rem,env(safe-area-inset-bottom))]"><slot name="aksi" /></footer>
    </div>
  </div>
</template>
