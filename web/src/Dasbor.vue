<script setup lang="ts">
import { ArrowDownLeft, ArrowUpRight, Receipt, Wallet } from '@lucide/vue'
import { computed, ref } from 'vue'
import FilterLaporan from './FilterLaporan.vue'
import { rupiah } from '@/lib/api'
import { filterAwal, kueri, useMuat } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string; terakhir_sinkron: string | null }
interface Ringkasan {
  data_per: Kantor[]
  total: { omzet: number; jumlah_transaksi: number; kas_masuk: number; kas_keluar: number }
  periode: { periode: string; omzet: number; jumlah_transaksi: number; kas_masuk: number; kas_keluar: number }[]
}
interface Stok { produk: { kantor_id: string; produk_id: number; nama: string; stok: number; min_stok: number; menipis: boolean }[] }
interface Penjualan { baris: { nama: string; qty: number; omzet: number; laba: number }[] }

const emit = defineEmits<{ keluar: [] }>()
const f = ref(filterAwal())
const dep = [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId]
const ringkasan = useMuat<Ringkasan>(() => `/laporan/ringkasan?${kueri(f.value)}`, dep, () => emit('keluar'))
const barang = useMuat<Penjualan>(() => `/laporan/penjualan?${kueri(f.value, { per: 'barang' })}`, dep, () => emit('keluar'))
const stok = useMuat<Stok>(() => `/laporan/stok${f.value.kantorId ? `?kantor_id=${f.value.kantorId}` : ''}`, dep, () => emit('keluar'))

const galat = computed(() => ringkasan.galat.value || barang.galat.value || stok.galat.value)
const kartu = computed(() => {
  const t = ringkasan.data.value?.total
  return t
    ? [
        { label: 'Omzet', nilai: rupiah(t.omzet), ikon: Wallet },
        { label: 'Transaksi', nilai: String(t.jumlah_transaksi), ikon: Receipt },
        { label: 'Kas masuk', nilai: rupiah(t.kas_masuk), ikon: ArrowDownLeft },
        { label: 'Kas keluar', nilai: rupiah(t.kas_keluar), ikon: ArrowUpRight },
      ]
    : []
})
const periode = computed(() => ringkasan.data.value?.periode ?? [])
const tertinggi = computed(() => Math.max(1, ...periode.value.map((p) => p.omzet)))
const menipis = computed(() => (stok.data.value?.produk ?? []).filter((p) => p.menipis).slice(0, 5))
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header><h1 class="text-2xl font-bold">Dasbor</h1><p class="text-sm text-muted-foreground">Ringkasan usaha Anda dari semua kantor.</p></header>
    <FilterLaporan v-model="f" />
    <p v-if="galat" role="alert" class="text-red-600">{{ galat }}</p>

    <section v-if="ringkasan.data.value" class="grid grid-cols-2 gap-4 xl:grid-cols-4" data-testid="ringkasan">
      <div v-for="k in kartu" :key="k.label" class="kartu flex items-start justify-between p-4">
        <div>
          <div class="text-sm text-muted-foreground">{{ k.label }}</div>
          <div class="mt-1 text-xl font-semibold tabular-nums">{{ k.nilai }}</div>
        </div>
        <span class="rounded-lg bg-accent p-2 text-accent-foreground"><component :is="k.ikon" :size="18" aria-hidden="true" /></span>
      </div>
    </section>

    <section v-if="periode.length" class="kartu p-4" aria-labelledby="h-tren" data-testid="tren">
      <h2 id="h-tren" class="mb-3 font-semibold">Omzet per hari</h2>
      <ul class="flex h-40 items-end gap-1" role="list">
        <li v-for="p in periode" :key="p.periode" class="flex h-full flex-1 flex-col justify-end" :title="`${p.periode}: ${rupiah(p.omzet)}`">
          <div class="rounded-t bg-primary" :style="{ height: `${Math.max(2, (p.omzet / tertinggi) * 100)}%` }"></div>
        </li>
      </ul>
      <div class="mt-1 flex justify-between text-xs text-muted-foreground"><span>{{ periode[0].periode }}</span><span>{{ periode[periode.length - 1].periode }}</span></div>
    </section>

    <div class="grid gap-6 lg:grid-cols-2">
      <section v-if="barang.data.value?.baris.length" class="kartu overflow-x-auto p-4">
        <h2 class="mb-3 font-semibold">5 barang terlaris</h2>
        <table class="w-full text-sm [&_td]:py-1.5 [&_th]:py-1.5 [&_th]:text-muted-foreground">
          <thead><tr class="text-left"><th>Barang</th><th>Qty</th><th>Omzet</th></tr></thead>
          <tbody><tr v-for="b in barang.data.value.baris.slice(0, 5)" :key="b.nama"><td>{{ b.nama }}</td><td>{{ b.qty }}</td><td>{{ rupiah(b.omzet) }}</td></tr></tbody>
        </table>
      </section>
      <section v-if="menipis.length" class="kartu overflow-x-auto p-4" data-testid="menipis">
        <h2 class="mb-3 font-semibold">Stok menipis</h2>
        <table class="w-full text-sm [&_td]:py-1.5 [&_th]:py-1.5 [&_th]:text-muted-foreground">
          <thead><tr class="text-left"><th>Barang</th><th>Stok</th><th>Minimum</th></tr></thead>
          <tbody><tr v-for="p in menipis" :key="`${p.kantor_id}-${p.produk_id}`" class="text-red-600"><td>{{ p.nama }}</td><td>{{ p.stok }}</td><td>{{ p.min_stok }}</td></tr></tbody>
        </table>
      </section>
    </div>

    <p v-if="ringkasan.data.value" class="text-sm text-muted-foreground">
      Data terakhir tersinkron:
      <span v-for="k in ringkasan.data.value.data_per" :key="k.kantor_id" class="mr-3">{{ k.nama }} {{ k.terakhir_sinkron ? new Date(k.terakhir_sinkron).toLocaleString('id-ID') : 'belum pernah' }}</span>
    </p>
  </main>
</template>
