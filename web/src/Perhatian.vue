<script setup lang="ts">
import { Badge, Button, SelectDropdown } from '@idds/vue'
import { ChevronRight } from '@lucide/vue'
import { computed } from 'vue'
import Bidang from './Bidang.vue'
import BilahAlat from './components/BilahAlat.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import TombolEkspor from './TombolEkspor.vue'
import { useMuat } from '@/lib/muat'
import { infoNotif, JENIS, type Notif } from '@/lib/perhatian'
import { pindah, useParam } from '@/lib/rute'

// Semua catatan Perlu perhatian (Dasbor hanya menampilkan 10 teratas). Data dihitung server setiap halaman dibuka.
const emit = defineEmits<{ keluar: [] }>()
const { data, galat, muat } = useMuat<Notif[]>(() => '/admin/notifikasi', [], () => emit('keluar'))
const cari = useParam('cari')
const jenis = useParam('jenis')
const opsiJenis = [{ value: '', label: 'Semua jenis' }, ...Object.entries(JENIS).map(([value, j]) => ({ value, label: j.label }))]
const hasil = computed(() => {
  const q = cari.value.trim().toLowerCase()
  return (data.value ?? []).filter((n) => (!jenis.value || n.jenis === jenis.value) && (!q || `${n.tenant} ${n.pesan}`.toLowerCase().includes(q)))
})
const kolom = [
  { label: 'Jenis', value: (n: Notif) => infoNotif(n).label },
  { label: 'Usaha', value: (n: Notif) => n.tenant },
  { label: 'Keterangan', value: (n: Notif) => n.pesan },
]
const buka = (n: Notif) => pindah('/panel/tenant', { tenant: n.tenant_id, tab: infoNotif(n).tab })
const chip = computed(() => (jenis.value ? [{ kunci: 'jenis', label: `Jenis: ${JENIS[jenis.value]?.label ?? jenis.value}` }] : []))
</script>

<template>
  <HalamanPanel judul="Perlu perhatian" deskripsi="Semua serial, token, dan sinkron yang perlu ditindak. Klik Buka untuk langsung ke tenant yang bermasalah." :galat="galat">
    <template #aksi><TombolEkspor v-if="data" nama="perlu-perhatian" :kolom="kolom" :baris="hasil" /></template>
    <template #alat>
      <BilahAlat :chip="chip" :muat="muat" @hapus="jenis = ''" @bersihkan="jenis = ''">
        <template #cari><Bidang label="Cari usaha atau keterangan" class="min-w-0 flex-1"><input v-model="cari" type="search" class="isian" aria-label="Cari usaha atau keterangan" /></Bidang></template>
        <Bidang label="Jenis"><SelectDropdown v-model="jenis" :options="opsiJenis" searchable mandatory-selected placeholder="Pilih jenis" aria-label="Jenis" /></Bidang>
      </BilahAlat>
    </template>
    <KartuData datax="tabel-perhatian" :memuat="!data && !galat" :kosong="!!data && !hasil.length" :pesan-kosong="data?.length ? 'Tidak ada catatan yang cocok dengan filter.' : 'Semua aman. Tidak ada yang perlu ditindak.'">
      <TabelRekaman v-if="data" resource="perhatian" label="catatan perlu perhatian" judul="Perlu perhatian" :rows="hasil" :columns="kolom" :row-key="(n) => `${n.jenis}-${n.tenant_id}-${n.pesan}`">
        <template #field="{ row, column, value }">
          <Badge v-if="column === 'Jenis'" :variant="infoNotif(row).mendesak ? 'error' : 'warning'" size="sm">{{ value }}</Badge>
          <template v-else>{{ value }}</template>
        </template>
        <template #aksi="{ row }">
          <Button type="button" size="sm" hierarchy="secondary" :suffix-icon="ChevronRight" :data-testid="`buka-${row.jenis}`" @click="buka(row)">Buka</Button>
        </template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
