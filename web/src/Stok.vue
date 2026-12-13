<script setup lang="ts">
import { Alert, Badge } from '@idds/vue'
import { computed, ref } from 'vue'
import FilterLaporan from './FilterLaporan.vue'
import { filterAwal, useMuat } from '@/lib/muat'

interface Stok { produk: { kantor_id: string; produk_id: number; nama: string; kategori: string; stok: number; min_stok: number; menipis: boolean }[] }
const emit = defineEmits<{ keluar: [] }>()
const f = ref(filterAwal())
const kantor = ref(new Map<string, string>())
const cari = ref('')
const hanyaMenipis = ref(false)
const { data, galat } = useMuat<Stok>(() => `/laporan/stok${f.value.kantorId ? `?kantor_id=${f.value.kantorId}` : ''}`, [() => f.value.kantorId], () => emit('keluar'))
const tampil = computed(() => (data.value?.produk ?? []).filter((p) => (!hanyaMenipis.value || p.menipis) && p.nama.toLowerCase().includes(cari.value.trim().toLowerCase())))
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
      <table v-else-if="data" class="w-full text-sm [&_td]:py-1.5 [&_th]:py-1.5 [&_th]:text-muted-foreground">
        <thead><tr class="text-left"><th>Barang</th><th>Kategori</th><th>Stok</th><th>Minimum</th></tr></thead>
        <tbody>
          <tr v-for="p in tampil" :key="`${p.kantor_id}-${p.produk_id}`"><td><span class="font-medium">{{ p.nama }}</span><span v-if="!f.kantorId && kantor.has(p.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(p.kantor_id) }}</span></td><td>{{ p.kategori }}</td><td><span class="tabular-nums">{{ p.stok }}</span><Badge v-if="p.menipis" variant="warning" size="sm" class="block w-fit">Menipis</Badge></td><td class="tabular-nums">{{ p.min_stok }}</td></tr>
        </tbody>
      </table>
    </section>
  </main>
</template>
