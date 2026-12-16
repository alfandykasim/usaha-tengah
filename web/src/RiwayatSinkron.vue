<script setup lang="ts">
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import TombolEkspor from './TombolEkspor.vue'
import { Alert, Button } from '@idds/vue'
import { RefreshCw } from '@lucide/vue'
import { useMuat } from '@/lib/muat'

interface Baris { id: number; waktu: string; tenant: string; kantor: string; tabel: string; diterima: number; dilewati: number; ditolak: number; skema_versi: number | null }
const emit = defineEmits<{ keluar: [] }>()
const { data, galat, muat } = useMuat<Baris[]>(() => '/admin/riwayat-sinkron', [], () => emit('keluar'))
const waktu = (iso: string) => new Date(iso).toLocaleString('id-ID')
const kolom = [
  { label: 'Waktu', value: (r: Baris) => waktu(r.waktu) },
  { label: 'Tenant · Kantor', value: (r: Baris) => `${r.tenant} · ${r.kantor}` },
  { label: 'Tabel', value: (r: Baris) => r.tabel },
  { label: 'Diterima', value: (r: Baris) => r.diterima },
  { label: 'Dilewati', value: (r: Baris) => r.dilewati },
  { label: 'Ditolak', value: (r: Baris) => r.ditolak },
]
</script>

<template>
  <HalamanPanel judul="Riwayat sinkron" deskripsi="200 pengiriman terakhir dari semua kantor: jumlah data diterima, dilewati (sudah ada), dan ditolak.">
    <template #aksi>
      <TombolEkspor v-if="data" nama="riwayat-sinkron" :kolom="kolom" :baris="data" />
      <Button hierarchy="secondary" :prefix-icon="RefreshCw" @click="muat">Muat ulang</Button>
    </template>
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <KartuData datax="riwayat" :memuat="!data && !galat" :kosong="!!data && !data.length" pesan-kosong="Belum ada pengiriman.">
      <TabelRekaman v-if="data" resource="riwayat-sinkron" label="riwayat sinkron" judul="Pengiriman terakhir" :rows="data" :columns="kolom">
        <template #field="{ row, column, value }">
          <span :class="column === 'Ditolak' && row.ditolak > 0 ? 'font-semibold text-destructive' : ''">{{ value ?? '—' }}</span>
        </template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
