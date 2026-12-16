<script setup lang="ts" generic="T">
import { Button } from '@idds/vue'
import { Download, Printer } from '@lucide/vue'
import { ref } from 'vue'
import { unduhCsv } from '@/lib/ekspor'
import { toastGalat } from '@/lib/toast'

type Kolom = { label: string; value: (row: T) => string | number | null | undefined }
const cetak = () => window.print()
// `semua`: untuk tabel berhalaman di server, ambil seluruh baris (sesuai filter) saat tombol ditekan.
const props = defineProps<{ nama: string; kolom?: Kolom[]; baris?: T[]; semua?: () => Promise<{ kolom: Kolom[]; baris: T[] }> }>()
const memuat = ref(false)

async function unduh() {
  if (props.semua) {
    memuat.value = true
    try {
      const { kolom, baris } = await props.semua()
      unduhCsv(props.nama, kolom, baris)
    } catch {
      toastGalat('Data untuk diunduh gagal diambil. Coba lagi.')
    } finally {
      memuat.value = false
    }
  } else if (props.kolom && props.baris) unduhCsv(props.nama, props.kolom, props.baris)
}
</script>

<template>
  <div class="tombol-ekspor flex flex-wrap gap-2">
    <Button v-if="props.semua || (props.kolom && props.baris)" hierarchy="secondary" class="min-h-11" :prefix-icon="Download" :disabled="memuat || (!props.semua && !props.baris?.length)" @click="unduh">{{ memuat ? 'Menyiapkan…' : 'Unduh CSV (Excel)' }}</Button>
    <Button hierarchy="secondary" class="min-h-11" :prefix-icon="Printer" @click="cetak">Cetak / simpan PDF</Button>
  </div>
</template>
