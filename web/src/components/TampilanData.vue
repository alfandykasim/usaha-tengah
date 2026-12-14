<script setup lang="ts">
import { Button } from '@idds/vue'
import { LayoutGrid, List } from '@lucide/vue'
import { computed, onMounted, onUnmounted, ref } from 'vue'

// Kepala seragam setiap daftar: judul (dan jumlah) di kiri, pemilih Daftar/Kartu di kanan. Isi daftar/tabel di bawahnya.
type Mode = 'daftar' | 'kartu'
const props = defineProps<{ resource: string; label: string; judul?: string; jumlah?: number }>()
const preferred = ref<Mode | null>(null)
const desktop = ref(false)
const mode = computed(() => preferred.value ?? (desktop.value ? 'daftar' : 'kartu'))
const storageKey = () => `usahaku.tampilan.${props.resource}`
let breakpoint: MediaQueryList | undefined

function updateLayout() {
  desktop.value = breakpoint?.matches ?? false
}

function choose(value: Mode) {
  preferred.value = value
  try {
    localStorage.setItem(storageKey(), value)
  } catch {
    // Pilihan tetap berlaku selama halaman terbuka.
  }
}

onMounted(() => {
  try {
    const saved = localStorage.getItem(storageKey())
    if (saved === 'daftar' || saved === 'kartu') preferred.value = saved
  } catch {
    // Pakai mode awal dari ukuran viewport.
  }
  breakpoint = window.matchMedia('(min-width: 1024px)')
  updateLayout()
  breakpoint.addEventListener('change', updateLayout)
})

onUnmounted(() => breakpoint?.removeEventListener('change', updateLayout))
</script>

<template>
  <div class="flex min-w-0 flex-col gap-3" :data-mode="mode">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h2 v-if="judul" class="text-lg font-semibold">{{ judul }}<span v-if="jumlah !== undefined" class="ml-2 text-sm font-normal text-muted-foreground">({{ jumlah }})</span></h2>
      <div class="ml-auto flex flex-wrap items-center gap-2 max-lg:w-full"><slot name="alat" />
      <div class="flex min-w-0 gap-1 rounded-lg border bg-card p-1 max-lg:w-full max-lg:*:flex-1" role="group" :aria-label="`Tampilan ${label}`">
        <Button size="sm" :prefix-icon="List" hierarchy="tertiary" :aria-pressed="mode === 'daftar'" @click="choose('daftar')">Daftar</Button>
        <Button size="sm" :prefix-icon="LayoutGrid" hierarchy="tertiary" :aria-pressed="mode === 'kartu'" @click="choose('kartu')">Kartu</Button>
      </div></div>
    </div>
    <slot :mode="mode" :desktop="desktop" />
  </div>
</template>

<style scoped>
[aria-pressed="true"] {
  background: var(--ina-primary-200);
  color: var(--accent-foreground);
}
</style>
