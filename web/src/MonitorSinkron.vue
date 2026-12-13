<script setup lang="ts">
import { Alert, Badge, Button, TextField } from '@idds/vue'
import { RefreshCw } from '@lucide/vue'
import { computed, onMounted, onUnmounted, ref } from 'vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'

const statuses = {
  terbaru: { label: 'Terbaru', variant: 'success' },
  terlambat: { label: 'Terlambat', variant: 'warning' },
  belum_sinkron: { label: 'Belum sinkron', variant: 'neutral' },
  tanpa_kantor: { label: 'Tanpa kantor', variant: 'neutral' },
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
const tenant = ref('')
const status = ref('')
const search = ref('')
const desktop = ref(false)
let breakpoint: MediaQueryList | undefined
const updateLayout = () => { desktop.value = breakpoint?.matches ?? false }

const tenants = computed(() => new Map(rows.value?.map((row) => [row.tenant_id, row.tenant])))
const results = computed(() => {
  const query = search.value.trim().toLowerCase()
  return (rows.value ?? []).filter((row) =>
    (!tenant.value || row.tenant_id === tenant.value)
    && (!status.value || row.status === status.value)
    && (row.tenant.toLowerCase().includes(query) || row.kantor?.toLowerCase().includes(query)),
  )
})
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
    else error.value = (failure as Error).message
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  breakpoint = window.matchMedia('(min-width: 1024px)')
  updateLayout()
  breakpoint.addEventListener('change', updateLayout)
  void refresh()
})
onUnmounted(() => breakpoint?.removeEventListener('change', updateLayout))
</script>

<template>
  <main class="mx-auto flex max-w-7xl flex-col gap-5 px-4 py-6 lg:px-8">
    <header class="flex flex-wrap items-start justify-between gap-3">
      <div>
        <h1 class="text-2xl font-bold">Monitor sinkron</h1>
        <p class="text-sm text-muted-foreground">Pantau pengiriman data dari kantor pada tiap usaha aktif. Kantor ditandai terlambat jika sinkron terakhir lebih dari 24 jam yang lalu.</p>
      </div>
      <Button hierarchy="secondary" :prefix-icon="RefreshCw" :disabled="loading" class="min-h-11" @click="refresh">
        {{ loading ? 'Memuat…' : 'Muat ulang' }}
      </Button>
    </header>

    <Alert v-if="error" role="alert" variant="critical" :message="error" />
    <p v-if="error && rows" class="text-sm text-muted-foreground">Menampilkan data dari pemuatan terakhir.</p>
    <p v-if="loading" role="status" class="text-sm text-muted-foreground">Memuat status sinkron…</p>

    <section v-if="rows" :aria-busy="loading" aria-label="Status kantor" class="flex flex-col gap-4">
      <p v-if="!rows.length" class="kartu p-4 text-sm text-muted-foreground">Belum ada tenant aktif.</p>
      <template v-else>
        <div class="kartu grid gap-3 p-4" :class="desktop ? 'grid-cols-3' : 'grid-cols-1'">
          <TextField v-model="search" label="Cari usaha atau kantor" input-mode="search" />
          <Bidang label="Tenant">
            <select v-model="tenant" aria-label="Tenant" class="isian min-h-11">
              <option value="">Semua tenant</option>
              <option v-for="[id, name] in tenants" :key="id" :value="id">{{ name }}</option>
            </select>
          </Bidang>
          <Bidang label="Status">
            <select v-model="status" aria-label="Status" class="isian min-h-11">
              <option value="">Semua status</option>
              <option v-for="[id, item] in Object.entries(statuses)" :key="id" :value="id">{{ item.label }}</option>
            </select>
          </Bidang>
        </div>
        <p v-if="!results.length" class="kartu p-4 text-sm text-muted-foreground">Tidak ada hasil yang cocok dengan filter.</p>

        <div v-else-if="desktop" class="kartu overflow-x-auto" data-testid="sinkron-desktop">
          <table class="w-full text-left text-sm [&_td]:py-3 [&_th]:py-3">
            <thead>
              <tr><th scope="col">Tenant</th><th scope="col">Kantor</th><th scope="col">Status</th><th scope="col">Sinkron terakhir</th><th scope="col">Versi skema</th></tr>
            </thead>
            <tbody>
              <tr v-for="row in results" :key="row.kantor_id ?? row.tenant_id">
                <td class="font-medium">{{ row.tenant }}</td>
                <td>{{ row.kantor ?? '—' }}</td>
                <td><Badge :variant="statuses[row.status].variant" size="sm">{{ statuses[row.status].label }}</Badge></td>
                <td>{{ dateLabel(row) }}</td>
                <td>{{ row.skema_versi ?? '—' }}</td>
              </tr>
            </tbody>
          </table>
        </div>

        <ul v-else class="flex flex-col gap-3" data-testid="sinkron-mobile">
          <li v-for="row in results" :key="row.kantor_id ?? row.tenant_id" class="kartu flex flex-col gap-3 p-4">
            <div class="flex flex-wrap items-start justify-between gap-2">
              <div class="min-w-0 wrap-anywhere">
                <h2 class="font-semibold">{{ row.tenant }}</h2>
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
      </template>
    </section>
  </main>
</template>
