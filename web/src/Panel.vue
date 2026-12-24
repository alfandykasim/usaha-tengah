<script setup lang="ts">
import SakelarTampilan from './components/SakelarTampilan.vue'
import { Download, Activity, Bell, ChartColumn, BellRing, BookOpen, Receipt, Cpu, History, ChevronRight, ChevronDown, Search, PanelLeftClose, PanelLeftOpen, Building2, Globe, KeyRound, LayoutDashboard, LogOut, Menu, RefreshCw, Package, ScrollText, Settings, Users, ShieldCheck, ShoppingCart, SlidersHorizontal, Tag, Contact, Database, Banknote, ShieldAlert, Truck, Shirt, BedDouble, Car, Timer, Lock, Coffee, CalendarClock, Wallet, X } from '@lucide/vue'
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { Badge, Button } from '@idds/vue'
import { version as versi } from '../package.json'
import MerekAplikasi from './components/MerekAplikasi.vue'
import { aplikasi } from '@/lib/aplikasi'
import { api } from '@/lib/api'
import { useLayout } from '@/lib/layout'
import { t } from '@/lib/tampilan'

export type Halaman = 'utama' | 'penjualan' | 'kas' | 'stok' | 'produk' | 'pelanggan' | 'data' | 'keuangan-data' | 'pembelian' | 'laundry' | 'kos' | 'booking' | 'jadwal-kerja' | 'absensi' | 'pesanan-pembelian' | 'promo' | 'member' | 'pinjaman-aset' | 'perhatian' | 'perhatian-usaha' | 'analisis' | 'sistem-log' | 'kantor' | 'keuangan' | 'akuntansi' | 'parkir' | 'rental' | 'loker' | 'fnb' | 'audit' | 'monitor-sinkron' | 'dasbor-admin' | 'perangkat' | 'riwayat-sinkron' | 'landing' | 'pembaruan' | 'pengguna' | 'admin-pengguna' | 'sistem' | 'aplikasi' | 'pengaturan' | 'panduan' | 'sandi'

const props = defineProps<{ role: 'owner' | 'manajer' | 'superadmin'; email: string; tenant: string | null; impersonasi: boolean; halaman: Halaman }>()
const emit = defineEmits<{ pilih: [Halaman]; keluar: [] }>()

// Desktop: sidebar tetap di kiri (bisa diciutkan). Mobile: bilah atas dengan tombol menu yang membuka laci.
// Isi halaman (slot) berada di posisi yang sama pada kedua template, jadi halaman, filter, dan isian
// yang belum disimpan tidak hilang saat layout beralih.
const { desktop } = useLayout()
const terbuka = ref(false) // laci menu di mobile
const ciut = ref(false) // sidebar ciut di desktop
const ringkas = computed(() => desktop.value && ciut.value)
const tombolMenu = ref<HTMLElement | null>(null)
const tutupMenu = ref<HTMLElement | null>(null)
const sidebar = ref<HTMLElement | null>(null)

// Laci tidak ada di desktop: tutup saat beralih ke desktop, fokus pindah ke menu halaman aktif.
watch(desktop, (d) => {
  if (d) terbuka.value = false
})

const namaPeran = { owner: 'Pemilik', manajer: 'Manajer', superadmin: 'Superadmin' }

watch(terbuka, async (buka) => {
  await nextTick()
  if (buka) tutupMenu.value?.focus()
  else if (desktop.value) sidebar.value?.querySelector<HTMLElement>('[aria-current=page]')?.focus()
  else tombolMenu.value?.focus()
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
  { id: 'produk' as const, label: 'Produk', ikon: Tag },
  { id: 'pelanggan' as const, label: 'Pelanggan', ikon: Contact },
  { id: 'keuangan-data' as const, label: 'Data keuangan', ikon: Banknote },
  { id: 'pembelian' as const, label: 'Pembelian', ikon: Truck },
  { id: 'pesanan-pembelian' as const, label: 'Pesanan pembelian', ikon: Truck },
  { id: 'laundry' as const, label: 'Laundry', ikon: Shirt },
  { id: 'parkir' as const, label: 'Parkiran', ikon: Car },
  { id: 'rental' as const, label: 'Rental waktu', ikon: Timer },
  { id: 'loker' as const, label: 'Loker', ikon: Lock },
  { id: 'fnb' as const, label: 'Warung & Kafe', ikon: Coffee },
  { id: 'kos' as const, label: 'Kos dan sewa', ikon: BedDouble },
  { id: 'absensi' as const, label: 'Absensi dan gaji', ikon: Users },
  { id: 'member' as const, label: 'Member', ikon: Contact },
  { id: 'promo' as const, label: 'Promo', ikon: Tag },
  { id: 'pinjaman-aset' as const, label: 'Pinjaman dan aset', ikon: Banknote },
  { id: 'jadwal-kerja' as const, label: 'Jadwal kerja', ikon: CalendarClock },
  { id: 'booking' as const, label: 'Booking', ikon: CalendarClock },
  { id: 'data' as const, label: 'Semua data', ikon: Database },
  { id: 'keuangan' as const, label: 'Laporan keuangan', ikon: Receipt },
  { id: 'akuntansi' as const, label: 'Jurnal umum', ikon: BookOpen },
  { id: 'analisis' as const, label: 'Analisis', ikon: ChartColumn },
  { id: 'perhatian-usaha' as const, label: 'Perlu perhatian', ikon: BellRing },
  { id: 'kantor' as const, label: 'Kantor', ikon: Building2 },
]
const menuKelola = [
  { id: 'pengguna' as const, label: 'Pengguna', ikon: Users },
  { id: 'pengaturan' as const, label: 'Pengaturan usaha', ikon: Settings },
]
const menuAplikasi = [{ id: 'aplikasi' as const, label: 'Pengaturan aplikasi', ikon: SlidersHorizontal }]
const menuAdmin = [
  { id: 'dasbor-admin' as const, label: 'Dasbor', ikon: LayoutDashboard },
  { id: 'utama' as const, label: 'Tenant', ikon: ShieldCheck },
  { id: 'admin-pengguna' as const, label: 'Pengguna', ikon: Users },
  { id: 'monitor-sinkron' as const, label: 'Monitor sinkron', ikon: RefreshCw },
  { id: 'perhatian' as const, label: 'Perlu perhatian', ikon: ShieldAlert },
  { id: 'riwayat-sinkron' as const, label: 'Riwayat sinkron', ikon: History },
  { id: 'perangkat' as const, label: 'Perangkat sinkron', ikon: Cpu },
  { id: 'audit' as const, label: 'Audit log', ikon: ScrollText },
  { id: 'landing' as const, label: 'Landing page', ikon: Globe },
  { id: 'pembaruan' as const, label: 'Pembaruan aplikasi', ikon: Download },
  { id: 'sistem-log' as const, label: 'Sistem & log', ikon: Activity },
  { id: 'sistem' as const, label: 'Pengaturan sistem', ikon: Settings },
]
const menu = computed(() => [
  ...(props.role === 'superadmin' ? menuAdmin : [...menuPemilik, ...(props.role === 'owner' && !props.impersonasi ? menuKelola : []), ...menuAplikasi]).map((m) => ({ ...m, tid: `buka-${m.id}` })),
  { id: 'panduan' as const, label: 'Panduan', ikon: BookOpen, tid: 'buka-panduan' },
  ...(props.impersonasi ? [] : [{ id: 'sandi' as const, label: 'Keamanan akun', ikon: KeyRound, tid: 'buka-ganti-sandi' }]),
])
// Empat menu pertama jadi tab bawah; sisanya (Pengaturan, Panduan, Ganti sandi, Keluar) di laci Lainnya.
const tabBawah = computed(() => menu.value.slice(0, 4))
// Menu pemilik dikelompokkan (usulan desain #186): Dasbor dan Perlu perhatian di atas, sisanya enam kelompok lipat;
// hanya kelompok halaman aktif yang terbuka. Superadmin tetap satu daftar. Menu yang belum dipetakan masuk "Data & Sistem".
const KELOMPOK: [string, Halaman[]][] = [
  ['Penjualan & Kas', ['penjualan', 'kas', 'pelanggan', 'member', 'promo']],
  ['Stok & Pembelian', ['produk', 'stok', 'pembelian', 'pesanan-pembelian']],
  ['Layanan', ['parkir', 'rental', 'loker', 'fnb', 'laundry', 'kos', 'booking']],
  ['Keuangan', ['keuangan', 'akuntansi', 'keuangan-data', 'pinjaman-aset', 'analisis']],
  ['Tim', ['absensi', 'jadwal-kerja', 'pengguna']],
  ['Data & Sistem', ['data', 'kantor', 'pengaturan', 'aplikasi', 'panduan', 'sandi']],
]
const ATAS: Halaman[] = ['utama', 'perhatian-usaha']
type ItemMenu = (typeof menu.value)[number]
const cari = ref('')
const kelompokDari = (h: string) => KELOMPOK.find(([, ids]) => ids.includes(h as Halaman))?.[0] ?? (ATAS.includes(h as Halaman) ? '' : 'Data & Sistem')
const buka = ref(kelompokDari(props.halaman))
watch(() => props.halaman, (h) => (buka.value = kelompokDari(h)))
const bagian = computed<{ nama: string; item: ItemMenu[] }[]>(() => {
  const semua = menu.value
  const q = cari.value.trim().toLowerCase()
  if (q) return [{ nama: '', item: semua.filter((m) => t(m.label).toLowerCase().includes(q)) }]
  if (props.role === 'superadmin') return [{ nama: '', item: semua }]
  const pakai = new Set<string>()
  const ambil = (ids: string[]) => semua.filter((m) => ids.includes(m.id) && !pakai.has(m.id) && pakai.add(m.id))
  const atas = ambil(ATAS)
  const grup = KELOMPOK.map(([nama, ids]) => ({ nama, item: ambil(ids) }))
  grup[grup.length - 1]!.item.push(...semua.filter((m) => !pakai.has(m.id)))
  return [{ nama: '', item: atas }, ...grup.filter((g) => g.item.length)]
})
const judul = computed(() => t(menu.value.find((m) => m.id === props.halaman)?.label ?? ''))

function pilih(h: Halaman) {
  emit('pilih', h)
  terbuka.value = false
}

// Lonceng pemilik/manajer: jumlah catatan Perlu perhatian, dihitung saat panel dibuka dan saat halamannya dibuka.
const jumlahPerhatian = ref(0)
function hitungPerhatian() {
  if (props.role === 'superadmin') return
  api<unknown>('/laporan/perhatian')
    .then((d) => (jumlahPerhatian.value = Array.isArray(d) ? d.length : 0))
    .catch(() => {})
}
onMounted(hitungPerhatian)
watch(() => props.halaman, (h) => h === 'perhatian-usaha' && hitungPerhatian())
const labelLonceng = computed(() => (jumlahPerhatian.value ? t('Perlu perhatian: {n} catatan', { n: jumlahPerhatian.value }) : t('Perlu perhatian: tidak ada catatan')))

async function keluar() {
  await api('/auth/logout', { method: 'POST' }).catch(() => {})
  emit('keluar')
}
</script>

<template>
  <div class="min-h-dvh bg-muted" :class="desktop && 'flex'" :data-tata="desktop ? 'desktop' : 'mobile'">
    <a href="#konten-panel" class="sr-only z-[60] rounded-lg bg-background p-3 focus:not-sr-only focus:fixed focus:top-2 focus:left-2">{{ t('Lewati ke konten') }}</a>
    <div v-if="!desktop && terbuka" class="fixed inset-0 z-40 bg-black/40" aria-hidden="true" @click="terbuka = false"></div>
    <aside
      id="sidebar-panel"
      ref="sidebar"
      class="flex flex-col border-r bg-sidebar text-sidebar-foreground"
      :class="desktop
        ? ['sticky top-0 h-dvh shrink-0 transition-[width] motion-reduce:transition-none', ciut ? 'w-[4.5rem]' : 'w-64']
        : ['fixed inset-y-0 left-0 z-50 w-72 max-w-[85vw] transition-transform motion-reduce:transition-none', terbuka ? 'visible translate-x-0' : 'invisible -translate-x-full']"
      :aria-label="t('Navigasi panel')"
      :role="terbuka ? 'dialog' : undefined"
      :aria-modal="terbuka || undefined"
      @keydown="tanganiMenu"
    >
      <div class="flex h-16 shrink-0 items-center justify-between gap-2 border-b px-4">
        <div class="flex items-center gap-2">
          <MerekAplikasi kotak="aksen" :tanpa-nama="ringkas" class="font-bold tracking-tight" />
        </div>
        <button v-if="!desktop" ref="tutupMenu" type="button" class="grid size-11 place-items-center rounded-lg hover:bg-accent" :aria-label="t('Tutup menu')" @click="terbuka = false"><X :size="18" aria-hidden="true" /></button>
      </div>
      <nav class="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto p-3" :aria-label="t('Menu utama')">
        <p class="px-3 pt-2 pb-1 text-xs font-semibold text-muted-foreground" :class="ringkas && 'sr-only'">{{ t(role === 'superadmin' ? 'Administrasi' : 'Ruang kerja') }}</p>
        <div v-if="role !== 'superadmin'" class="relative px-1 pb-1" :class="ringkas && 'hidden'">
          <Search :size="16" class="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <input v-model="cari" type="search" :aria-label="t('Cari menu')" :placeholder="t('Cari menu')" class="h-10 w-full rounded-lg border bg-background pr-3 pl-9 text-sm" data-testid="cari-menu">
        </div>
        <template v-for="b in bagian" :key="b.nama || 'atas'">
          <button
            v-if="b.nama && !ringkas && !cari"
            type="button"
            class="flex min-h-11 shrink-0 items-center justify-between rounded-lg px-3 text-xs font-semibold tracking-wide text-muted-foreground uppercase hover:bg-accent"
            :aria-expanded="buka === b.nama"
            :data-testid="`kelompok-${b.nama}`"
            @click="buka = buka === b.nama ? '' : b.nama"
          >
            <span>{{ t(b.nama) }}</span>
            <ChevronDown :size="16" class="transition-transform motion-reduce:transition-none" :class="buka === b.nama && 'rotate-180'" aria-hidden="true" />
          </button>
          <div v-show="!b.nama || ringkas || cari || buka === b.nama" class="flex flex-col gap-1" :class="b.nama && !ringkas && !cari && 'pl-2'">
            <Button
              v-for="m in b.item"
              :key="m.id"
              hierarchy="tertiary"
              :data-testid="m.tid"
              :aria-current="halaman === m.id ? 'page' : undefined"
              :aria-label="t(m.label)"
              :title="ringkas ? t(m.label) : undefined"
              class="panel-tautan shrink-0"
              :class="[desktop ? 'min-h-10' : 'min-h-11', halaman === m.id && 'panel-tautan-aktif', ringkas && 'panel-tautan-ringkas']"
              @click="pilih(m.id)"
            >
              <component :is="m.ikon" :size="18" class="shrink-0" aria-hidden="true" />
              <span :class="ringkas && 'sr-only'">{{ t(m.label) }}</span>
              <span v-if="m.id === 'perhatian-usaha' && jumlahPerhatian" class="ml-auto rounded-full bg-red-600 px-2 text-xs font-semibold text-white" :class="ringkas && 'sr-only'">{{ jumlahPerhatian }}</span>
            </Button>
          </div>
        </template>
      </nav>
      <div class="flex shrink-0 flex-col gap-2 border-t p-3">
        <div class="px-2 text-xs" :class="ringkas && 'sr-only'">
          <p class="truncate font-semibold">{{ tenant ?? t('Superadmin') }}</p>
          <p class="mt-1 truncate text-muted-foreground">{{ email }}</p>
        </div>
        <Button hierarchy="tertiary" class="panel-tautan" :class="[!desktop && 'min-h-11', ringkas && 'panel-tautan-ringkas']" :aria-label="t('Keluar')" @click="keluar">
          <LogOut :size="18" class="shrink-0" aria-hidden="true" /><span :class="ringkas && 'sr-only'">{{ t('Keluar') }}</span>
        </Button>
        <p class="px-2 text-xs text-muted-foreground" :class="ringkas && 'sr-only'" data-testid="versi">{{ t('Versi') }} {{ versi }}</p>
      </div>
    </aside>

    <div class="min-w-0 flex-1" :inert="terbuka || undefined">
      <header v-if="desktop" class="sticky top-0 z-30 flex h-16 items-center gap-3 border-b bg-background px-6" data-testid="bilah-desktop">
        <button type="button" class="inline-flex rounded-lg p-2 hover:bg-accent" :aria-label="t(ciut ? 'Lebarkan sidebar' : 'Ciutkan sidebar')" @click="ciut = !ciut">
          <PanelLeftOpen v-if="ciut" :size="20" aria-hidden="true" /><PanelLeftClose v-else :size="20" aria-hidden="true" />
        </button>
        <nav :aria-label="t('Jejak halaman')" class="flex min-w-0 flex-1 items-center gap-2 text-sm">
          <span class="text-muted-foreground">{{ t('Panel') }}</span>
          <ChevronRight :size="14" class="text-muted-foreground" aria-hidden="true" />
          <span class="truncate font-semibold" aria-current="page">{{ judul }}</span>
        </nav>
        <button v-if="role !== 'superadmin'" type="button" class="relative inline-flex rounded-lg p-2 hover:bg-accent" :aria-label="labelLonceng" :title="labelLonceng" data-testid="lonceng" @click="pilih('perhatian-usaha')">
          <Bell :size="20" aria-hidden="true" />
          <span v-if="jumlahPerhatian" class="absolute -top-0.5 -right-0.5 grid h-5 min-w-5 place-items-center rounded-full bg-red-600 px-1 text-[11px] font-bold text-white" aria-hidden="true">{{ jumlahPerhatian > 99 ? '99+' : jumlahPerhatian }}</span>
        </button>
        <SakelarTampilan />
        <Badge variant="brand" size="sm">{{ t(namaPeran[role]) }}</Badge>
      </header>
      <header v-else class="sticky top-0 z-30 flex h-14 items-center gap-2 border-b bg-background px-4" data-testid="bilah-mobile">
        <p class="min-w-0 flex-1 truncate font-semibold" data-testid="judul-halaman">{{ judul }}</p>
        <button v-if="role !== 'superadmin'" type="button" class="relative grid size-11 shrink-0 place-items-center rounded-lg hover:bg-accent" :aria-label="labelLonceng" data-testid="lonceng" @click="pilih('perhatian-usaha')">
          <Bell :size="20" aria-hidden="true" />
          <span v-if="jumlahPerhatian" class="absolute top-1 right-1 grid h-5 min-w-5 place-items-center rounded-full bg-red-600 px-1 text-[11px] font-bold text-white" aria-hidden="true">{{ jumlahPerhatian > 99 ? '99+' : jumlahPerhatian }}</span>
        </button>
        <SakelarTampilan />
        <Badge variant="brand" size="sm" class="mr-2 shrink-0">{{ t(namaPeran[role]) }}</Badge>
      </header>
      <slot name="spanduk" />
      <div class="mb-4 hidden border-b pb-3 print:block" data-testid="kop-cetak">
        <p class="text-lg font-bold">{{ tenant ?? aplikasi.nama }}</p>
        <p class="text-xs">Dicetak {{ new Date().toLocaleString('id-ID', { dateStyle: 'long', timeStyle: 'short' }) }}</p>
      </div>
      <div id="konten-panel" class="panel-halaman" :class="!desktop && 'pb-24'" tabindex="-1"><slot /></div>
    </div>
    <!-- Mobile (gaya PWA): menu utama di bawah layar; sisanya lewat tab Lainnya yang membuka laci. -->
    <nav v-if="!desktop" class="fixed inset-x-0 bottom-0 z-30 flex border-t bg-background pb-[env(safe-area-inset-bottom)]" :aria-label="t('Menu bawah')" data-testid="menu-bawah" :inert="terbuka || undefined">
      <button
        v-for="m in tabBawah"
        :key="m.id"
        type="button"
        :data-testid="`tab-${m.id}`"
        :aria-current="halaman === m.id ? 'page' : undefined"
        class="flex min-h-14 min-w-0 flex-1 flex-col items-center justify-center gap-0.5 px-1 text-[11px] font-medium"
        :class="halaman === m.id ? 'text-primary' : 'text-muted-foreground'"
        @click="pilih(m.id)"
      >
        <component :is="m.ikon" :size="22" aria-hidden="true" /><span class="max-w-full truncate">{{ t(m.label) }}</span>
      </button>
      <button ref="tombolMenu" type="button" class="flex min-h-14 min-w-0 flex-1 flex-col items-center justify-center gap-0.5 px-1 text-[11px] font-medium text-muted-foreground" :aria-expanded="terbuka" aria-controls="sidebar-panel" :aria-label="t('Buka menu')" @click="terbuka = true">
        <Menu :size="22" aria-hidden="true" /><span>{{ t('Lainnya') }}</span>
      </button>
    </nav>
  </div>
</template>

<style scoped>
.panel-tautan { justify-content: flex-start; gap: .75rem; }
.panel-tautan-ringkas { justify-content: center; }
.panel-tautan-aktif { background: var(--sidebar-accent); color: var(--sidebar-accent-foreground); }
</style>
