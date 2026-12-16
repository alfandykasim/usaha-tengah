<script setup lang="ts">
import { pesanInline } from '@/lib/toast'
import Paginasi from './components/Paginasi.vue'
import { PER_HALAMAN } from '@/lib/paginasi'
import HalamanPanel from './components/HalamanPanel.vue'
import { Alert, Badge, Button, SelectDropdown } from '@idds/vue'
import { RefreshCw } from '@lucide/vue'
import { computed, onMounted, ref, watch } from 'vue'
import { useParam } from '@/lib/rute'
import GrafikBatang from './components/GrafikBatang.vue'
import TabHalaman from './components/TabHalaman.vue'
import BilahAlat from './components/BilahAlat.vue'
import KartuData from './components/KartuData.vue'
import TampilanData from './components/TampilanData.vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'

const statuses = {
  terbaru: { label: 'Terbaru', variant: 'success' },
  terlambat: { label: 'Terlambat', variant: 'warning' },
  belum_sinkron: { label: 'Belum sinkron', variant: 'neutral' },
  tanpa_kantor: { label: 'Tanpa kantor', variant: 'neutral' },
  nonaktif: { label: 'Nonaktif', variant: 'neutral' },
} as const

interface StatusKantor {
  tenant_id: string
  tenant: string
  kantor_id: string | null
  kantor: string | null
  terakhir_sinkron: string | null
  skema_versi: number | null
  status: keyof typeof statuses
}

const emit = defineEmits<{ keluar: [] }>()
const rows = ref<StatusKantor[] | null>(null)
const loading = ref(false)
const error = ref('')
const tabMonitor = useParam('tab', 'data', true)
const TAB_MONITOR = [{ id: 'data', label: 'Data' }, { id: 'grafik', label: 'Grafik' }] as const
const tenant = useParam('tenant')
const status = useParam('status')
const search = useParam('cari')
const tenants = computed(() => new Map(rows.value?.map((row) => [row.tenant_id, row.tenant])))
const results = computed(() => {
  const query = search.value.trim().toLowerCase()
  return (rows.value ?? []).filter((row) =>
    (!tenant.value || row.tenant_id === tenant.value)
    && (!status.value || row.status === status.value)
    && (row.tenant.toLowerCase().includes(query) || row.kantor?.toLowerCase().includes(query)),
  )
})
const chipFilter = computed(() => [
  ...(tenant.value ? [{ kunci: 'tenant', label: `Tenant: ${tenants.value.get(tenant.value) ?? '—'}` }] : []),
  ...(status.value ? [{ kunci: 'status', label: `Status: ${statuses[status.value as keyof typeof statuses]?.label ?? status.value}` }] : []),
])
const hapusChip = (k: string) => (k === 'tenant' ? (tenant.value = '') : (status.value = ''))
const perStatus = computed(() => {
  const hitung = new Map<string, number>()
  for (const r of results.value) hitung.set(statuses[r.status].label, (hitung.get(statuses[r.status].label) ?? 0) + 1)
  return [...hitung].map(([label, nilai]) => ({ label, nilai }))
})
const hal = ref(1)
watch(() => results.value.length, () => (hal.value = 1))
const tampil = computed(() => results.value.slice((hal.value - 1) * PER_HALAMAN, hal.value * PER_HALAMAN))
const formatter = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeStyle: 'short' })
const dateLabel = (row: StatusKantor) => row.terakhir_sinkron
  ? formatter.format(new Date(row.terakhir_sinkron))
  : '—'

async function refresh() {
  if (loading.value) return
  loading.value = true
  error.value = ''
  try {
    rows.value = await api<StatusKantor[]>('/admin/monitor-sinkron')
    if (tenant.value && !tenants.value.has(tenant.value)) tenant.value = ''
  } catch (failure) {
    if ((failure as { status?: number }).status === 401) emit('keluar')
    else error.value = pesanInline(failure)
  } finally {
    loading.value = false
  }
}

onMounted(refresh)
</script>

<template>
  <HalamanPanel judul="Monitor sinkron" deskripsi="Pantau pengiriman data dari kantor pada tiap usaha aktif. Kantor ditandai terlambat jika sinkron terakhir lebih dari 24 jam yang lalu.">
    <template #aksi>
      <Button hierarchy="secondary" :prefix-icon="RefreshCw" :disabled="loading" @click="refresh">{{ loading ? 'Memuat…' : 'Muat ulang' }}</Button>
    </template>

    <template #tab><TabHalaman v-model="tabMonitor" :tabs="TAB_MONITOR" label="Tampilan monitor sinkron" /></template>

    <Alert v-if="error" role="alert" variant="critical" :message="error" />
    <p v-if="error && rows" class="text-sm text-muted-foreground">Menampilkan data dari pemuatan terakhir.</p>
    
    <template v-if="rows">
      <BilahAlat :chip="chipFilter" @hapus="hapusChip" @bersihkan="tenant = status = ''">
        <template #cari><Bidang label="Cari usaha atau kantor" class="min-w-0 flex-1"><input v-model="search" type="search" class="isian" /></Bidang></template>
        <Bidang label="Tenant">
          <SelectDropdown v-model="tenant" :options="[{ value: '', label: 'Semua tenant' }, ...[...tenants].map(([id, name]) => ({ value: id, label: name }))]" searchable mandatory-selected placeholder="Pilih tenant" aria-label="Tenant" />
        </Bidang>
        <Bidang label="Status">
          <select v-model="status" aria-label="Status" class="isian">
            <option value="">Semua status</option>
            <option v-for="[id, item] in Object.entries(statuses)" :key="id" :value="id">{{ item.label }}</option>
          </select>
        </Bidang>
      </BilahAlat>
      <GrafikBatang v-if="tabMonitor === 'grafik'" judul="Kantor per status sinkron" :data="perStatus" />
      <KartuData v-else :aria-busy="loading" :kosong="!results.length" :pesan-kosong="rows.length ? 'Tidak ada hasil yang cocok dengan filter.' : 'Belum ada tenant aktif.'">
        <TampilanData resource="monitor-sinkron" label="monitor sinkron" judul="Status kantor" :jumlah="results.length" v-slot="{ mode, desktop }">
          <div v-if="mode === 'daftar'" class="kartu overflow-x-auto" data-testid="sinkron-desktop">
            <table class="tabel">
              <thead>
                <tr><th scope="col">Tenant</th><th scope="col">Kantor</th><th scope="col">Status</th><th scope="col">Sinkron terakhir</th><th scope="col">Versi skema</th></tr>
              </thead>
              <tbody>
                <tr v-for="row in tampil" :key="row.kantor_id ?? row.tenant_id">
                  <td class="font-medium">{{ row.tenant }}</td>
                  <td>{{ row.kantor ?? '—' }}</td>
                  <td><Badge :variant="statuses[row.status].variant" size="sm">{{ statuses[row.status].label }}</Badge></td>
                  <td>{{ dateLabel(row) }}</td>
                  <td>{{ row.skema_versi ?? '—' }}</td>
                </tr>
              </tbody>
            </table>
          </div>

          <ul v-else class="grid gap-3" :class="desktop && 'grid-cols-[repeat(auto-fit,minmax(min(100%,19rem),1fr))]'" data-testid="sinkron-mobile">
            <li v-for="row in tampil" :key="row.kantor_id ?? row.tenant_id" class="kartu flex flex-col gap-3 p-5">
              <div class="flex flex-wrap items-start justify-between gap-2">
                <div class="min-w-0 wrap-anywhere">
                  <p class="font-semibold">{{ row.tenant }}</p>
                  <p v-if="row.kantor" class="text-sm text-muted-foreground">{{ row.kantor }}</p>
                </div>
                <Badge :variant="statuses[row.status].variant" size="sm">{{ statuses[row.status].label }}</Badge>
              </div>
              <dl class="grid grid-cols-2 gap-3 text-sm">
                <div><dt class="text-muted-foreground">Sinkron terakhir</dt><dd>{{ dateLabel(row) }}</dd></div>
                <div><dt class="text-muted-foreground">Versi skema</dt><dd>{{ row.skema_versi ?? '—' }}</dd></div>
              </dl>
            </li>
          </ul>
          <Paginasi v-model="hal" :total="results.length" :per-halaman="PER_HALAMAN" />
        </TampilanData>
      </KartuData>
    </template>
  </HalamanPanel>
</template>
