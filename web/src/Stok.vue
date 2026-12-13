<script setup lang="ts">
import { Alert, Badge } from '@idds/vue'
import { computed, ref } from 'vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import { filterAwal, kueriKantor, useMuat } from '@/lib/muat'

interface Produk { kantor_id: string; produk_id: number; nama: string; kategori: string; stok: number; min_stok: number; menipis: boolean }
interface Stok { produk: Produk[] }
const emit = defineEmits<{ keluar: [] }>()
const f = ref(filterAwal())
const kantor = ref(new Map<string, string>())
const cari = ref('')
const hanyaMenipis = ref(false)
const { data, galat } = useMuat<Stok>(() => `/laporan/stok${kueriKantor(f.value)}`, [() => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const tampil = computed(() => (data.value?.produk ?? []).filter((p) => (!hanyaMenipis.value || p.menipis) && p.nama.toLowerCase().includes(cari.value.trim().toLowerCase())))
const columns = [
  { label: 'Barang', value: (row: Produk) => row.nama },
  { label: 'Kategori', value: (row: Produk) => row.kategori },
  { label: 'Stok', value: (row: Produk) => row.stok },
  { label: 'Minimum', value: (row: Produk) => row.min_stok },
]
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header><h1 class="text-2xl font-bold">Stok</h1><p class="text-sm text-muted-foreground">Stok terakhir yang sudah tersinkron.</p></header>
    <div class="flex flex-wrap gap-3">
      <FilterLaporan v-model="f" tanpa-tanggal @kantor="kantor = new Map($event.map((k) => [k.kantor_id, k.nama]))" />
      <div class="kartu flex flex-wrap items-center gap-3 p-3">
        <input v-model="cari" type="search" placeholder="Cari barang" aria-label="Cari barang" class="isian !w-auto" />
        <label class="flex items-center gap-2 text-sm"><input v-model="hanyaMenipis" type="checkbox" /> Hanya yang menipis</label>
      </div>
    </div>
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <section class="kartu overflow-x-auto p-4" data-testid="tabel-stok">
      <p v-if="data && !tampil.length" class="text-sm text-muted-foreground">Tidak ada barang yang cocok.</p>
      <TabelRekaman v-else-if="data" resource="stok" label="stok" :rows="tampil" :columns="columns" :row-key="(row) => `${row.kantor_id}-${row.produk_id}`">
        <template #field="{ row, column, value }">
          {{ value ?? '—' }}
          <span v-if="column === 'Barang' && !f.kantorId && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
          <Badge v-if="column === 'Stok' && row.menipis" variant="warning" size="sm" class="ml-1">Menipis</Badge>
        </template>
      </TabelRekaman>
    </section>
  </main>
</template>
