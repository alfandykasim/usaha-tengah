<script setup lang="ts">
import { Alert, Button } from '@idds/vue'
import { RefreshCw } from '@lucide/vue'
import { useMuat } from '@/lib/muat'

interface Baris { id: number; waktu: string; tenant: string; kantor: string; tabel: string; diterima: number; dilewati: number; ditolak: number; skema_versi: number | null }
const emit = defineEmits<{ keluar: [] }>()
const { data, galat, muat } = useMuat<Baris[]>(() => '/admin/riwayat-sinkron', [], () => emit('keluar'))
const waktu = (iso: string) => new Date(iso).toLocaleString('id-ID')
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-5 px-4 py-6 lg:px-8">
    <header class="flex flex-wrap items-start justify-between gap-3">
      <div><h1 class="text-2xl font-bold">Riwayat sinkron</h1><p class="text-sm text-muted-foreground">200 pengiriman terakhir dari semua kantor: jumlah data diterima, dilewati (sudah ada), dan ditolak.</p></div>
      <Button hierarchy="secondary" :prefix-icon="RefreshCw" class="min-h-11" @click="muat">Muat ulang</Button>
    </header>
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <p v-if="data && !data.length" class="kartu p-4 text-sm text-muted-foreground">Belum ada pengiriman.</p>
    <div v-else-if="data" class="kartu overflow-x-auto">
      <table class="w-full text-left text-sm [&_td]:px-3 [&_td]:py-2 [&_th]:px-3 [&_th]:py-2" data-testid="riwayat">
        <thead><tr><th scope="col">Waktu</th><th scope="col">Tenant · Kantor</th><th scope="col">Tabel</th><th scope="col">Diterima</th><th scope="col">Dilewati</th><th scope="col">Ditolak</th></tr></thead>
        <tbody>
          <tr v-for="r in data" :key="r.id">
            <td>{{ waktu(r.waktu) }}</td><td>{{ r.tenant }} · {{ r.kantor }}</td><td>{{ r.tabel }}</td>
            <td>{{ r.diterima }}</td><td>{{ r.dilewati }}</td><td :class="r.ditolak > 0 ? 'font-semibold text-destructive' : ''">{{ r.ditolak }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </main>
</template>
