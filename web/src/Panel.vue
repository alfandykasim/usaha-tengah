<script setup lang="ts">
import { BookOpen, ChevronRight, PanelLeftClose, PanelLeftOpen, Store, Building2, Globe, KeyRound, LayoutDashboard, LogOut, Menu, RefreshCw, Package, ScrollText, Settings, Users, ShieldCheck, ShoppingCart, Wallet, X } from '@lucide/vue'
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { Badge, Button } from '@idds/vue'
import { api } from '@/lib/api'

export type Halaman = 'utama' | 'penjualan' | 'kas' | 'stok' | 'kantor' | 'audit' | 'monitor-sinkron' | 'landing' | 'pengguna' | 'admin-pengguna' | 'pengaturan' | 'panduan' | 'sandi'

const props = defineProps<{ role: 'owner' | 'manajer' | 'superadmin'; email: string; tenant: string | null; impersonasi: boolean; halaman: Halaman }>()
const emit = defineEmits<{ pilih: [Halaman]; keluar: [] }>()
const terbuka = ref(false) // laci sidebar di HP

const ciut = ref(false)
const tombolMenu = ref<HTMLElement | null>(null)
const tutupMenu = ref<HTMLElement | null>(null)
let breakpoint: MediaQueryList | undefined
function ukuranBerubah() {
  if (breakpoint?.matches) terbuka.value = false
}
onMounted(() => {
  breakpoint = window.matchMedia('(min-width: 768px)')
  breakpoint.addEventListener('change', ukuranBerubah)
})
onUnmounted(() => breakpoint?.removeEventListener('change', ukuranBerubah))

const namaPeran = { owner: 'Pemilik', manajer: 'Manajer', superadmin: 'Superadmin' }

watch(terbuka, async (buka) => {
  await nextTick()
  const tombol = buka ? tutupMenu.value : tombolMenu.value
  tombol?.focus()
})

function tanganiMenu(e: KeyboardEvent) {
  if (!terbuka.value) return
  if (e.key === 'Escape') {
    terbuka.value = false
    return
  }
  if (e.key !== 'Tab') return
  const buttons = (e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('button:not(:disabled)')
  const first = buttons[0]
  const last = buttons[buttons.length - 1]
  if (e.shiftKey && document.activeElement === first) {
    e.preventDefault()
    last?.focus()
  } else if (!e.shiftKey && document.activeElement === last) {
    e.preventDefault()
    first?.focus()
  }
}
const menuPemilik = [
  { id: 'utama' as const, label: 'Dasbor', ikon: LayoutDashboard },
  { id: 'penjualan' as const, label: 'Penjualan', ikon: ShoppingCart },
  { id: 'kas' as const, label: 'Kas', ikon: Wallet },
  { id: 'stok' as const, label: 'Stok', ikon: Package },
  { id: 'kantor' as const, label: 'Kantor', ikon: Building2 },
]
const menuKelola = [
  { id: 'pengguna' as const, label: 'Pengguna', ikon: Users },
  { id: 'pengaturan' as const, label: 'Pengaturan usaha', ikon: Settings },
]
const menuAdmin = [
  { id: 'utama' as const, label: 'Tenant & serial', ikon: ShieldCheck },
  { id: 'admin-pengguna' as const, label: 'Pengguna', ikon: Users },
  { id: 'monitor-sinkron' as const, label: 'Monitor sinkron', ikon: RefreshCw },
  { id: 'audit' as const, label: 'Audit log', ikon: ScrollText },
  { id: 'landing' as const, label: 'Landing page', ikon: Globe },
]
const menu = computed(() => [
  ...(props.role === 'superadmin' ? menuAdmin : [...menuPemilik, ...(props.role === 'owner' && !props.impersonasi ? menuKelola : [])]).map((m) => ({ ...m, tid: `buka-${m.id}` })),
  { id: 'panduan' as const, label: 'Panduan', ikon: BookOpen, tid: 'buka-panduan' },
  ...(props.impersonasi ? [] : [{ id: 'sandi' as const, label: 'Ganti kata sandi', ikon: KeyRound, tid: 'buka-ganti-sandi' }]),
])

function pilih(h: Halaman) {
  emit('pilih', h)
  terbuka.value = false
}

async function keluar() {
  await api('/auth/logout', { method: 'POST' }).catch(() => {})
  emit('keluar')
}
</script>

<template>
  <div class="min-h-dvh bg-muted md:flex">
    <a href="#konten-panel" class="sr-only z-[60] rounded-lg bg-background p-3 focus:not-sr-only focus:fixed focus:top-2 focus:left-2">Lewati ke konten</a>
    <div v-if="terbuka" class="fixed inset-0 z-40 bg-black/40 md:hidden" aria-hidden="true" @click="terbuka = false"></div>
    <aside
      id="sidebar-panel"
      class="fixed inset-y-0 left-0 z-50 flex w-64 flex-col border-r bg-sidebar text-sidebar-foreground transition-[transform,width] motion-reduce:transition-none md:visible md:sticky md:top-0 md:h-dvh md:shrink-0 md:translate-x-0"
      :class="[terbuka ? 'visible translate-x-0' : 'invisible -translate-x-full', ciut ? 'md:w-[4.5rem]' : 'md:w-64']"
      aria-label="Navigasi panel"
      :role="terbuka ? 'dialog' : undefined"
      :aria-modal="terbuka || undefined"
      @keydown="tanganiMenu"
    >
      <div class="flex h-16 shrink-0 items-center justify-between gap-2 border-b px-4">
        <div class="flex items-center gap-2">
          <span class="grid size-9 shrink-0 place-items-center rounded-lg bg-accent text-accent-foreground"><Store :size="20" aria-hidden="true" /></span>
          <span class="font-bold tracking-tight" :class="ciut && 'md:sr-only'">UsahaKu</span>
        </div>
        <button ref="tutupMenu" type="button" class="rounded-lg p-2 hover:bg-accent md:hidden" aria-label="Tutup menu" @click="terbuka = false"><X :size="18" aria-hidden="true" /></button>
      </div>
      <nav class="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto p-3" aria-label="Menu utama">
        <p class="px-3 pt-2 pb-1 text-xs font-semibold text-muted-foreground" :class="ciut && 'md:sr-only'">{{ role === 'superadmin' ? 'Administrasi' : 'Ruang kerja' }}</p>
        <Button
          v-for="m in menu"
          :key="m.id"
          hierarchy="tertiary"
          :data-testid="m.tid"
          :aria-current="halaman === m.id ? 'page' : undefined"
          :aria-label="m.label"
          :title="ciut ? m.label : undefined"
          class="panel-tautan min-h-10 shrink-0"
          :class="[halaman === m.id && 'panel-tautan-aktif', ciut && 'md:justify-center']"
          @click="pilih(m.id)"
        >
          <component :is="m.ikon" :size="18" class="shrink-0" aria-hidden="true" />
          <span :class="ciut && 'md:sr-only'">{{ m.label }}</span>
        </Button>
      </nav>
      <div class="flex shrink-0 flex-col gap-2 border-t p-3">
        <div class="px-2 text-xs" :class="ciut && 'md:sr-only'">
          <p class="truncate font-semibold">{{ tenant ?? 'Superadmin' }}</p>
          <p class="mt-1 truncate text-muted-foreground">{{ email }}</p>
        </div>
        <Button hierarchy="tertiary" class="panel-tautan" :class="ciut && 'md:justify-center'" aria-label="Keluar" @click="keluar">
          <LogOut :size="18" class="shrink-0" aria-hidden="true" /><span :class="ciut && 'md:sr-only'">Keluar</span>
        </Button>
      </div>
    </aside>

    <div class="min-w-0 flex-1" :inert="terbuka || undefined">
      <header class="sticky top-0 z-30 flex h-16 items-center gap-3 border-b bg-background px-4 md:px-6">
        <button ref="tombolMenu" type="button" class="rounded-lg p-2 hover:bg-accent md:hidden" :aria-expanded="terbuka" aria-controls="sidebar-panel" aria-label="Buka menu" @click="terbuka = true"><Menu :size="20" aria-hidden="true" /></button>
        <button type="button" class="hidden rounded-lg p-2 hover:bg-accent md:inline-flex" :aria-label="ciut ? 'Lebarkan sidebar' : 'Ciutkan sidebar'" @click="ciut = !ciut">
          <PanelLeftOpen v-if="ciut" :size="20" aria-hidden="true" /><PanelLeftClose v-else :size="20" aria-hidden="true" />
        </button>
        <nav aria-label="Jejak halaman" class="flex min-w-0 flex-1 items-center gap-2 text-sm">
          <span class="hidden text-muted-foreground sm:inline">Panel</span>
          <ChevronRight :size="14" class="hidden text-muted-foreground sm:block" aria-hidden="true" />
          <span class="truncate font-semibold" aria-current="page">{{ menu.find((m) => m.id === halaman)?.label }}</span>
        </nav>
        <Badge variant="brand" size="sm">{{ namaPeran[role] }}</Badge>
      </header>
      <div id="konten-panel" class="panel-halaman" tabindex="-1"><slot /></div>
    </div>
  </div>
</template>

<style scoped>
.panel-tautan { justify-content: flex-start; gap: .75rem; }
.panel-tautan-aktif { background: var(--sidebar-accent); color: var(--sidebar-accent-foreground); }
@media (min-width: 768px) {
  .panel-tautan.md\:justify-center { justify-content: center; }
}
</style>
