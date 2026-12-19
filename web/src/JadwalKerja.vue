<script setup lang="ts">
import { computed, ref } from 'vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { kueriKantor, useMuat } from '@/lib/muat'
import { useFilterUrl } from '@/lib/rute'

interface Jadwal { kantor_id: string; user_id: string; nama: string; hari: string[]; masuk: string; pulang: string; toleransi_menit: number }
interface Libur { kantor_id: string; libur_id: string; tanggal: string; nama: string }
const emit = defineEmits<{ keluar: [] }>()
const f = useFilterUrl()
const kantor = ref(new Map<string, string>())
const { data, galat, muat } = useMuat<{ jadwal_kerja: { jadwal: Jadwal[]; libur: Libur[] } }>(() => `/laporan/jadwal-kerja${kueriKantor(f.value)}`, [() => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const jadwal = computed(() => data.value?.jadwal_kerja.jadwal ?? [])
const libur = computed(() => data.value?.jadwal_kerja.libur ?? [])
const kolomJadwal = [
  { label: 'Karyawan', value: (r: Jadwal) => r.nama },
  { label: 'Hari kerja', value: (r: Jadwal) => r.hari.join(', ') },
  { label: 'Masuk', value: (r: Jadwal) => r.masuk },
  { label: 'Pulang', value: (r: Jadwal) => r.pulang },
  { label: 'Toleransi (menit)', value: (r: Jadwal) => r.toleransi_menit },
]
const kolomLibur = [
  { label: 'Tanggal', value: (r: Libur) => r.tanggal },
  { label: 'Keterangan', value: (r: Libur) => r.nama },
]
</script>

<template>
  <HalamanPanel judul="Jadwal kerja" deskripsi="Hari dan jam kerja tiap karyawan serta hari libur usaha dari aplikasi UsahaKu. Hanya untuk dilihat; ubah data lewat aplikasi." :galat="galat">
    <template #aksi><TombolEkspor v-if="data" nama="jadwal-kerja" :kolom="kolomJadwal" :baris="jadwal" /></template>
    <template #alat>
      <FilterLaporan v-model="f" :muat="muat" tanpa-tanggal @kantor="kantor = new Map($event.map((k) => [k.kantor_id, k.nama]))" />
    </template>
    <KartuData datax="tabel-jadwal-kerja" :memuat="!data && !galat" :kosong="!!data && !jadwal.length" pesan-kosong="Belum ada jadwal kerja dari aplikasi.">
      <TabelRekaman v-if="data" resource="jadwal-kerja" label="jadwal" judul="Jadwal kerja karyawan" :rows="jadwal" :columns="kolomJadwal" :row-key="(r) => `${r.kantor_id}-${r.user_id}`">
        <template #field="{ value }">{{ value || '—' }}</template>
      </TabelRekaman>
    </KartuData>
    <KartuData datax="tabel-hari-libur" :memuat="!data && !galat" :kosong="!!data && !libur.length" pesan-kosong="Belum ada hari libur.">
      <TabelRekaman v-if="data" resource="hari-libur" label="hari libur" judul="Hari libur usaha" :rows="libur" :columns="kolomLibur" :row-key="(r) => `${r.kantor_id}-${r.libur_id}`">
        <template #field="{ value }">{{ value || '—' }}</template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
