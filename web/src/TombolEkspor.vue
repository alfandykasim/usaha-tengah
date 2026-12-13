<script setup lang="ts" generic="T">
import { Button } from '@idds/vue'
import { Download, Printer } from '@lucide/vue'
import { unduhCsv } from '@/lib/ekspor'

const cetak = () => window.print()
const props = defineProps<{ nama: string; kolom?: { label: string; value: (row: T) => string | number | null | undefined }[]; baris?: T[] }>()
</script>

<template>
  <div class="tombol-ekspor flex flex-wrap gap-2">
    <Button v-if="props.kolom && props.baris" hierarchy="secondary" class="min-h-11" :prefix-icon="Download" :disabled="!props.baris.length" @click="unduhCsv(props.nama, props.kolom, props.baris)">Unduh CSV (Excel)</Button>
    <Button hierarchy="secondary" class="min-h-11" :prefix-icon="Printer" @click="cetak">Cetak / simpan PDF</Button>
  </div>
</template>
