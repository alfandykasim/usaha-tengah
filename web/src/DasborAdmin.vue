<script setup lang="ts">
import HalamanPanel from './components/HalamanPanel.vue'
import KartuStat from './components/KartuStat.vue'
import { Building2, CalendarClock, CheckCircle2, ChevronDown, ChevronRight, KeyRound, Link2, RefreshCw, ServerOff, ShieldAlert, Store } from '@lucide/vue'
import { Alert } from '@idds/vue'
import { computed, ref } from 'vue'
import { useMuat } from '@/lib/muat'
import { pindah } from '@/lib/rute'

interface Ringkasan {
  tenant_aktif: number; tenant_nonaktif: number; serial_aktif: number; serial_hampir_habis: number
  serial_kedaluwarsa: number; serial_dicabut: number; kantor: number; kantor_terikat: number
  sinkron_terlambat: number; belum_sinkron: number
  serial_segera: { id: string; tenant: string; nama: string; berakhir: string }[]
}
const emit = defineEmits<{ keluar: [] }>()
const { data, galat } = useMuat<Ringkasan>(() => '/admin/ringkasan', [], () => emit('keluar'))
interface Notif { jenis: string; tenant: string; tenant_id: string; pesan: string }
const { data: notif } = useMuat<Notif[]>(() => '/admin/notifikasi', [], () => emit('keluar'))
// Daftar Perlu perhatian tersembunyi tiap kali Dasbor dibuka; dibuka lewat tombol. Tiap baris membuka tenant dan tab yang bermasalah.
const terbuka = ref(false)
const JENIS: Record<string, { label: string; ikon: unknown; mendesak: boolean; tab: string }> = {
  serial_kedaluwarsa: { label: 'Serial kedaluwarsa', ikon: ShieldAlert, mendesak: true, tab: 'serial' },
  serial_segera: { label: 'Serial segera berakhir', ikon: CalendarClock, mendesak: false, tab: 'serial' },
  sinkron_terlambat: { label: 'Sinkron terlambat', ikon: RefreshCw, mendesak: true, tab: 'sinkron' },
  token_segera: { label: 'Token segera berakhir', ikon: KeyRound, mendesak: false, tab: 'sinkron' },
}
const info = (n: Notif) => JENIS[n.jenis] ?? { label: 'Perlu dicek', ikon: ShieldAlert, mendesak: false, tab: 'ringkasan' }
const tautan = (n: Notif) => `/panel/tenant?tenant=${n.tenant_id}&tab=${info(n).tab}`
const buka = (n: Notif) => pindah('/panel/tenant', { tenant: n.tenant_id, tab: info(n).tab })
const mendesak = computed(() => (notif.value ?? []).filter((n) => info(n).mendesak).length)
const segera = computed(() => (notif.value?.length ?? 0) - mendesak.value)
const kartu = (d: Ringkasan) => [
  ['Tenant aktif', d.tenant_aktif, Building2], ['Serial aktif', d.serial_aktif, KeyRound], ['Serial hampir habis (30 hari)', d.serial_hampir_habis, CalendarClock],
  ['Serial kedaluwarsa', d.serial_kedaluwarsa, ShieldAlert], ['Kantor', d.kantor, Store], ['Kantor terhubung ke desktop', d.kantor_terikat, Link2],
  ['Sinkron terlambat (>24 jam)', d.sinkron_terlambat, RefreshCw], ['Kantor belum pernah sinkron', d.belum_sinkron, ServerOff],
] as const
</script>

<template>
  <HalamanPanel judul="Dasbor" deskripsi="Ringkasan tenant, lisensi, dan sinkron seluruh pelanggan.">
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <section v-if="notif" class="kartu overflow-hidden" aria-labelledby="h-notif" data-testid="notifikasi">
      <p v-if="!notif.length" class="flex items-center gap-3 p-5 text-sm">
        <span class="grid size-9 shrink-0 place-items-center rounded-lg bg-green-100 text-green-800"><CheckCircle2 :size="18" aria-hidden="true" /></span>
        <span><span id="h-notif" class="block text-base font-semibold">Semua aman</span><span class="text-muted-foreground">Tidak ada serial, token, atau sinkron yang perlu ditindak.</span></span>
      </p>
      <template v-else>
        <h2 id="h-notif" class="m-0">
          <button type="button" class="flex w-full items-center gap-3 p-5 text-left hover:bg-accent/40" :aria-expanded="terbuka" aria-controls="daftar-notif" data-testid="buka-notif" @click="terbuka = !terbuka">
            <span class="grid size-9 shrink-0 place-items-center rounded-lg" :class="mendesak ? 'bg-red-100 text-red-800' : 'bg-amber-100 text-amber-900'"><ShieldAlert :size="18" aria-hidden="true" /></span>
            <span class="min-w-0 flex-1">
              <span class="block text-lg font-semibold">Perlu perhatian <span class="text-sm font-normal text-muted-foreground">({{ notif.length }})</span></span>
              <span class="flex flex-wrap gap-2 pt-1 text-xs font-medium">
                <span v-if="mendesak" class="rounded-full bg-red-100 px-2 py-0.5 text-red-800">{{ mendesak }} mendesak</span>
                <span v-if="segera" class="rounded-full bg-amber-100 px-2 py-0.5 text-amber-900">{{ segera }} segera</span>
                <span class="font-normal text-muted-foreground">{{ terbuka ? 'Sembunyikan' : 'Tampilkan rincian' }}</span>
              </span>
            </span>
            <component :is="terbuka ? ChevronDown : ChevronRight" :size="20" class="shrink-0 text-muted-foreground" aria-hidden="true" />
          </button>
        </h2>
        <ul v-show="terbuka" id="daftar-notif" class="divide-y border-t" data-testid="daftar-notif">
          <li v-for="(n, i) in notif" :key="i">
            <a :href="tautan(n)" class="flex items-center gap-3 px-5 py-3 hover:bg-accent/40 focus-visible:bg-accent/40" :data-testid="`notif-${n.jenis}`" @click.prevent="buka(n)">
              <span class="grid size-8 shrink-0 place-items-center rounded-lg" :class="info(n).mendesak ? 'bg-red-100 text-red-800' : 'bg-amber-100 text-amber-900'"><component :is="info(n).ikon" :size="16" aria-hidden="true" /></span>
              <span class="min-w-0 flex-1 text-sm">
                <span class="block text-xs font-medium text-muted-foreground">{{ info(n).label }} · {{ n.tenant }}</span>
                <span class="block">{{ n.pesan }}</span>
              </span>
              <span class="flex shrink-0 items-center gap-1 text-sm font-medium text-primary">Buka<ChevronRight :size="16" aria-hidden="true" /></span>
            </a>
          </li>
        </ul>
      </template>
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
