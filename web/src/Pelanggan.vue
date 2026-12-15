<script setup lang="ts">
import { computed, ref } from 'vue'
import Bidang from './Bidang.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { rupiah } from '@/lib/api'
import { kueriKantor, useMuat } from '@/lib/muat'
import { useFilterUrl, useParam } from '@/lib/rute'

interface Pelanggan { kantor_id: string; pelanggan_id: string; nama: string; telepon: string; alamat: string; email: string; no_member: string; grup: string; batas_kredit: number; ulang_tahun: string; catatan: string }
const emit = defineEmits<{ keluar: [] }>()
const f = useFilterUrl()
const kantor = ref(new Map<string, string>())
const cari = useParam('cari')
const { data, galat, muat } = useMuat<{ pelanggan: Pelanggan[] }>(() => `/laporan/pelanggan${kueriKantor(f.value)}`, [() => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const tampil = computed(() => {
  const q = cari.value.trim().toLowerCase()
  return (data.value?.pelanggan ?? []).filter((p) => !q || [p.nama, p.telepon, p.no_member, p.email].some((x) => x.toLowerCase().includes(q)))
})
const columns = [
  { label: 'Nama', value: (r: Pelanggan) => r.nama },
  { label: 'Telepon', value: (r: Pelanggan) => r.telepon },
  { label: 'No. member', value: (r: Pelanggan) => r.no_member },
  { label: 'Grup', value: (r: Pelanggan) => r.grup },
  { label: 'Email', value: (r: Pelanggan) => r.email },
  { label: 'Alamat', value: (r: Pelanggan) => r.alamat },
  { label: 'Batas kredit', value: (r: Pelanggan) => r.batas_kredit },
]
</script>

<template>
  <HalamanPanel judul="Pelanggan" deskripsi="Daftar pelanggan dan member dari aplikasi UsahaKu. Hanya untuk dilihat; ubah data lewat aplikasi." :galat="galat">
    <template #aksi><TombolEkspor v-if="data" nama="pelanggan" :kolom="columns" :baris="tampil" /></template>
    <template #alat>
      <FilterLaporan v-model="f" :muat="muat" tanpa-tanggal @kantor="kantor = new Map($event.map((k) => [k.kantor_id, k.nama]))">
        <template #cari><Bidang label="Cari pelanggan" class="min-w-0 flex-1"><input v-model="cari" type="search" placeholder="Nama, telepon, no. member, email" aria-label="Cari pelanggan" class="isian" /></Bidang></template>
      </FilterLaporan>
    </template>
    <KartuData datax="tabel-pelanggan" :memuat="!data && !galat" :kosong="!!data && !tampil.length" pesan-kosong="Tidak ada pelanggan yang cocok.">
      <TabelRekaman v-if="data" resource="pelanggan" label="pelanggan" judul="Daftar pelanggan" :rows="tampil" :columns="columns" :row-key="(r) => `${r.kantor_id}-${r.pelanggan_id}`">
        <template #field="{ row, column, value }">
          <template v-if="column === 'Batas kredit'">{{ rupiah(Number(value)) }}</template>
          <template v-else>{{ value || '—' }}</template>
          <span v-if="column === 'Nama' && !f.kantorId && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
        </template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
