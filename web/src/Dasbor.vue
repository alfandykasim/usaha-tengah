<script setup lang="ts">
import BilahAlat from './components/BilahAlat.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuStat from './components/KartuStat.vue'
import { AlertTriangle, ArrowDownLeft, ArrowUpRight, Receipt, Wallet } from '@lucide/vue'
import { Alert, Badge, Button } from '@idds/vue'
import { computed, ref } from 'vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import { rupiah } from '@/lib/api'
import { useLayout } from '@/lib/layout'
import { filterAwal, kueri, kueriKantor, useMuat } from '@/lib/muat'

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
const dep = [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId]
const ringkasan = useMuat<Ringkasan>(() => `/laporan/ringkasan?${kueri(f.value)}`, dep, () => emit('keluar'))
const barang = useMuat<Penjualan>(() => `/laporan/penjualan?${kueri(f.value, { per: 'barang' })}`, dep, () => emit('keluar'))
const stok = useMuat<Stok>(() => `/laporan/stok${kueriKantor(f.value)}`, dep, () => emit('keluar'))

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
const kolomSinkron = [
  { label: 'Kantor', value: (k: Kantor) => k.nama },
  { label: 'Sinkron terakhir', value: (k: Kantor) => (k.terakhir_sinkron ? new Date(k.terakhir_sinkron).toLocaleString('id-ID') : 'Belum pernah sinkron') },
]
const lowStockColumns = [
  { label: 'Barang', value: (row: Stok['produk'][number]) => row.nama },
  { label: 'Stok', value: (row: Stok['produk'][number]) => row.stok },
  { label: 'Minimum', value: (row: Stok['produk'][number]) => row.min_stok },
]
</script>

<template>
  <HalamanPanel judul="Dasbor" deskripsi="Pantau omzet, transaksi, dan posisi kas pada periode yang dipilih.">
    <BilahAlat><FilterLaporan v-model="f" /></BilahAlat>
    <div v-if="galat" class="flex flex-wrap items-center gap-3">
      <Alert role="alert" variant="critical" :message="galat" class="flex-1" />
      <Button hierarchy="secondary" @click="ulangi">Coba lagi</Button>
    </div>
    <p v-else-if="!ringkasan.data.value" role="status" class="text-sm text-muted-foreground">Memuat ringkasan usaha…</p>

    <section v-if="ringkasan.data.value" class="grid gap-3" :class="desktop ? 'grid-cols-2 gap-4 xl:grid-cols-4' : 'grid-cols-2'" data-testid="ringkasan" aria-label="Ringkasan keuangan">
      <KartuStat v-for="k in kartu" :key="k.label" :label="k.label" :nilai="k.nilai" :ikon="k.ikon" />
    </section>

    <section v-if="periode.length" class="kartu p-5" aria-labelledby="h-tren" data-testid="tren">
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

    <p v-else-if="ringkasan.data.value" class="kartu p-5 text-sm text-muted-foreground">Belum ada data omzet pada periode ini.</p>

    <!-- Desktop: tabel berdampingan. Mobile: daftar kartu dengan label nilai, tanpa geser mendatar. -->
    <div v-if="terlaris.length || menipis.length" class="grid gap-5 lg:grid-cols-2">
      <section v-if="terlaris.length" class="min-w-0" data-testid="terlaris">
        <TabelRekaman resource="dasbor-terlaris" label="barang terlaris" judul="5 barang terlaris" :rows="terlaris" :columns="bestSellerColumns" :row-key="row => `${row.kantor_id}-${row.produk_id}`">
          <template #field="{ row, column, value }">
            {{ value }}
            <span v-if="column === 'Barang' && !f.kantorId && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
          </template>
        </TabelRekaman>
      </section>
      <section v-if="menipis.length" class="min-w-0" data-testid="menipis">
        <TabelRekaman resource="dasbor-stok" label="stok menipis" judul="Stok menipis" :rows="menipis" :columns="lowStockColumns" :row-key="row => `${row.kantor_id}-${row.produk_id}`">
          <template #field="{ row, column, value }">
            <span v-if="column === 'Barang'" class="inline-flex items-center gap-1.5 text-red-700"><AlertTriangle :size="14" aria-hidden="true" />{{ value }}</span>
            <span v-else>{{ value }}</span>
            <span v-if="column === 'Barang' && !f.kantorId && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
          </template>
        </TabelRekaman>
      </section>
    </div>


    <section v-if="ringkasan.data.value?.data_per.length" data-testid="status-kantor">
      <TabelRekaman resource="dasbor-sinkron" label="sinkronisasi kantor" judul="Sinkronisasi kantor" :rows="ringkasan.data.value.data_per" :row-key="(k) => k.kantor_id" :columns="kolomSinkron">
        <template #field="{ column, value }">
          <Badge v-if="column === 'Sinkron terakhir' && value === 'Belum pernah sinkron'" variant="warning" size="sm">{{ value }}</Badge>
          <template v-else>{{ value }}</template>
        </template>
      </TabelRekaman>
    </section>
  </HalamanPanel>
</template>
