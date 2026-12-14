<script setup lang="ts">
import HalamanPanel from './components/HalamanPanel.vue'
import KartuStat from './components/KartuStat.vue'
import { Building2, CalendarClock, KeyRound, Link2, RefreshCw, ServerOff, ShieldAlert, Store } from '@lucide/vue'
import { Alert } from '@idds/vue'
import { useMuat } from '@/lib/muat'

interface Ringkasan {
  tenant_aktif: number; tenant_nonaktif: number; serial_aktif: number; serial_hampir_habis: number
  serial_kedaluwarsa: number; serial_dicabut: number; kantor: number; kantor_terikat: number
  sinkron_terlambat: number; belum_sinkron: number
  serial_segera: { id: string; tenant: string; nama: string; berakhir: string }[]
}
const emit = defineEmits<{ keluar: [] }>()
const { data, galat } = useMuat<Ringkasan>(() => '/admin/ringkasan', [], () => emit('keluar'))
const { data: notif } = useMuat<{ jenis: string; tenant: string; pesan: string }[]>(() => '/admin/notifikasi', [], () => emit('keluar'))
const kartu = (d: Ringkasan) => [
  ['Tenant aktif', d.tenant_aktif, Building2], ['Serial aktif', d.serial_aktif, KeyRound], ['Serial hampir habis (30 hari)', d.serial_hampir_habis, CalendarClock],
  ['Serial kedaluwarsa', d.serial_kedaluwarsa, ShieldAlert], ['Kantor', d.kantor, Store], ['Kantor terhubung ke desktop', d.kantor_terikat, Link2],
  ['Sinkron terlambat (>24 jam)', d.sinkron_terlambat, RefreshCw], ['Kantor belum pernah sinkron', d.belum_sinkron, ServerOff],
] as const
</script>

<template>
  <HalamanPanel judul="Dasbor" deskripsi="Ringkasan tenant, lisensi, dan sinkron seluruh pelanggan.">
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <section v-if="notif" class="kartu flex flex-col gap-3 p-5" aria-labelledby="h-notif" data-testid="notifikasi">
      <h2 id="h-notif" class="text-lg font-semibold">Perlu perhatian <span class="text-sm font-normal text-muted-foreground">({{ notif.length }})</span></h2>
      <p v-if="!notif.length" class="text-sm text-muted-foreground">Tidak ada yang perlu ditindak. Serial, token, dan sinkron semua aman.</p>
      <ul v-else class="flex flex-col gap-2">
        <li v-for="(n, i) in notif" :key="i" class="rounded-lg bg-muted/50 px-4 py-3 text-sm"><span class="font-medium">{{ n.tenant }}</span> · {{ n.pesan }}</li>
      </ul>
    </section>
    <template v-if="data">
      <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4" data-testid="ringkasan">
        <KartuStat v-for="[label, nilai, ikon] in kartu(data)" :key="label" :label="label" :nilai="nilai" :ikon="ikon" />
      </div>
      <section class="kartu flex flex-col gap-3 p-5" aria-labelledby="h-segera">
        <h2 id="h-segera" class="text-lg font-semibold">Serial segera berakhir</h2>
        <p v-if="!data.serial_segera.length" class="text-sm text-muted-foreground">Tidak ada serial yang berakhir dalam 30 hari.</p>
        <ul v-else class="flex flex-col gap-2">
          <li v-for="s in data.serial_segera" :key="s.id" class="flex flex-wrap justify-between gap-2 rounded-lg bg-muted/50 px-4 py-3 text-sm"><span class="font-medium">{{ s.nama }} · {{ s.tenant }}</span><span class="text-muted-foreground">Berakhir {{ s.berakhir }}</span></li>
        </ul>
      </section>
    </template>
  </HalamanPanel>
</template>
