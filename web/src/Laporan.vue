<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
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

async function keluar() {
  await api('/auth/logout', { method: 'POST' }).catch(() => {})
  emit('keluar')
}

onMounted(async () => {
  try {
    kantor.value = await api<Kantor[]>('/kantor')
  } catch (e) {
    if ((e as { status?: number }).status === 401) return emit('keluar')
  }
  await muat()
})
watch([dari, sampai, kantorId], muat)
</script>

<template>
  <main class="mx-auto flex max-w-4xl flex-col gap-6 px-4 py-6">
    <header class="flex items-center justify-between">
      <h1 class="text-2xl font-semibold">Laporan</h1>
      <Button variant="outline" @click="keluar">Keluar</Button>
    </header>

    <div class="flex flex-wrap gap-3">
      <input v-model="dari" type="date" aria-label="Dari" class="rounded border px-2 py-1" />
      <input v-model="sampai" type="date" aria-label="Sampai" class="rounded border px-2 py-1" />
      <select v-model="kantorId" aria-label="Kantor" class="rounded border px-2 py-1">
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

    <section v-if="ringkasan" class="grid grid-cols-2 gap-3 md:grid-cols-4" data-testid="ringkasan">
      <div class="rounded border p-3"><div class="text-sm">Omzet</div><div class="text-lg font-semibold">{{ rupiah(ringkasan.total.omzet) }}</div></div>
      <div class="rounded border p-3"><div class="text-sm">Transaksi</div><div class="text-lg font-semibold">{{ ringkasan.total.jumlah_transaksi }}</div></div>
      <div class="rounded border p-3"><div class="text-sm">Kas masuk</div><div class="text-lg font-semibold">{{ rupiah(ringkasan.total.kas_masuk) }}</div></div>
      <div class="rounded border p-3"><div class="text-sm">Kas keluar</div><div class="text-lg font-semibold">{{ rupiah(ringkasan.total.kas_keluar) }}</div></div>
    </section>

    <section v-if="ringkasan?.periode.length">
      <h2 class="mb-2 font-semibold">Per hari</h2>
      <table class="w-full text-sm">
        <thead><tr class="text-left"><th>Tanggal</th><th>Omzet</th><th>Transaksi</th><th>Kas masuk</th><th>Kas keluar</th></tr></thead>
        <tbody>
          <tr v-for="p in ringkasan.periode" :key="p.periode">
            <td>{{ p.periode }}</td><td>{{ rupiah(p.omzet) }}</td><td>{{ p.jumlah_transaksi }}</td><td>{{ rupiah(p.kas_masuk) }}</td><td>{{ rupiah(p.kas_keluar) }}</td>
          </tr>
        </tbody>
      </table>
    </section>

    <section v-if="barang?.baris.length">
      <h2 class="mb-2 font-semibold">Barang terlaris</h2>
      <table class="w-full text-sm">
        <thead><tr class="text-left"><th>Barang</th><th>Qty</th><th>Omzet</th><th>Laba</th></tr></thead>
        <tbody>
          <tr v-for="b in barang.baris" :key="b.nama"><td>{{ b.nama }}</td><td>{{ b.qty }}</td><td>{{ rupiah(b.omzet) }}</td><td>{{ rupiah(b.laba) }}</td></tr>
        </tbody>
      </table>
    </section>

    <section v-if="stok?.produk.length">
      <h2 class="mb-2 font-semibold">Stok</h2>
      <table class="w-full text-sm">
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
