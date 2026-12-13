<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api } from '@/lib/api'
import type { Filter } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string }
defineProps<{ tanpaTanggal?: boolean }>()
const f = defineModel<Filter>({ required: true })
const kantor = ref<Kantor[]>([])
onMounted(async () => {
  kantor.value = await api<Kantor[]>('/kantor').catch(() => [])
})
</script>

<template>
  <div class="kartu flex flex-wrap gap-3 p-3">
    <template v-if="!tanpaTanggal">
      <input v-model="f.dari" type="date" aria-label="Dari" class="isian !w-auto" />
      <input v-model="f.sampai" type="date" aria-label="Sampai" class="isian !w-auto" />
    </template>
    <select v-model="f.kantorId" aria-label="Kantor" class="isian !w-auto">
      <option value="">Semua kantor (gabungan)</option>
      <option v-for="k in kantor" :key="k.kantor_id" :value="k.kantor_id">{{ k.nama }}</option>
    </select>
  </div>
</template>
