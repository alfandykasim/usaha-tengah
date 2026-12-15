<script setup lang="ts">
import { Badge } from '@idds/vue'
import TabelRekaman from './components/TabelRekaman.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import { computed } from 'vue'
import { useMuat } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string; tenant?: string; terakhir_sinkron: string | null; aktif?: boolean }
const emit = defineEmits<{ keluar: [] }>()
const { data, galat } = useMuat<Kantor[]>(() => '/kantor', [], () => emit('keluar'))
// Sinkron lebih dari 24 jam lalu (atau belum pernah) ditandai usang agar pemilik tahu datanya belum baru.
const banyakUsaha = () => new Set((data.value ?? []).map((k) => k.tenant)).size > 1
const kolom = computed(() => [
  { label: 'Kantor', value: (k: Kantor) => k.nama },
  ...(banyakUsaha() ? [{ label: 'Usaha', value: (k: Kantor) => k.tenant }] : []),
  { label: 'Sinkron terakhir', value: (k: Kantor) => (k.terakhir_sinkron ? new Date(k.terakhir_sinkron).toLocaleString('id-ID') : 'Belum pernah sinkron') },
  { label: 'Status', value: (k: Kantor) => (k.aktif === false ? 'Nonaktif (tidak disinkron)' : usang(k) ? 'Data usang' : 'Data terbaru') },
])
const usang = (k: Kantor) => !k.terakhir_sinkron || Date.now() - Date.parse(k.terakhir_sinkron) > 24 * 3600 * 1000
</script>

<template>
  <HalamanPanel judul="Kantor" deskripsi="Kantor Anda dan kapan terakhir mengirim data." :galat="galat">
    <p v-if="data && !data.length" class="text-sm text-muted-foreground">Belum ada kantor. Kantor muncul setelah aplikasi UsahaKu diaktifkan dengan serial.</p>
    <TabelRekaman data-testid="daftar-kantor" resource="kantor" label="kantor" judul="Daftar kantor" :rows="data ?? []" :columns="kolom">
      <template #field="{ row, column, value }">
        <Badge v-if="column === 'Status'" :variant="row.aktif === false ? 'neutral' : usang(row) ? 'warning' : 'success'" size="sm">{{ value }}</Badge>
        <span v-else-if="column === 'Kantor'" class="font-semibold">{{ value }}</span>
        <template v-else>{{ value }}</template>
      </template>
    </TabelRekaman>
  </HalamanPanel>
</template>
