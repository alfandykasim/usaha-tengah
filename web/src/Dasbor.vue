<script setup lang="ts">
import { AlertTriangle, ArrowDownLeft, ArrowUpRight, Receipt, Wallet } from '@lucide/vue'
import { Alert, Badge, Button } from '@idds/vue'
import { computed, ref } from 'vue'
import DaftarRekaman from './components/DaftarRekaman.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import { rupiah } from '@/lib/api'
import { useLayout } from '@/lib/layout'
import { filterAwal, kueri, useMuat } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string; terakhir_sinkron: string | null }
interface Ringkasan {
  data_per: Kantor[]
  total: { omzet: number; jumlah_transaksi: number; kas_masuk: number; kas_keluar: number }
  periode: { periode: string; omzet: number; jumlah_transaksi: number; kas_masuk: number; kas_keluar: number }[]
}
interface Stok { produk: { kantor_id: string; produk_id: number; nama: string; stok: number; min_stok: number; menipis: boolean }[] }
interface Penjualan { baris: { kantor_id: string; produk_id: string; nama: string; qty: number; omzet: number; laba: number }[] }

const emit = defineEmits<{ keluar: [] }>()
const { desktop } = useLayout()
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
const hari = (p: string) => new Date(`${p}T00:00`).toLocaleDateString('id-ID', { day: 'numeric', month: 'short' })
const puncak = computed(() => periode.value.find((p) => p.omzet === tertinggi.value))
const ulangi = () => Promise.all([ringkasan.muat(), barang.muat(), stok.muat()])
const kantor = computed(() => new Map(ringkasan.data.value?.data_per.map((item) => [item.kantor_id, item.nama])))
const terlaris = computed(() => (barang.data.value?.baris ?? []).slice(0, 5))
const menipis = computed(() => (stok.data.value?.produk ?? []).filter((p) => p.menipis).slice(0, 5))
const bestSellerColumns = [
  { label: 'Barang', value: (row: Penjualan['baris'][number]) => row.nama },
  { label: 'Jumlah', value: (row: Penjualan['baris'][number]) => row.qty },
  { label: 'Omzet', value: (row: Penjualan['baris'][number]) => rupiah(row.omzet) },
]
const lowStockColumns = [
  { label: 'Barang', value: (row: Stok['produk'][number]) => row.nama },
  { label: 'Stok', value: (row: Stok['produk'][number]) => row.stok },
  { label: 'Minimum', value: (row: Stok['produk'][number]) => row.min_stok },
]
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header><h1 class="text-2xl font-bold">Dasbor</h1><p class="text-sm text-muted-foreground">Pantau omzet, transaksi, dan posisi kas pada periode yang dipilih.</p></header>
    <FilterLaporan v-model="f" />
    <div v-if="galat" class="flex flex-wrap items-center gap-3">
      <Alert role="alert" variant="critical" :message="galat" class="flex-1" />
      <Button hierarchy="secondary" :class="!desktop && 'min-h-11'" @click="ulangi">Coba lagi</Button>
    </div>
    <p v-else-if="!ringkasan.data.value" role="status" class="text-sm text-muted-foreground">Memuat ringkasan usaha…</p>

    <section v-if="ringkasan.data.value" class="grid gap-3" :class="desktop ? 'grid-cols-2 gap-4 xl:grid-cols-4' : 'grid-cols-2'" data-testid="ringkasan" aria-label="Ringkasan keuangan">
      <div v-for="k in kartu" :key="k.label" class="kartu min-w-0" :class="desktop ? 'p-5' : 'p-3'">
        <div class="flex items-center gap-2">
          <span class="rounded-lg bg-accent p-2 text-accent-foreground"><component :is="k.ikon" :size="16" aria-hidden="true" /></span>
          <span class="text-sm font-medium text-muted-foreground">{{ k.label }}</span>
        </div>
        <p class="mt-3 wrap-anywhere font-bold tracking-tight tabular-nums" :class="desktop ? 'text-2xl' : 'text-lg'">{{ k.nilai }}</p>
      </div>
    </section>

    <section v-if="periode.length" class="kartu p-4 sm:p-6" aria-labelledby="h-tren" data-testid="tren">
      <div class="mb-5 flex flex-wrap items-baseline justify-between gap-2">
        <h2 id="h-tren" class="text-lg font-semibold">Omzet per hari</h2>
        <p v-if="puncak" class="text-sm text-muted-foreground">Tertinggi <strong class="text-foreground tabular-nums">{{ rupiah(puncak.omzet) }}</strong> pada {{ hari(puncak.periode) }}</p>
      </div>
      <div class="overflow-x-auto pb-1">
        <ul class="flex min-w-full gap-1" role="list">
          <li v-for="p in periode" :key="p.periode" class="flex min-w-7 flex-1 flex-col text-center" :title="`${hari(p.periode)}: ${rupiah(p.omzet)}`">
            <span class="sr-only">{{ hari(p.periode) }}: {{ rupiah(p.omzet) }}</span>
            <div class="flex h-36 items-end justify-center border-b bg-muted/60 px-1 sm:h-48" aria-hidden="true">
              <div class="w-full max-w-9 rounded-t bg-primary" :style="{ height: `${Math.max(0, (p.omzet / tertinggi) * 100)}%` }"></div>
            </div>
            <span class="pt-1 text-xs text-muted-foreground" aria-hidden="true">{{ p.periode.slice(8) }}</span>
          </li>
        </ul>
      </div>
    </section>

    <p v-else-if="ringkasan.data.value" class="kartu p-4 text-sm text-muted-foreground">Belum ada data omzet pada periode ini.</p>

    <!-- Desktop: tabel berdampingan. Mobile: daftar kartu dengan label nilai, tanpa geser mendatar. -->
    <div v-if="desktop && (terlaris.length || menipis.length)" class="grid grid-cols-2 gap-5">
      <section v-if="terlaris.length" class="kartu overflow-x-auto p-4">
        <h2 class="mb-3 font-semibold">5 barang terlaris</h2>
        <TabelRekaman resource="dasbor-terlaris" label="barang terlaris" :rows="terlaris" :columns="bestSellerColumns" :row-key="row => `${row.kantor_id}-${row.produk_id}`">
          <template #field="{ row, column, value }">
            {{ value }}
            <span v-if="column === 'Barang' && !f.kantorId && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
          </template>
        </TabelRekaman>
      </section>
      <section v-if="menipis.length" class="kartu overflow-x-auto p-4" data-testid="menipis">
        <h2 class="mb-1 font-semibold">Stok menipis</h2>
        <p class="mb-3 text-xs text-muted-foreground">Stok sudah di bawah batas minimum, saatnya isi ulang.</p>
        <TabelRekaman resource="dasbor-stok" label="stok menipis" :rows="menipis" :columns="lowStockColumns" :row-key="row => `${row.kantor_id}-${row.produk_id}`">
          <template #field="{ row, column, value }">
            <span v-if="column === 'Barang'" class="inline-flex items-center gap-1.5 text-red-700"><AlertTriangle :size="14" aria-hidden="true" />{{ value }}</span>
            <span v-else>{{ value }}</span>
            <span v-if="column === 'Barang' && !f.kantorId && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
          </template>
        </TabelRekaman>
      </section>
    </div>

    <template v-else-if="!desktop">
      <section v-if="terlaris.length" aria-labelledby="h-terlaris-m" data-testid="terlaris">
        <h2 id="h-terlaris-m" class="mb-2 font-semibold">5 barang terlaris</h2>
        <ul class="flex flex-col gap-2">
          <li v-for="b in terlaris" :key="`${b.kantor_id}-${b.produk_id}`" class="kartu p-3">
            <p class="wrap-anywhere font-medium">{{ b.nama }}</p>
            <p v-if="!f.kantorId && kantor.has(b.kantor_id)" class="text-xs text-muted-foreground">{{ kantor.get(b.kantor_id) }}</p>
            <dl class="mt-2 grid grid-cols-2 gap-2 text-sm">
              <div><dt class="text-muted-foreground">Terjual</dt><dd class="tabular-nums">{{ b.qty }}</dd></div>
              <div><dt class="text-muted-foreground">Omzet</dt><dd class="tabular-nums">{{ rupiah(b.omzet) }}</dd></div>
            </dl>
          </li>
        </ul>
      </section>
      <section v-if="menipis.length" aria-labelledby="h-menipis-m" data-testid="menipis">
        <h2 id="h-menipis-m" class="font-semibold">Stok menipis</h2>
        <p class="mb-2 text-xs text-muted-foreground">Stok sudah di bawah batas minimum, saatnya isi ulang.</p>
        <ul class="flex flex-col gap-2">
          <li v-for="p in menipis" :key="`${p.kantor_id}-${p.produk_id}`" class="kartu p-3">
            <p class="flex items-center gap-1.5 font-medium text-red-700"><AlertTriangle :size="14" aria-hidden="true" /><span class="wrap-anywhere">{{ p.nama }}</span></p>
            <p v-if="!f.kantorId && kantor.has(p.kantor_id)" class="text-xs text-muted-foreground">{{ kantor.get(p.kantor_id) }}</p>
            <dl class="mt-2 grid grid-cols-2 gap-2 text-sm">
              <div><dt class="text-muted-foreground">Stok</dt><dd class="font-medium text-red-700 tabular-nums">{{ p.stok }}</dd></div>
              <div><dt class="text-muted-foreground">Minimum</dt><dd class="tabular-nums">{{ p.min_stok }}</dd></div>
            </dl>
          </li>
        </ul>
      </section>
    </template>

    <section v-if="ringkasan.data.value?.data_per.length" class="kartu p-4 sm:p-5" aria-labelledby="h-sinkron" data-testid="status-kantor">
      <h2 id="h-sinkron" class="mb-2 font-semibold">Sinkronisasi kantor</h2>
      <DaftarRekaman resource="dasbor-sinkron" label="sinkronisasi kantor">
        <li v-for="k in ringkasan.data.value.data_per" :key="k.kantor_id" class="flex flex-wrap items-center justify-between gap-2 py-2 text-sm">
          <span class="wrap-anywhere">{{ k.nama }}</span>
          <Badge v-if="!k.terakhir_sinkron" variant="warning" size="sm">Belum pernah sinkron</Badge>
          <span v-else class="text-muted-foreground"><span :class="desktop && 'sr-only'">Sinkron terakhir </span><time :datetime="k.terakhir_sinkron">{{ new Date(k.terakhir_sinkron).toLocaleString('id-ID') }}</time></span>
        </li>
      </DaftarRekaman>
    </section>
  </main>
</template>
