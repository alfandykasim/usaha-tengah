<script setup lang="ts" generic="Row">
import { computed, ref, watch } from 'vue'
import { PER_HALAMAN } from '@/lib/paginasi'
import Paginasi from './Paginasi.vue'
import TampilanData from './TampilanData.vue'

const props = withDefaults(
  defineProps<{
    resource: string
    label: string
    rows: Row[]
    columns: { label: string; value: (row: Row) => string | number | null | undefined }[]
    rowKey?: (row: Row) => string
    perHalaman?: number
    judul?: string
    aksiLabel?: string
  }>(),
  { perHalaman: PER_HALAMAN, aksiLabel: 'Aksi' },
)
// Paginasi seragam: daftar lebih dari `perHalaman` baris dipecah; kembali ke halaman 1 bila data berganti.
const halaman = ref(1)
watch(() => props.rows, () => (halaman.value = 1))
const tampil = computed(() => props.rows.slice((halaman.value - 1) * props.perHalaman, halaman.value * props.perHalaman))
</script>

<template>
  <TampilanData :resource="resource" :label="label" :judul="judul" :jumlah="judul ? rows.length : undefined" v-slot="{ mode, desktop }">
    <div v-if="mode === 'daftar'" class="kartu overflow-x-auto" tabindex="0" role="region" :aria-label="label">
      <table class="tabel">
        <thead><tr><th v-for="column in columns" :key="column.label" scope="col">{{ column.label }}</th><th v-if="$slots.aksi" scope="col" class="text-right">{{ aksiLabel }}</th></tr></thead>
        <tbody>
          <tr v-for="(row, index) in tampil" :key="rowKey?.(row) ?? index">
            <td v-for="column in columns" :key="column.label">
              <slot name="field" :row="row" :column="column.label" :value="column.value(row)">{{ column.value(row) ?? '—' }}</slot>
            </td>
            <td v-if="$slots.aksi" class="text-right"><div class="action-group justify-end"><slot name="aksi" :row="row" /></div></td>
          </tr>
        </tbody>
      </table>
    </div>
    <ul v-else class="grid gap-3" :class="desktop ? 'grid-cols-[repeat(auto-fit,minmax(min(100%,19rem),1fr))]' : 'grid-cols-1'">
      <li v-for="(row, index) in tampil" :key="rowKey?.(row) ?? index" class="kartu min-w-0 p-5">
        <dl class="grid gap-2 text-sm wrap-anywhere">
          <div v-for="column in columns" :key="column.label" class="flex flex-wrap justify-between gap-x-2">
            <dt class="text-muted-foreground">{{ column.label }}</dt>
            <dd><slot name="field" :row="row" :column="column.label" :value="column.value(row)">{{ column.value(row) ?? '—' }}</slot></dd>
          </div>
        </dl>
        <div v-if="$slots.aksi" class="action-group border-t pt-3"><slot name="aksi" :row="row" /></div>
      </li>
    </ul>
    <Paginasi v-model="halaman" :total="rows.length" :per-halaman="perHalaman" />
  </TampilanData>
</template>
