<script setup lang="ts" generic="Id extends string">
import { ref } from 'vue'

// Tab seragam. Nilainya dipegang halaman lewat `useParam('tab', awal, true)` (lib/rute) sehingga tab ada di URL
// (`?tab=`): bisa dibagikan, tahan dimuat ulang, dan tombol Kembali berfungsi. Panah kiri/kanan, Home, End memindahkan tab.
const props = defineProps<{ tabs: readonly { id: Id; label: string; ikon?: unknown }[]; label?: string }>()
const aktif = defineModel<string>({ required: true })
const daftar = ref<HTMLElement | null>(null)
const terpilih = () => props.tabs.find((t) => t.id === aktif.value)?.id ?? props.tabs[0]?.id

function tombol(e: KeyboardEvent) {
  const i = props.tabs.findIndex((t) => t.id === terpilih())
  const ke = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: props.tabs.length - 1 }[e.key]
  if (ke === undefined) return
  e.preventDefault()
  const tujuan = props.tabs[(ke + props.tabs.length) % props.tabs.length]
  if (!tujuan) return
  aktif.value = tujuan.id
  queueMicrotask(() => daftar.value?.querySelector<HTMLElement>(`[data-tab="${tujuan.id}"]`)?.focus())
}
</script>

<template>
  <div ref="daftar" role="tablist" :aria-label="label ?? 'Bagian halaman'" class="-mx-4 flex gap-1 overflow-x-auto border-b px-4 lg:mx-0 lg:px-0" @keydown="tombol">
    <button
      v-for="t in tabs"
      :id="`tab-${t.id}`"
      :key="t.id"
      type="button"
      role="tab"
      :data-tab="t.id"
      :data-testid="`tab-${t.id}`"
      :aria-selected="terpilih() === t.id"
      :tabindex="terpilih() === t.id ? 0 : -1"
      class="-mb-px flex min-h-11 shrink-0 items-center gap-2 border-b-2 px-4 text-sm font-medium whitespace-nowrap"
      :class="terpilih() === t.id ? 'border-primary text-primary' : 'border-transparent text-muted-foreground hover:text-foreground'"
      @click="aktif = t.id"
    >
      <component :is="t.ikon" v-if="t.ikon" :size="16" aria-hidden="true" />{{ t.label }}
    </button>
  </div>
</template>
