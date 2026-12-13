<script setup lang="ts">
import { Button } from '@idds/vue'
import { ChevronLeft, ChevronRight } from '@lucide/vue'

// Pengatur halaman yang sama untuk semua daftar. Tersembunyi bila hanya satu halaman.
const props = defineProps<{ total: number; perHalaman: number }>()
const halaman = defineModel<number>({ default: 1 })
const awal = () => (props.total ? (halaman.value - 1) * props.perHalaman + 1 : 0)
const akhir = () => Math.min(props.total, halaman.value * props.perHalaman)
const jumlah = () => Math.max(1, Math.ceil(props.total / props.perHalaman))
</script>

<template>
  <nav v-if="jumlah() > 1" class="flex flex-wrap items-center justify-between gap-3 pt-2 text-sm" aria-label="Halaman daftar" data-testid="paginasi">
    <p class="text-muted-foreground" role="status">{{ awal() }}–{{ akhir() }} dari {{ total }}</p>
    <div class="flex items-center gap-2">
      <Button size="sm" hierarchy="secondary" :prefix-icon="ChevronLeft" :disabled="halaman <= 1" aria-label="Halaman sebelumnya" @click="halaman--">Sebelumnya</Button>
      <span class="tabular-nums">Halaman {{ halaman }} / {{ jumlah() }}</span>
      <Button size="sm" hierarchy="secondary" :suffix-icon="ChevronRight" :disabled="halaman >= jumlah()" aria-label="Halaman berikutnya" @click="halaman++">Berikutnya</Button>
    </div>
  </nav>
</template>
