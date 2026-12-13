<script setup lang="ts">
import DaftarRekaman from './components/DaftarRekaman.vue'
import { Alert, Badge } from '@idds/vue'
import { useMuat } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string; tenant?: string; terakhir_sinkron: string | null }
const emit = defineEmits<{ keluar: [] }>()
const { data, galat } = useMuat<Kantor[]>(() => '/kantor', [], () => emit('keluar'))
// Sinkron lebih dari 24 jam lalu (atau belum pernah) ditandai usang agar pemilik tahu datanya belum baru.
const banyakUsaha = () => new Set((data.value ?? []).map((k) => k.tenant)).size > 1
const usang = (k: Kantor) => !k.terakhir_sinkron || Date.now() - Date.parse(k.terakhir_sinkron) > 24 * 3600 * 1000
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header><h1 class="text-2xl font-bold">Kantor</h1><p class="text-sm text-muted-foreground">Kantor Anda dan kapan terakhir mengirim data.</p></header>
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <p v-if="data && !data.length" class="text-sm text-muted-foreground">Belum ada kantor. Kantor muncul setelah aplikasi UsahaKu diaktifkan dengan serial.</p>
    <DaftarRekaman class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3" data-testid="daftar-kantor" resource="kantor" label="kantor">
      <li v-for="k in data" :key="k.kantor_id" class="kartu flex flex-col gap-1 p-4">
        <h2 class="font-semibold">{{ k.nama }}</h2>
        <p v-if="banyakUsaha() && k.tenant" class="text-sm text-muted-foreground">{{ k.tenant }}</p>
        <p class="text-sm text-muted-foreground">{{ k.terakhir_sinkron ? `Sinkron terakhir ${new Date(k.terakhir_sinkron).toLocaleString('id-ID')}` : 'Belum pernah sinkron' }}</p>
        <p><Badge :variant="usang(k) ? 'warning' : 'success'" size="sm">{{ usang(k) ? 'Data usang' : 'Data terbaru' }}</Badge></p>
      </li>
    </DaftarRekaman>
  </main>
</template>
