<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { ArrowDownLeft, ArrowUpRight, Receipt, Wallet } from '@lucide/vue'
import { api, rupiah } from '@/lib/api'

interface Kantor { kantor_id: string; nama: string; terakhir_sinkron: string | null }
interface Ringkasan {
  data_per: Kantor[]
  total: { omzet: number; jumlah_transaksi: number; kas_masuk: number; kas_keluar: number }
  periode: { periode: string; omzet: number; jumlah_transaksi: number; kas_masuk: number; kas_keluar: number }[]
}
interface Stok { produk: { kantor_id: string; produk_id: number; nama: string; stok: number; min_stok: number; menipis: boolean }[] }
interface Penjualan { baris: { nama: string; qty: number; omzet: number; laba: number }[] }

const emit = defineEmits<{ keluar: [] }>()
const hariIni = new Date().toISOString().slice(0, 10)
const dari = ref(`${hariIni.slice(0, 8)}01`)
const sampai = ref(hariIni)
const kantorId = ref('')
const kantor = ref<Kantor[]>([])
const ringkasan = ref<Ringkasan>()
const stok = ref<Stok>()
const barang = ref<Penjualan>()
const galat = ref('')

const query = computed(() => {
  const q = new URLSearchParams({ dari: dari.value, sampai: sampai.value })
  if (kantorId.value) q.set('kantor_id', kantorId.value)
  return q
})

async function muat() {
  galat.value = ''
  try {
    const q = query.value
    const s = new URLSearchParams()
    if (kantorId.value) s.set('kantor_id', kantorId.value)
    ;[ringkasan.value, barang.value, stok.value] = await Promise.all([
      api<Ringkasan>(`/laporan/ringkasan?${q}`),
      api<Penjualan>(`/laporan/penjualan?${q}&per=barang`),
      api<Stok>(`/laporan/stok?${s}`),
    ])
  } catch (e) {
    if ((e as { status?: number }).status === 401) return emit('keluar')
    galat.value = (e as Error).message
  }
}

onMounted(async () => {
  try {
    kantor.value = await api<Kantor[]>('/kantor')
  } catch (e) {
    if ((e as { status?: number }).status === 401) return emit('keluar')
  }
  await muat()
})
const kartu = computed(() => {
  const t = ringkasan.value?.total
  return t
    ? [
        { label: 'Omzet', nilai: rupiah(t.omzet), ikon: Wallet },
        { label: 'Transaksi', nilai: String(t.jumlah_transaksi), ikon: Receipt },
        { label: 'Kas masuk', nilai: rupiah(t.kas_masuk), ikon: ArrowDownLeft },
        { label: 'Kas keluar', nilai: rupiah(t.kas_keluar), ikon: ArrowUpRight },
      ]
    : []
})
watch([dari, sampai, kantorId], muat)
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header>
      <div><h1 class="text-2xl font-bold">Laporan</h1><p class="text-sm text-muted-foreground">Ringkasan usaha Anda dari semua kantor.</p></div>
    </header>

    <div class="kartu flex flex-wrap gap-3 p-3">
      <input v-model="dari" type="date" aria-label="Dari" class="isian !w-auto" />
      <input v-model="sampai" type="date" aria-label="Sampai" class="isian !w-auto" />
      <select v-model="kantorId" aria-label="Kantor" class="isian !w-auto">
        <option value="">Semua kantor (gabungan)</option>
        <option v-for="k in kantor" :key="k.kantor_id" :value="k.kantor_id">{{ k.nama }}</option>
      </select>
    </div>

    <p v-if="galat" role="alert" class="text-red-600">{{ galat }}</p>

    <p v-if="ringkasan" class="text-sm text-gray-500">
      Data terakhir tersinkron:
      <span v-for="k in ringkasan.data_per" :key="k.kantor_id" class="mr-3">
        {{ k.nama }} {{ k.terakhir_sinkron ? new Date(k.terakhir_sinkron).toLocaleString('id-ID') : 'belum pernah' }}
      </span>
    </p>

    <section v-if="ringkasan" class="grid grid-cols-2 gap-4 xl:grid-cols-4" data-testid="ringkasan">
      <div v-for="k in kartu" :key="k.label" class="kartu flex items-start justify-between p-4">
        <div>
          <div class="text-sm text-muted-foreground">{{ k.label }}</div>
          <div class="mt-1 text-xl font-semibold tabular-nums">{{ k.nilai }}</div>
        </div>
        <span class="rounded-lg bg-accent p-2 text-accent-foreground"><component :is="k.ikon" :size="18" aria-hidden="true" /></span>
      </div>
    </section>

    <section v-if="ringkasan?.periode.length" class="kartu overflow-x-auto p-4">
      <h2 class="mb-3 font-semibold">Per hari</h2>
      <table class="w-full text-sm [&_td]:py-1.5 [&_th]:py-1.5 [&_th]:text-muted-foreground">
        <thead><tr class="text-left"><th>Tanggal</th><th>Omzet</th><th>Transaksi</th><th>Kas masuk</th><th>Kas keluar</th></tr></thead>
        <tbody>
          <tr v-for="p in ringkasan.periode" :key="p.periode">
            <td>{{ p.periode }}</td><td>{{ rupiah(p.omzet) }}</td><td>{{ p.jumlah_transaksi }}</td><td>{{ rupiah(p.kas_masuk) }}</td><td>{{ rupiah(p.kas_keluar) }}</td>
          </tr>
        </tbody>
      </table>
    </section>

    <section v-if="barang?.baris.length" class="kartu overflow-x-auto p-4">
      <h2 class="mb-3 font-semibold">Barang terlaris</h2>
      <table class="w-full text-sm [&_td]:py-1.5 [&_th]:py-1.5 [&_th]:text-muted-foreground">
        <thead><tr class="text-left"><th>Barang</th><th>Qty</th><th>Omzet</th><th>Laba</th></tr></thead>
        <tbody>
          <tr v-for="b in barang.baris" :key="b.nama"><td>{{ b.nama }}</td><td>{{ b.qty }}</td><td>{{ rupiah(b.omzet) }}</td><td>{{ rupiah(b.laba) }}</td></tr>
        </tbody>
      </table>
    </section>

    <section v-if="stok?.produk.length" class="kartu overflow-x-auto p-4">
      <h2 class="mb-3 font-semibold">Stok</h2>
      <table class="w-full text-sm [&_td]:py-1.5 [&_th]:py-1.5 [&_th]:text-muted-foreground">
        <thead><tr class="text-left"><th>Barang</th><th>Stok</th><th>Minimum</th></tr></thead>
        <tbody>
          <tr v-for="p in stok.produk" :key="`${p.kantor_id}-${p.produk_id}`" :class="p.menipis && 'text-red-600'">
            <td>{{ p.nama }}</td><td>{{ p.stok }}</td><td>{{ p.min_stok }}</td>
          </tr>
        </tbody>
      </table>
    </section>
  </main>
</template>
