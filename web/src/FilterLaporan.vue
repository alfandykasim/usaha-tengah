<script setup lang="ts">
import { Button } from '@idds/vue'
import { onMounted, ref } from 'vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'
import type { Filter } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string }
defineProps<{ tanpaTanggal?: boolean }>()
const emit = defineEmits<{ kantor: [Kantor[]] }>()
const f = defineModel<Filter>({ required: true })
const kantor = ref<Kantor[]>([])
const iso = (d: Date) => new Date(d.getTime() - d.getTimezoneOffset() * 60000).toISOString().slice(0, 10)
// Pintasan periode: pemilik usaha kecil berpikir "hari ini / minggu ini / bulan ini", bukan tanggal.
const PERIODE = [
  { label: 'Hari ini', dari: () => new Date() },
  { label: '7 hari', dari: () => new Date(Date.now() - 6 * 864e5) },
  { label: 'Bulan ini', dari: () => new Date(new Date().getFullYear(), new Date().getMonth(), 1) },
]
const pilih = (p: (typeof PERIODE)[number]) => {
  f.value = { ...f.value, dari: iso(p.dari()), sampai: iso(new Date()) }
}
const aktif = (p: (typeof PERIODE)[number]) => f.value.dari === iso(p.dari()) && f.value.sampai === iso(new Date())
onMounted(async () => {
  kantor.value = await api<Kantor[]>('/kantor').catch(() => [])
  emit('kantor', kantor.value)
})
</script>

<template>
  <div class="kartu flex flex-wrap items-end gap-4 p-4">
    <template v-if="!tanpaTanggal">
      <div class="flex flex-wrap gap-1 self-end rounded-lg bg-muted p-1" role="group" aria-label="Periode cepat">
        <Button
          v-for="p in PERIODE"
          :key="p.label"
          size="sm"
          :hierarchy="aktif(p) ? 'primary' : 'tertiary'"
          :aria-pressed="aktif(p)"
          @click="pilih(p)"
        >{{ p.label }}</Button>
      </div>
      <Bidang label="Dari"><input v-model="f.dari" type="date" aria-label="Dari" class="isian !w-auto" /></Bidang>
      <Bidang label="Sampai"><input v-model="f.sampai" type="date" aria-label="Sampai" class="isian !w-auto" /></Bidang>
    </template>
    <Bidang label="Kantor">
      <select v-model="f.kantorId" aria-label="Kantor" class="isian !w-auto">
        <option value="">Semua kantor (gabungan)</option>
        <option v-for="k in kantor" :key="k.kantor_id" :value="k.kantor_id">{{ k.nama }}</option>
      </select>
    </Bidang>
  </div>
</template>
