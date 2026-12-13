<script setup lang="ts">
import { useMuat } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string; terakhir_sinkron: string | null }
const emit = defineEmits<{ keluar: [] }>()
const { data, galat } = useMuat<Kantor[]>(() => '/kantor', [], () => emit('keluar'))
// Sinkron lebih dari 24 jam lalu (atau belum pernah) ditandai usang agar pemilik tahu datanya belum baru.
const usang = (k: Kantor) => !k.terakhir_sinkron || Date.now() - Date.parse(k.terakhir_sinkron) > 24 * 3600 * 1000
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header><h1 class="text-2xl font-bold">Kantor</h1><p class="text-sm text-muted-foreground">Kantor Anda dan kapan terakhir mengirim data.</p></header>
    <p v-if="galat" role="alert" class="text-red-600">{{ galat }}</p>
    <p v-if="data && !data.length" class="text-sm text-muted-foreground">Belum ada kantor. Kantor muncul setelah aplikasi UsahaKu diaktifkan dengan serial.</p>
    <ul class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3" data-testid="daftar-kantor">
      <li v-for="k in data" :key="k.kantor_id" class="kartu flex flex-col gap-1 p-4">
        <h2 class="font-semibold">{{ k.nama }}</h2>
        <p class="text-sm text-muted-foreground">{{ k.terakhir_sinkron ? `Sinkron terakhir ${new Date(k.terakhir_sinkron).toLocaleString('id-ID')}` : 'Belum pernah sinkron' }}</p>
        <p><span class="rounded-full px-2 py-0.5 text-xs" :class="usang(k) ? 'bg-amber-100 text-amber-900' : 'bg-green-100 text-green-800'">{{ usang(k) ? 'Data usang' : 'Data terbaru' }}</span></p>
      </li>
    </ul>
  </main>
</template>
