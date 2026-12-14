<script setup lang="ts">
import { Badge } from '@idds/vue'
import { computed, ref } from 'vue'
import Bidang from './Bidang.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { kueriKantor, useMuat } from '@/lib/muat'
import { useFilterUrl, useParam } from '@/lib/rute'

interface Produk { kantor_id: string; produk_id: number; nama: string; kategori: string; stok: number; min_stok: number; menipis: boolean }
interface Stok { produk: Produk[] }
const emit = defineEmits<{ keluar: [] }>()
const f = useFilterUrl()
const kantor = ref(new Map<string, string>())
const cari = useParam('cari')
const menipis = useParam('menipis')
const { data, galat, muat } = useMuat<Stok>(() => `/laporan/stok${kueriKantor(f.value)}`, [() => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const tampil = computed(() => (data.value?.produk ?? []).filter((p) => (!menipis.value || p.menipis) && p.nama.toLowerCase().includes(cari.value.trim().toLowerCase())))
const hanyaMenipis = computed({ get: () => menipis.value === '1', set: (v) => (menipis.value = v ? '1' : '') })
const columns = [
  { label: 'Barang', value: (row: Produk) => row.nama },
  { label: 'Kategori', value: (row: Produk) => row.kategori },
  { label: 'Stok', value: (row: Produk) => row.stok },
  { label: 'Minimum', value: (row: Produk) => row.min_stok },
]
</script>

<template>
  <HalamanPanel judul="Stok" deskripsi="Stok terakhir yang sudah tersinkron." :galat="galat">
    <template #aksi><TombolEkspor v-if="data" nama="stok" :kolom="columns" :baris="tampil" /></template>
    <template #alat>
      <FilterLaporan v-model="f" :muat="muat" tanpa-tanggal :chip="hanyaMenipis ? [{ kunci: 'menipis', label: 'Hanya yang menipis' }] : []" @hapus="hanyaMenipis = false" @bersihkan="hanyaMenipis = false" @kantor="kantor = new Map($event.map((k) => [k.kantor_id, k.nama]))">
        <template #cari><Bidang label="Cari barang" class="min-w-0 flex-1"><input v-model="cari" type="search" placeholder="Nama barang" aria-label="Cari barang" class="isian" /></Bidang></template>
        <label class="flex min-h-11 items-center gap-2 text-sm"><input v-model="hanyaMenipis" type="checkbox" /> Hanya yang menipis</label>
      </FilterLaporan>
    </template>
    <KartuData datax="tabel-stok" :memuat="!data && !galat" :kosong="!!data && !tampil.length" pesan-kosong="Tidak ada barang yang cocok.">
      <TabelRekaman v-if="data" resource="stok" label="stok" judul="Stok barang" :rows="tampil" :columns="columns" :row-key="(row) => `${row.kantor_id}-${row.produk_id}`">
        <template #field="{ row, column, value }">
          {{ value ?? '—' }}
          <span v-if="column === 'Barang' && !f.kantorId && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
          <Badge v-if="column === 'Stok' && row.menipis" variant="warning" size="sm" class="ml-1">Menipis</Badge>
        </template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
