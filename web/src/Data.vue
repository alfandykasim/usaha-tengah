<script setup lang="ts">
import { SelectDropdown } from '@idds/vue'
import { computed, ref, watch } from 'vue'
import Bidang from './Bidang.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import Paginasi from './components/Paginasi.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import { kueriKantor, useMuat } from '@/lib/muat'
import { useFilterUrl, useParam } from '@/lib/rute'
import { namaTabel, NAMA_TABEL } from '@/lib/tabelData'

interface Baris { kantor_id: string; row_id: string; data: Record<string, unknown> }
const PER = 10
const emit = defineEmits<{ keluar: [] }>()
const f = useFilterUrl()
const kantor = ref(new Map<string, string>())
const tabel = useParam('tabel', 'products')
const cari = useParam('cari')
const hal = ref(1)
const ringkas = useMuat<{ tabel: { nama: string; jumlah: number }[] }>(() => `/data${kueriKantor(f.value)}`, [() => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const url = () => {
  const q = new URLSearchParams(kueriKantor(f.value).slice(1))
  q.set('halaman', String(hal.value))
  q.set('per', String(PER))
  if (cari.value.trim()) q.set('cari', cari.value.trim())
  return `/data/${tabel.value}?${q}`
}
const { data, galat, muat } = useMuat<{ total: number; baris: Baris[] }>(url, [() => f.value.kantorId, () => f.value.tenantId, tabel, cari, hal], () => emit('keluar'))
// Pindah tabel/pencarian/kantor kembali ke halaman 1 (perubahan halaman sendiri tidak mengembalikannya).
watch([tabel, cari, () => f.value.kantorId, () => f.value.tenantId], () => (hal.value = 1))
const jumlah = computed(() => new Map(ringkas.data.value?.tabel.map((t) => [t.nama, t.jumlah])))
const opsi = computed(() => Object.keys(NAMA_TABEL).map((t) => ({ value: t, label: `${namaTabel(t)} (${jumlah.value.get(t) ?? 0})` })))
const teks = (v: unknown) => (v === null || v === undefined || v === '' ? '' : typeof v === 'object' ? JSON.stringify(v) : String(v))
// Kolom mengikuti isi tabel yang sedang dibuka (tiap tabel desktop berbeda); id baris selalu pertama.
const columns = computed(() => {
  const kunci = new Set<string>()
  for (const b of data.value?.baris ?? []) for (const k of Object.keys(b.data)) kunci.add(k)
  return [{ label: 'id', value: (b: Baris) => b.row_id }, ...[...kunci].filter((k) => k !== 'id').map((k) => ({ label: k, value: (b: Baris) => teks(b.data[k]) }))]
})
</script>

<template>
  <HalamanPanel judul="Semua data" deskripsi="Semua tabel dari aplikasi UsahaKu yang sudah tersinkron. Hanya untuk dilihat; ubah data lewat aplikasi." :galat="galat">
    <template #alat>
      <FilterLaporan v-model="f" :muat="muat" tanpa-tanggal @kantor="kantor = new Map($event.map((k) => [k.kantor_id, k.nama]))">
        <template #cari>
          <Bidang label="Tabel" class="min-w-0 sm:max-w-xs sm:flex-1">
            <SelectDropdown v-model="tabel" :options="opsi" searchable mandatory-selected placeholder="Pilih tabel" data-testid="pilih-tabel" />
          </Bidang>
          <Bidang label="Cari isi" class="min-w-0 flex-1"><input v-model.lazy="cari" type="search" placeholder="Cari di semua kolom, lalu Enter" aria-label="Cari isi tabel" class="isian" /></Bidang>
        </template>
      </FilterLaporan>
    </template>
    <KartuData datax="tabel-data" :memuat="!data && !galat" :kosong="!!data && !data.total" pesan-kosong="Tidak ada data pada tabel ini.">
      <TabelRekaman v-if="data" :resource="`data-${tabel}`" :label="namaTabel(tabel)" :judul="namaTabel(tabel)" :rows="data.baris" :columns="columns" :row-key="(b) => `${b.kantor_id}-${b.row_id}`" :per-halaman="PER" />
      <Paginasi v-if="data" v-model="hal" :total="data.total" :per-halaman="PER" />
    </KartuData>
  </HalamanPanel>
</template>
