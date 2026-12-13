<script setup lang="ts">
import { Alert } from '@idds/vue'
import { computed, ref } from 'vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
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
  [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId, per],
  () => emit('keluar'),
)
type Column = { label: string; value: (row: Baris) => string | number | undefined }
const kolom = computed<Column[]>(() =>
  per.value === 'barang'
    ? [
        { label: 'Barang', value: (row) => row.nama },
        { label: 'Jumlah', value: (row) => row.qty },
        { label: 'Omzet', value: (row) => rupiah(row.omzet ?? 0) },
        { label: 'Laba', value: (row) => rupiah(row.laba ?? 0) },
      ]
    : [
        { label: per.value === 'hari' ? 'Tanggal' : 'Kantor', value: (row) => row.periode ?? row.nama },
        { label: 'Penjualan', value: (row) => rupiah(row.penjualan ?? 0) },
        { label: 'Retur', value: (row) => rupiah(row.retur ?? 0) },
        { label: 'Transaksi', value: (row) => row.jumlah_transaksi },
      ],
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
    <TombolEkspor v-if="data" :nama="`penjualan-${per}`" :kolom="kolom" :baris="data.baris" />
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <section class="kartu overflow-x-auto p-4" data-testid="tabel-penjualan">
      <p v-if="data && !data.baris.length" class="text-sm text-muted-foreground">Belum ada penjualan pada rentang ini.</p>
      <TabelRekaman v-else-if="data" resource="penjualan" label="penjualan" :rows="data.baris" :columns="kolom">
        <template #field="{ row, column, value }">
          {{ value ?? '—' }}
          <span v-if="column === 'Barang' && !f.kantorId && row.kantor_id && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
        </template>
      </TabelRekaman>
    </section>
  </main>
</template>
