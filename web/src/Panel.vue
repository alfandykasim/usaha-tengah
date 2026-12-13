<script setup lang="ts">
import { BookOpen, Building2, Globe, KeyRound, LayoutDashboard, LogOut, Menu, Package, ScrollText, Settings, Users, ShieldCheck, ShoppingCart, Wallet, X } from '@lucide/vue'
import { computed, ref } from 'vue'
import { api } from '@/lib/api'

export type Halaman = 'utama' | 'penjualan' | 'kas' | 'stok' | 'kantor' | 'audit' | 'landing' | 'pengguna' | 'admin-pengguna' | 'pengaturan' | 'panduan' | 'sandi'

const props = defineProps<{ role: 'owner' | 'manajer' | 'superadmin'; email: string; tenant: string | null; impersonasi: boolean; halaman: Halaman }>()
const emit = defineEmits<{ pilih: [Halaman]; keluar: [] }>()
const terbuka = ref(false) // laci sidebar di HP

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
  <div class="min-h-screen bg-muted/40 lg:grid lg:grid-cols-[16rem_1fr]">
    <!-- bilah atas HP -->
    <header class="sticky top-0 z-30 flex items-center justify-between border-b bg-background px-4 py-3 lg:hidden">
      <span class="font-semibold text-primary">UsahaKu</span>
      <button type="button" class="rounded-lg p-2 hover:bg-accent" aria-label="Buka menu" @click="terbuka = true"><Menu :size="20" aria-hidden="true" /></button>
    </header>
    <div v-if="terbuka" class="fixed inset-0 z-40 bg-black/40 lg:hidden" @click="terbuka = false"></div>

    <aside
      class="fixed inset-y-0 left-0 z-50 flex w-64 flex-col border-r bg-sidebar text-sidebar-foreground transition-transform lg:sticky lg:top-0 lg:h-screen lg:translate-x-0"
      :class="terbuka ? 'translate-x-0' : '-translate-x-full'"
      aria-label="Menu utama"
    >
      <div class="flex items-center justify-between px-5 py-5">
        <span class="text-lg font-bold text-primary">UsahaKu</span>
        <button type="button" class="rounded-lg p-1 hover:bg-accent lg:hidden" aria-label="Tutup menu" @click="terbuka = false"><X :size="18" aria-hidden="true" /></button>
      </div>
      <nav class="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto px-3">
        <button
          v-for="m in menu"
          :key="m.id"
          type="button"
          :data-testid="m.tid"
          :aria-current="halaman === m.id ? 'page' : undefined"
          class="flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition-colors"
          :class="halaman === m.id ? 'bg-sidebar-accent text-sidebar-accent-foreground' : 'hover:bg-sidebar-accent/60'"
          @click="pilih(m.id)"
        >
          <component :is="m.ikon" :size="18" aria-hidden="true" />{{ m.label }}
        </button>
      </nav>
      <div class="flex flex-col gap-2 border-t p-3">
        <div class="px-3 text-xs">
          <p class="truncate font-medium">{{ email }}</p>
          <p class="truncate text-muted-foreground">{{ tenant ?? 'Superadmin' }}</p>
        </div>
        <button type="button" class="flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium hover:bg-sidebar-accent/60" @click="keluar">
          <LogOut :size="18" aria-hidden="true" />Keluar
        </button>
      </div>
    </aside>

    <div class="min-w-0"><slot /></div>
  </div>
</template>
