<script setup lang="ts">
import { computed } from 'vue'

// Grafik batang horizontal tanpa pustaka: satu baris per kategori (nilai terbesar dulu). Angka tetap tersedia sebagai teks
// (daftar berlabel) sehingga terbaca pembaca layar. Dipakai tab Grafik pada daftar (Audit log, Monitor sinkron).
const props = defineProps<{ judul: string; data: { label: string; nilai: number }[]; maks?: number; format?: (n: number) => string }>()
const urut = computed(() => [...props.data].sort((a, b) => b.nilai - a.nilai || a.label.localeCompare(b.label)).slice(0, props.maks ?? 12))
const tertinggi = computed(() => Math.max(1, ...urut.value.map((d) => d.nilai)))
</script>

<template>
  <section class="kartu p-5" :aria-label="judul" data-testid="grafik">
    <h2 class="mb-4 text-lg font-semibold">{{ judul }}</h2>
    <p v-if="!urut.length" class="text-sm text-muted-foreground">Belum ada data untuk digambarkan.</p>
    <ul v-else class="flex flex-col gap-3" role="list">
      <li v-for="d in urut" :key="d.label" class="grid grid-cols-[minmax(0,10rem)_1fr_auto] items-center gap-3 text-sm max-sm:grid-cols-[1fr_auto]">
        <span class="truncate" :title="d.label">{{ d.label }}</span>
        <span class="h-3 rounded bg-muted max-sm:order-last max-sm:col-span-2" aria-hidden="true"><span class="block h-3 rounded bg-primary transition-[width] duration-300" :style="{ width: `${(d.nilai / tertinggi) * 100}%` }"></span></span>
        <span class="text-right tabular-nums font-medium">{{ format ? format(d.nilai) : d.nilai }}</span>
      </li>
    </ul>
  </section>
</template>
