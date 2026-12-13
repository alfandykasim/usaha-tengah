<script setup lang="ts">
import HalamanPanel from './components/HalamanPanel.vue'
import { Alert, Button } from '@idds/vue'
import { RefreshCw } from '@lucide/vue'
import { useMuat } from '@/lib/muat'

interface Baris { id: number; waktu: string; tenant: string; kantor: string; tabel: string; diterima: number; dilewati: number; ditolak: number; skema_versi: number | null }
const emit = defineEmits<{ keluar: [] }>()
const { data, galat, muat } = useMuat<Baris[]>(() => '/admin/riwayat-sinkron', [], () => emit('keluar'))
const waktu = (iso: string) => new Date(iso).toLocaleString('id-ID')
</script>

<template>
  <HalamanPanel judul="Riwayat sinkron" deskripsi="200 pengiriman terakhir dari semua kantor: jumlah data diterima, dilewati (sudah ada), dan ditolak.">
    <template #aksi>
      <Button hierarchy="secondary" :prefix-icon="RefreshCw" @click="muat">Muat ulang</Button>
    </template>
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
  </HalamanPanel>
</template>
