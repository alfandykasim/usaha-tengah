<script setup lang="ts">
import { computed, ref } from 'vue'
import Bidang from './Bidang.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import KartuStat from './components/KartuStat.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { rupiah } from '@/lib/api'
import { kueriKantor, useMuat } from '@/lib/muat'
import { useFilterUrl, useParam } from '@/lib/rute'

interface Karyawan { kantor_id: string; user_id: string; nama: string; berjadwal: boolean; wajib: number; hadir: number; terlambat: number; tidak_hadir: number; ada_slip: boolean; gaji_pokok: number; komisi: number; bonus: number; potongan: number; total_gaji: number; dibayar: boolean }
interface Hasil { bulan: string; karyawan: Karyawan[]; total_gaji: number; sudah_dibayar: number }
const emit = defineEmits<{ keluar: [] }>()
const f = useFilterUrl()
const kantor = ref(new Map<string, string>())
const bulan = useParam('bulan')
const { data, galat, muat } = useMuat<{ absensi_gaji: Hasil }>(
  () => `/laporan/absensi-gaji${kueriKantor(f.value)}${bulan.value ? `${kueriKantor(f.value) ? '&' : '?'}bulan=${bulan.value}` : ''}`,
  [() => f.value.kantorId, () => f.value.tenantId, () => bulan.value],
  () => emit('keluar'),
)
const hasil = computed(() => data.value?.absensi_gaji)
const baris = computed(() => hasil.value?.karyawan ?? [])
// Tanpa jadwal kerja, hari wajib tidak diketahui: tampil "—", bukan 0.
const hari = (r: Karyawan, n: number) => (r.berjadwal ? n : '—')
const columns = [
  { label: 'Karyawan', value: (r: Karyawan) => r.nama },
  { label: 'Hari wajib', value: (r: Karyawan) => hari(r, r.wajib) },
  { label: 'Hadir', value: (r: Karyawan) => r.hadir },
  { label: 'Terlambat', value: (r: Karyawan) => hari(r, r.terlambat) },
  { label: 'Tidak hadir', value: (r: Karyawan) => hari(r, r.tidak_hadir) },
  { label: 'Gaji pokok', value: (r: Karyawan) => (r.ada_slip ? r.gaji_pokok : '—') },
  { label: 'Komisi', value: (r: Karyawan) => (r.ada_slip ? r.komisi : '—') },
  { label: 'Bonus', value: (r: Karyawan) => (r.ada_slip ? r.bonus : '—') },
  { label: 'Potongan', value: (r: Karyawan) => (r.ada_slip ? r.potongan : '—') },
  { label: 'Total gaji', value: (r: Karyawan) => (r.ada_slip ? r.total_gaji : '—') },
  { label: 'Status gaji', value: (r: Karyawan) => (!r.ada_slip ? 'Belum ada slip' : r.dibayar ? 'Dibayar' : 'Belum dibayar') },
]
const uang = new Set(['Gaji pokok', 'Komisi', 'Bonus', 'Potongan', 'Total gaji'])
</script>

<template>
  <HalamanPanel judul="Absensi dan gaji" deskripsi="Kehadiran dan slip gaji tiap karyawan per bulan dari aplikasi UsahaKu. Hari wajib mengikuti jadwal kerja dan hari libur; bulan berjalan dihitung sampai kemarin. Hanya untuk dilihat." :galat="galat">
    <template #aksi><TombolEkspor v-if="data" :nama="`absensi-gaji-${hasil?.bulan}`" :kolom="columns" :baris="baris" /></template>
    <template #alat>
      <FilterLaporan v-model="f" :muat="muat" tanpa-tanggal @kantor="kantor = new Map($event.map((k) => [k.kantor_id, k.nama]))">
        <template #cari>
          <Bidang label="Bulan" class="min-w-0 sm:max-w-xs"><input v-model="bulan" type="month" aria-label="Bulan" data-testid="pilih-bulan" class="isian" /></Bidang>
        </template>
      </FilterLaporan>
    </template>
    <div v-if="hasil" class="grid gap-4 sm:grid-cols-3">
      <KartuStat label="Karyawan" :nilai="String(baris.length)" :keterangan="`Bulan ${hasil.bulan}`" />
      <KartuStat label="Total gaji" :nilai="rupiah(hasil.total_gaji)" />
      <KartuStat label="Sudah dibayar" :nilai="rupiah(hasil.sudah_dibayar)" :keterangan="`Belum dibayar ${rupiah(hasil.total_gaji - hasil.sudah_dibayar)}`" />
    </div>
    <KartuData datax="tabel-absensi-gaji" :memuat="!data && !galat" :kosong="!!data && !baris.length" pesan-kosong="Belum ada absensi atau slip gaji pada bulan ini.">
      <TabelRekaman v-if="data" resource="absensi-gaji" label="karyawan" judul="Absensi dan gaji per karyawan" :rows="baris" :columns="columns" :row-key="(r) => `${r.kantor_id}-${r.user_id}`">
        <template #field="{ row, column, value }">
          <template v-if="uang.has(column) && typeof value === 'number'">{{ rupiah(value) }}</template>
          <template v-else>{{ value ?? '—' }}</template>
          <span v-if="column === 'Karyawan' && !f.kantorId && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
        </template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
