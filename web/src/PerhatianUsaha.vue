<script setup lang="ts">
import { Button } from '@idds/vue'
import { CalendarClock, ChevronRight, Package, RefreshCw, Wallet } from '@lucide/vue'
import { computed } from 'vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import { useMuat } from '@/lib/muat'
import { pindah } from '@/lib/rute'

// "Perlu perhatian" pemilik/manajer (dihitung server setiap dibuka): tiap catatan membuka halaman yang bersangkutan.
interface Catatan {
  jenis: 'stok_menipis' | 'sinkron_terlambat' | 'selisih_kas' | 'paket'
  kantor_id: string | null
  kantor: string | null
  tenant_id: string
  tenant: string
  pesan: string
  dari?: string
  sampai?: string
}
const emit = defineEmits<{ keluar: [] }>()
const { data, galat, muat } = useMuat<Catatan[]>(() => '/laporan/perhatian', [], () => emit('keluar'))
const JENIS = {
  stok_menipis: { label: 'Stok menipis', ikon: Package, tombol: 'Lihat stok' },
  sinkron_terlambat: { label: 'Sinkron terlambat', ikon: RefreshCw, tombol: 'Lihat kantor' },
  selisih_kas: { label: 'Selisih uang laci', ikon: Wallet, tombol: 'Lihat shift' },
  paket: { label: 'Paket langganan', ikon: CalendarClock, tombol: 'Lihat kantor' },
}
const banyakUsaha = computed(() => new Set(data.value?.map((c) => c.tenant_id)).size > 1)

function buka(c: Catatan) {
  if (c.jenis === 'stok_menipis') pindah('/panel/stok', { menipis: '1', kantor: c.kantor_id ?? undefined, usaha: c.tenant_id })
  else if (c.jenis === 'selisih_kas') pindah('/panel/keuangan', { tab: 'kasir', dari: c.dari, sampai: c.sampai, usaha: c.tenant_id })
  else pindah('/panel/kantor', { usaha: c.tenant_id })
}
</script>

<template>
  <HalamanPanel judul="Perlu perhatian" deskripsi="Barang yang stoknya menipis, kantor yang lebih dari 24 jam tidak mengirim data, selisih uang laci shift kasir 7 hari terakhir, dan paket langganan yang hampir atau sudah berakhir. Dihitung ulang setiap halaman dibuka." :galat="galat">
    <template #aksi><Button hierarchy="secondary" :prefix-icon="RefreshCw" @click="muat">Muat ulang</Button></template>
    <KartuData :memuat="!data && !galat" :kosong="!!data && !data.length" pesan-kosong="Tidak ada yang perlu diperhatikan. Semua aman.">
      <ul v-if="data" class="kartu flex flex-col divide-y" data-testid="perhatian-usaha">
        <li v-for="(c, i) in data" :key="i" class="flex flex-wrap items-center gap-3 p-4">
          <component :is="JENIS[c.jenis].ikon" :size="20" class="shrink-0 text-amber-600" aria-hidden="true" />
          <div class="min-w-0 flex-1">
            <p class="text-sm font-semibold">{{ JENIS[c.jenis].label }} · {{ [banyakUsaha || !c.kantor ? c.tenant : '', c.kantor].filter(Boolean).join(' · ') }}</p>
            <p class="text-sm text-muted-foreground">{{ c.pesan }}</p>
          </div>
          <Button hierarchy="secondary" size="sm" :suffix-icon="ChevronRight" @click="buka(c)">{{ JENIS[c.jenis].tombol }}</Button>
        </li>
      </ul>
    </KartuData>
  </HalamanPanel>
</template>
