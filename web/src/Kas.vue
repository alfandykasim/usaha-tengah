<script setup lang="ts">
import { Alert } from '@idds/vue'
import { ref } from 'vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import { rupiah } from '@/lib/api'
import { filterAwal, kueri, useMuat } from '@/lib/muat'

interface Kas {
  total: { masuk: number; keluar: number; saldo: number }
  per_metode: { metode: string; masuk: number; keluar: number }[]
  periode: { periode: string; masuk: number; keluar: number }[]
}
const emit = defineEmits<{ keluar: [] }>()
const f = ref(filterAwal())
const { data, galat } = useMuat<Kas>(() => `/laporan/kas?${kueri(f.value)}`, [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const amounts = [
  { label: 'Masuk', value: (row: { masuk: number }) => rupiah(row.masuk) },
  { label: 'Keluar', value: (row: { keluar: number }) => rupiah(row.keluar) },
]
const paymentColumns = [{ label: 'Metode', value: (row: Kas['per_metode'][number]) => row.metode || '—' }, ...amounts]
const dailyColumns = [{ label: 'Tanggal', value: (row: Kas['periode'][number]) => row.periode }, ...amounts]
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header><h1 class="text-2xl font-bold">Kas</h1><p class="text-sm text-muted-foreground">Arus kas masuk dan keluar per metode bayar dan per hari.</p></header>
    <FilterLaporan v-model="f" />
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <template v-if="data">
      <section class="grid grid-cols-1 gap-4 sm:grid-cols-3" data-testid="kas-total">
        <div class="kartu p-4"><div class="text-sm text-muted-foreground">Kas masuk</div><div class="mt-1 text-xl font-semibold tabular-nums">{{ rupiah(data.total.masuk) }}</div></div>
        <div class="kartu p-4"><div class="text-sm text-muted-foreground">Kas keluar</div><div class="mt-1 text-xl font-semibold tabular-nums">{{ rupiah(data.total.keluar) }}</div></div>
        <div class="kartu p-4"><div class="text-sm text-muted-foreground">Saldo</div><div class="mt-1 text-xl font-semibold tabular-nums">{{ rupiah(data.total.saldo) }}</div></div>
      </section>
      <div class="grid gap-6 lg:grid-cols-2">
        <section class="kartu overflow-x-auto p-4">
          <h2 class="mb-3 font-semibold">Per metode bayar</h2>
          <p v-if="!data.per_metode.length" class="text-sm text-muted-foreground">Belum ada data.</p>
          <TabelRekaman v-else resource="kas-metode" label="kas per metode bayar" :rows="data.per_metode" :columns="paymentColumns" />
        </section>
        <section class="kartu overflow-x-auto p-4">
          <h2 class="mb-3 font-semibold">Per hari</h2>
          <p v-if="!data.periode.length" class="text-sm text-muted-foreground">Belum ada data.</p>
          <TabelRekaman v-else resource="kas-harian" label="kas per hari" :rows="data.periode" :columns="dailyColumns" />
        </section>
      </div>
    </template>
  </main>
</template>
