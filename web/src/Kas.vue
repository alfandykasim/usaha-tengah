<script setup lang="ts">
import BilahAlat from './components/BilahAlat.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import KartuStat from './components/KartuStat.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { rupiah } from '@/lib/api'
import { kueri, useMuat } from '@/lib/muat'
import { useFilterUrl } from '@/lib/rute'

interface Kas {
  total: { masuk: number; keluar: number; saldo: number }
  per_metode: { metode: string; masuk: number; keluar: number }[]
  periode: { periode: string; masuk: number; keluar: number }[]
}
const emit = defineEmits<{ keluar: [] }>()
const f = useFilterUrl()
const { data, galat } = useMuat<Kas>(() => `/laporan/kas?${kueri(f.value)}`, [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const amounts = [
  { label: 'Masuk', value: (row: { masuk: number }) => rupiah(row.masuk) },
  { label: 'Keluar', value: (row: { keluar: number }) => rupiah(row.keluar) },
]
const paymentColumns = [{ label: 'Metode', value: (row: Kas['per_metode'][number]) => row.metode || '—' }, ...amounts]
const dailyColumns = [{ label: 'Tanggal', value: (row: Kas['periode'][number]) => row.periode }, ...amounts]
</script>

<template>
  <HalamanPanel judul="Kas" deskripsi="Arus kas masuk dan keluar per metode bayar dan per hari." :galat="galat">
    <template #alat>
      <BilahAlat>
        <FilterLaporan v-model="f" />
        <template #ekspor><TombolEkspor v-if="data" nama="kas-harian" :kolom="dailyColumns" :baris="data.periode" /></template>
      </BilahAlat>
    </template>
    <template v-if="data">
      <section class="grid grid-cols-1 gap-4 sm:grid-cols-3" data-testid="kas-total">
        <KartuStat label="Kas masuk" :nilai="rupiah(data.total.masuk)" />
        <KartuStat label="Kas keluar" :nilai="rupiah(data.total.keluar)" />
        <KartuStat label="Saldo" :nilai="rupiah(data.total.saldo)" :bahaya="data.total.saldo < 0" />
      </section>
      <div class="grid gap-6 lg:grid-cols-2">
        <KartuData judul="Per metode bayar" :kosong="!data.per_metode.length" pesan-kosong="Belum ada data.">
          <TabelRekaman resource="kas-metode" label="kas per metode bayar" :rows="data.per_metode" :columns="paymentColumns" />
        </KartuData>
        <KartuData judul="Per hari" :kosong="!data.periode.length" pesan-kosong="Belum ada data.">
          <TabelRekaman resource="kas-harian" label="kas per hari" :rows="data.periode" :columns="dailyColumns" />
        </KartuData>
      </div>
    </template>
  </HalamanPanel>
</template>
