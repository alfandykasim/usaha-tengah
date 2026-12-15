<script setup lang="ts">
import { Badge } from '@idds/vue'
import { computed, ref } from 'vue'
import Bidang from './Bidang.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { rupiah } from '@/lib/api'
import { kueriKantor, useMuat } from '@/lib/muat'
import { useFilterUrl, useParam } from '@/lib/rute'

interface Produk { kantor_id: string; produk_id: string; nama: string; sku: string; barcode: string; kategori: string; satuan: string; harga: number; modal: number; stok: number | null; min_stok: number; melacak_stok: boolean; menipis: boolean }
const emit = defineEmits<{ keluar: [] }>()
const f = useFilterUrl()
const kantor = ref(new Map<string, string>())
const cari = useParam('cari')
const { data, galat, muat } = useMuat<{ produk: Produk[] }>(() => `/laporan/produk${kueriKantor(f.value)}`, [() => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const tampil = computed(() => {
  const q = cari.value.trim().toLowerCase()
  return (data.value?.produk ?? []).filter((p) => !q || [p.nama, p.sku, p.barcode, p.kategori].some((x) => x.toLowerCase().includes(q)))
})
const columns = [
  { label: 'Barang', value: (r: Produk) => r.nama },
  { label: 'SKU', value: (r: Produk) => r.sku },
  { label: 'Kategori', value: (r: Produk) => r.kategori },
  { label: 'Satuan', value: (r: Produk) => r.satuan },
  { label: 'Harga jual', value: (r: Produk) => r.harga },
  { label: 'Harga modal', value: (r: Produk) => r.modal },
  { label: 'Stok', value: (r: Produk) => (r.stok ?? 'Tanpa stok') },
]
</script>

<template>
  <HalamanPanel judul="Produk" deskripsi="Daftar barang dari aplikasi UsahaKu. Hanya untuk dilihat; ubah data lewat aplikasi." :galat="galat">
    <template #aksi><TombolEkspor v-if="data" nama="produk" :kolom="columns" :baris="tampil" /></template>
    <template #alat>
      <FilterLaporan v-model="f" :muat="muat" tanpa-tanggal @kantor="kantor = new Map($event.map((k) => [k.kantor_id, k.nama]))">
        <template #cari><Bidang label="Cari barang" class="min-w-0 flex-1"><input v-model="cari" type="search" placeholder="Nama, SKU, barcode, kategori" aria-label="Cari barang" class="isian" /></Bidang></template>
      </FilterLaporan>
    </template>
    <KartuData datax="tabel-produk" :memuat="!data && !galat" :kosong="!!data && !tampil.length" pesan-kosong="Tidak ada barang yang cocok.">
      <TabelRekaman v-if="data" resource="produk" label="produk" judul="Daftar produk" :rows="tampil" :columns="columns" :row-key="(r) => `${r.kantor_id}-${r.produk_id}`">
        <template #field="{ row, column, value }">
          <template v-if="column === 'Harga jual' || column === 'Harga modal'">{{ rupiah(Number(value)) }}</template>
          <template v-else>{{ value || '—' }}</template>
          <span v-if="column === 'Barang' && !f.kantorId && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
          <Badge v-if="column === 'Stok' && row.menipis" variant="warning" size="sm" class="ml-1">Menipis</Badge>
        </template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
