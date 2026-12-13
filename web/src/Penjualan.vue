<script setup lang="ts">
import { Alert } from '@idds/vue'
import { computed, ref } from 'vue'
import FilterLaporan from './FilterLaporan.vue'
import { rupiah } from '@/lib/api'
import { filterAwal, kueri, useMuat } from '@/lib/muat'

type Per = 'hari' | 'barang' | 'kantor'
interface Baris { kantor_id?: string; periode?: string; nama?: string; qty?: number; omzet?: number; laba?: number; penjualan?: number; retur?: number; jumlah_transaksi?: number }
const emit = defineEmits<{ keluar: [] }>()
const f = ref(filterAwal())
const per = ref<Per>('hari')
const kantor = ref(new Map<string, string>())
const { data, galat } = useMuat<{ baris: Baris[] }>(
  () => `/laporan/penjualan?${kueri(f.value, { per: per.value })}`,
  [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId, per],
  () => emit('keluar'),
)
const kolom = computed(() =>
  per.value === 'barang'
    ? [['Barang', (b: Baris) => b.nama], ['Jumlah', (b: Baris) => b.qty], ['Omzet', (b: Baris) => rupiah(b.omzet ?? 0)], ['Laba', (b: Baris) => rupiah(b.laba ?? 0)]]
    : [[per.value === 'hari' ? 'Tanggal' : 'Kantor', (b: Baris) => b.periode ?? b.nama], ['Penjualan', (b: Baris) => rupiah(b.penjualan ?? 0)], ['Retur', (b: Baris) => rupiah(b.retur ?? 0)], ['Transaksi', (b: Baris) => b.jumlah_transaksi]],
)
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header><h1 class="text-2xl font-bold">Penjualan</h1><p class="text-sm text-muted-foreground">Penjualan kasir per hari, barang, atau kantor.</p></header>
    <div class="flex flex-wrap gap-3">
      <FilterLaporan v-model="f" @kantor="kantor = new Map($event.map((k) => [k.kantor_id, k.nama]))" />
      <select v-model="per" aria-label="Tampilkan per" class="isian !w-auto self-start">
        <option value="hari">Per hari</option><option value="barang">Per barang</option><option value="kantor">Per kantor</option>
      </select>
    </div>
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <section class="kartu overflow-x-auto p-4" data-testid="tabel-penjualan">
      <p v-if="data && !data.baris.length" class="text-sm text-muted-foreground">Belum ada penjualan pada rentang ini.</p>
      <table v-else-if="data" class="w-full text-sm [&_td]:py-1.5 [&_th]:py-1.5 [&_th]:text-muted-foreground">
        <thead><tr class="text-left"><th v-for="[k] in kolom" :key="String(k)">{{ k }}</th></tr></thead>
        <tbody><tr v-for="(b, i) in data.baris" :key="i"><td v-for="[k, ambil] in kolom" :key="String(k)">{{ (ambil as (b: Baris) => unknown)(b) }}<span v-if="k === 'Barang' && !f.kantorId && b.kantor_id && kantor.has(b.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(b.kantor_id) }}</span></td></tr></tbody>
      </table>
    </section>
  </main>
</template>
