<script setup lang="ts">
import { Alert } from '@idds/vue'
import { ref } from 'vue'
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
const { data, galat } = useMuat<Kas>(() => `/laporan/kas?${kueri(f.value)}`, [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId], () => emit('keluar'))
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
          <table v-else class="w-full text-sm [&_td]:py-1.5 [&_th]:py-1.5 [&_th]:text-muted-foreground">
            <thead><tr class="text-left"><th>Metode</th><th>Masuk</th><th>Keluar</th></tr></thead>
            <tbody><tr v-for="m in data.per_metode" :key="m.metode"><td>{{ m.metode || '—' }}</td><td>{{ rupiah(m.masuk) }}</td><td>{{ rupiah(m.keluar) }}</td></tr></tbody>
          </table>
        </section>
        <section class="kartu overflow-x-auto p-4">
          <h2 class="mb-3 font-semibold">Per hari</h2>
          <p v-if="!data.periode.length" class="text-sm text-muted-foreground">Belum ada data.</p>
          <table v-else class="w-full text-sm [&_td]:py-1.5 [&_th]:py-1.5 [&_th]:text-muted-foreground">
            <thead><tr class="text-left"><th>Tanggal</th><th>Masuk</th><th>Keluar</th></tr></thead>
            <tbody><tr v-for="p in data.periode" :key="p.periode"><td>{{ p.periode }}</td><td>{{ rupiah(p.masuk) }}</td><td>{{ rupiah(p.keluar) }}</td></tr></tbody>
          </table>
        </section>
      </div>
    </template>
  </main>
</template>
