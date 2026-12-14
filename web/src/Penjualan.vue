<script setup lang="ts">
import { computed, ref } from 'vue'
import Bidang from './Bidang.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { rupiah } from '@/lib/api'
import { useMuat } from '@/lib/muat'
import { kueri } from '@/lib/muat'
import { useFilterUrl, useParam } from '@/lib/rute'

interface Baris { kantor_id?: string; periode?: string; nama?: string; qty?: number; omzet?: number; laba?: number; penjualan?: number; retur?: number; jumlah_transaksi?: number }
const emit = defineEmits<{ keluar: [] }>()
const f = useFilterUrl()
const per = useParam('per', 'hari')
const kantor = ref(new Map<string, string>())
const { data, galat, muat } = useMuat<{ baris: Baris[] }>(
  () => `/laporan/penjualan?${kueri(f.value, { per: per.value })}`,
  [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId, () => per.value],
  () => emit('keluar'),
)
type Column = { label: string; value: (row: Baris) => string | number | undefined }
const kolom = computed<Column[]>(() =>
  per.value === 'barang'
    ? [
        { label: 'Barang', value: (row) => row.nama },
        { label: 'Jumlah', value: (row) => row.qty },
        { label: 'Omzet', value: (row) => rupiah(row.omzet ?? 0) },
        { label: 'Laba', value: (row) => rupiah(row.laba ?? 0) },
      ]
    : [
        { label: per.value === 'hari' ? 'Tanggal' : 'Kantor', value: (row) => row.periode ?? row.nama },
        { label: 'Penjualan', value: (row) => rupiah(row.penjualan ?? 0) },
        { label: 'Retur', value: (row) => rupiah(row.retur ?? 0) },
        { label: 'Transaksi', value: (row) => row.jumlah_transaksi },
      ],
)
</script>

<template>
  <HalamanPanel judul="Penjualan" deskripsi="Penjualan kasir per hari, barang, atau kantor." :galat="galat">
    <template #aksi><TombolEkspor v-if="data" :nama="`penjualan-${per}`" :kolom="kolom" :baris="data.baris" /></template>
    <template #alat>
      <FilterLaporan v-model="f" :muat="muat" @kantor="kantor = new Map($event.map((k) => [k.kantor_id, k.nama]))">
        <template #cari>
          <Bidang label="Tampilkan per">
            <select v-model="per" aria-label="Tampilkan per" class="isian !w-auto">
              <option value="hari">Per hari</option><option value="barang">Per barang</option><option value="kantor">Per kantor</option>
            </select>
          </Bidang>
        </template>
      </FilterLaporan>
    </template>
    <KartuData datax="tabel-penjualan" :memuat="!data && !galat" :kosong="!!data && !data.baris.length" pesan-kosong="Belum ada penjualan pada rentang ini.">
      <TabelRekaman v-if="data" resource="penjualan" label="penjualan" judul="Rincian penjualan" :rows="data.baris" :columns="kolom">
        <template #field="{ row, column, value }">
          {{ value ?? '—' }}
          <span v-if="column === 'Barang' && !f.kantorId && row.kantor_id && kantor.has(row.kantor_id)" class="block text-xs text-muted-foreground">{{ kantor.get(row.kantor_id) }}</span>
        </template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
