<script setup lang="ts">
import { Button } from '@idds/vue'
import { RefreshCw, SlidersHorizontal, X } from '@lucide/vue'
import { ref } from 'vue'
import Lembar from '../Lembar.vue'

// Bilah filter seragam (pola admin-crud): isian cepat (slot `cari`) + tombol Filter berlencana jumlah yang membuka
// drawer kanan (slot bawaan = isian lanjutan, footer Bersihkan semua / Terapkan) + chip filter aktif yang bisa dilepas satu per satu.
// Ekspor (CSV/PDF) ada di aksi header halaman, bukan di sini.
export interface ChipFilter { kunci: string; label: string; tetap?: boolean }
const props = defineProps<{ chip?: ChipFilter[]; muat?: () => unknown }>()
const emit = defineEmits<{ buka: []; terapkan: []; hapus: [kunci: string]; bersihkan: [] }>()
const terbuka = ref(false)
const memuat = ref(false)
async function muatUlang() {
  memuat.value = true
  try {
    await props.muat?.()
  } finally {
    memuat.value = false
  }
}
const buka = () => {
  emit('buka')
  terbuka.value = true
}
const terapkan = () => {
  emit('terapkan')
  terbuka.value = false
}
const bersihkan = () => {
  emit('bersihkan')
  terbuka.value = false
}
</script>

<template>
  <div class="bilah-alat">
    <div class="flex flex-wrap items-end gap-x-4 gap-y-3">
      <slot name="cari" />
      <ul v-if="chip?.length" class="flex min-w-0 flex-1 flex-wrap items-center gap-2 self-center" aria-label="Filter aktif" data-testid="chip-filter">
        <li v-for="c in chip" :key="c.kunci" class="inline-flex items-center gap-1 rounded-full bg-accent px-3 py-1 text-sm text-accent-foreground">
          {{ c.label }}
          <button v-if="!c.tetap" type="button" class="grid size-5 place-items-center rounded-full hover:bg-background/60" :aria-label="`Hapus filter ${c.label}`" @click="emit('hapus', c.kunci)"><X :size="14" aria-hidden="true" /></button>
        </li>
        <li v-if="chip.some((c) => !c.tetap)"><button type="button" class="text-sm font-medium text-primary underline-offset-2 hover:underline" @click="emit('bersihkan')">Bersihkan semua</button></li>
      </ul>
      <p v-else-if="$slots.default && !$slots.cari" class="self-center text-sm text-muted-foreground">Tidak ada filter aktif.</p>
      <Button v-if="muat" hierarchy='secondary' :class="$slots.default ? 'shrink-0' : 'ml-auto shrink-0'" :prefix-icon="RefreshCw" :disabled="memuat" data-testid="muat-ulang" @click="muatUlang">{{ memuat ? 'Memuat…' : 'Muat ulang' }}</Button>
      <Button v-if="$slots.default" hierarchy="secondary" :class="muat ? 'shrink-0' : 'ml-auto shrink-0'" :prefix-icon="SlidersHorizontal" :aria-expanded="terbuka" data-testid="buka-filter" @click="buka">
        Filter<span v-if="chip?.some((c) => !c.tetap)" class="ml-1.5 rounded-full bg-primary px-1.5 text-xs text-primary-foreground" data-testid="jumlah-filter">{{ chip.filter((c) => !c.tetap).length }}</span>
      </Button>
    </div>
  </div>
  <Lembar v-if="terbuka" judul="Filter" cadangan="[data-testid=buka-filter]" @tutup="terbuka = false">
    <form id="form-filter" class="flex flex-col gap-4 [&_.isian]:!w-full" @submit.prevent="terapkan"><slot /></form>
    <template #aksi>
      <Button type="button" hierarchy="secondary" @click="bersihkan">Bersihkan semua</Button>
      <Button type="button" data-testid="terapkan-filter" @click="terapkan">Terapkan</Button>
    </template>
  </Lembar>
</template>
