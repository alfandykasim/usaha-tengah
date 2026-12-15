<script setup lang="ts">
import { version as versi } from '../package.json'
import { ArrowRight, BarChart3, Building2, Check, BedDouble, CalendarClock, CloudOff, HelpCircle, Home, Layers, Mail, Menu, MessageCircle, Package, RefreshCw, Shirt, ShoppingCart, Store, Tag, Wallet } from '@lucide/vue'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { Accordion, Badge, Button } from '@idds/vue'
import Lembar from './Lembar.vue'
import { api } from '@/lib/api'
import { useLayout } from '@/lib/layout'
import { BAWAAN, kosong, type Konten, tautanWa } from '@/lib/landing'

defineEmits<{ masuk: [] }>()

// Gagal memuat konfigurasi → tetap tampil dengan teks bawaan (docs/api/landing.md).
const k = ref<Konten>(kosong())
onMounted(async () => {
  k.value = { ...kosong(), ...(await api<Konten>('/landing').catch(() => kosong())) }
})

const { desktop } = useLayout()
const IKON = [CloudOff, RefreshCw, BarChart3, Building2]
const LAPORAN = [
  { nama: 'Penjualan', ikon: BarChart3, keterangan: 'Omzet dan transaksi' },
  { nama: 'Kas', ikon: Wallet, keterangan: 'Kas masuk dan keluar' },
  { nama: 'Stok', ikon: Package, keterangan: 'Barang dan stok menipis' },
  { nama: 'Kantor', ikon: Building2, keterangan: 'Status sinkronisasi' },
]
const judul = computed(() => k.value.judul || BAWAAN.judul)
const subjudul = computed(() => k.value.subjudul || BAWAAN.subjudul)
const fitur = computed(() => (k.value.fitur.length ? k.value.fitur : BAWAAN.fitur).map((f, i) => ({ ...f, ikon: IKON[i % IKON.length] })))
const langkah = computed(() => (k.value.langkah.length ? k.value.langkah : BAWAAN.langkah))
const adaKontak = computed(() => k.value.whatsapp || k.value.email)
// Bagian yang tampil saja yang masuk navigasi.
const bagian = computed(() => [
  { id: 'fitur', label: 'Fitur', ikon: Layers },
  { id: 'usaha', label: 'Untuk usaha', ikon: Store },
  { id: 'cara', label: 'Cara kerja', ikon: RefreshCw },
  ...(k.value.paket.length ? [{ id: 'harga', label: 'Harga', ikon: Tag }] : []),
  ...(k.value.faq.length ? [{ id: 'faq', label: 'Pertanyaan umum', ikon: HelpCircle }] : []),
  ...(adaKontak.value ? [{ id: 'kontak', label: 'Kontak', ikon: Mail }] : []),
])
// Mobile (gaya PWA): tab bawah untuk bagian utama, sisanya lewat laci Menu.
const tabBawah = computed(() => bagian.value.filter((b) => ['fitur', 'cara', 'harga', 'faq'].includes(b.id)).slice(0, 3))
const USAHA = [
  { nama: 'Toko & kasir', ikon: ShoppingCart, isi: 'Penjualan, kas, dan stok barang tiap hari.' },
  { nama: 'Laundry', ikon: Shirt, isi: 'Cucian berjalan dan upah borongan.' },
  { nama: 'Kos & sewa', ikon: BedDouble, isi: 'Tagihan sewa dan penerimaan per bulan.' },
  { nama: 'Booking', ikon: CalendarClock, isi: 'Jadwal hari ini dan pemasukan sesi.' },
]
// Muncul pelan saat digulir ke layar; tanpa IntersectionObserver langsung tampil (gerak dimatikan oleh CSS bila diminta pengguna).
const vMuncul = {
  mounted(el: HTMLElement) {
    el.classList.add('muncul')
    if (typeof IntersectionObserver === 'undefined') return el.classList.add('terlihat')
    const o = new IntersectionObserver(([e]) => {
      if (!e?.isIntersecting) return
      el.classList.add('terlihat')
      o.disconnect()
    }, { threshold: 0.12 })
    o.observe(el)
  },
}
// Parallax hero (desktop) dan header yang mengecil: satu pendengar gulir, dibatasi per frame.
const tergulir = ref(false)
const hero = ref<HTMLElement>()
let rafGulir = 0
function gulir() {
  if (rafGulir) return
  rafGulir = requestAnimationFrame(() => {
    rafGulir = 0
    const y = window.scrollY
    tergulir.value = y > 8
    hero.value?.style.setProperty('--geser', String(Math.min(y, 700)))
  })
}
onMounted(() => window.addEventListener('scroll', gulir, { passive: true }))
onBeforeUnmount(() => {
  window.removeEventListener('scroll', gulir)
  cancelAnimationFrame(rafGulir)
})
const BATANG = [38, 62, 48, 80, 66, 92, 74] // data contoh pada pratinjau
const aktif = ref('')
let pengamat: IntersectionObserver | null = null
async function amati() {
  pengamat?.disconnect()
  if (typeof IntersectionObserver === 'undefined') return
  await nextTick()
  pengamat = new IntersectionObserver(
    (es) => es.forEach((e) => e.isIntersecting && (aktif.value = e.target.id)),
    { rootMargin: '-30% 0px -60% 0px' },
  )
  for (const b of bagian.value) {
    const el = document.getElementById(b.id)
    if (el) pengamat.observe(el)
  }
}
watch(bagian, amati)
onMounted(amati)
onBeforeUnmount(() => pengamat?.disconnect())

// Mobile: daftar bagian dibuka di panel terpisah; panel ditutup bila layout beralih ke desktop.
const bukaMenu = ref(false)
watch(desktop, (d) => {
  if (d) bukaMenu.value = false
})
function lompat(id: string) {
  bukaMenu.value = false
  // Setelah panel tertutup (dan fokus kembali ke tombolnya), pindahkan fokus ke bagian tujuan.
  setTimeout(() => {
    const el = document.getElementById(id)
    el?.scrollIntoView?.({ block: 'start' })
    el?.focus({ preventScroll: true })
    history.replaceState?.(null, '', `#${id}`)
  })
}
</script>

<template>
  <div class="min-h-screen bg-background" :class="!desktop && 'pb-20'" :data-tata="desktop ? 'desktop' : 'mobile'">
    <header class="sticky top-0 z-20 border-b bg-background/90 backdrop-blur transition-shadow" :class="tergulir && 'shadow-md'">
      <div v-if="desktop" class="mx-auto flex max-w-7xl items-center justify-between gap-6 px-8 transition-[height] duration-300" :class="tergulir ? 'h-14' : 'h-16'">
        <a href="#" class="flex items-center gap-2 font-bold tracking-tight" aria-label="UsahaKu, halaman depan">
          <span class="grid size-8 place-items-center rounded-lg bg-primary text-primary-foreground"><Store :size="18" aria-hidden="true" /></span> UsahaKu
        </a>
        <nav aria-label="Navigasi situs" class="flex items-center gap-1">
          <a v-for="b in bagian" :key="b.id" :href="`#${b.id}`" class="rounded-lg px-3 py-2 text-sm font-medium text-muted-foreground hover:bg-accent hover:text-accent-foreground" :class="aktif === b.id && 'bg-accent text-accent-foreground'" :aria-current="aktif === b.id ? 'location' : undefined">{{ b.label }}</a>
          <Button data-testid="masuk" size="sm" class="ml-3" @click="$emit('masuk')">Masuk</Button>
        </nav>
      </div>
      <div v-else class="flex h-14 items-center justify-between gap-2 px-4">
        <a href="#" class="flex min-h-11 items-center gap-2 font-bold tracking-tight" aria-label="UsahaKu, halaman depan">
          <span class="grid size-8 place-items-center rounded-lg bg-primary text-primary-foreground"><Store :size="18" aria-hidden="true" /></span> UsahaKu
        </a>
        <Button data-testid="masuk" size="sm" @click="$emit('masuk')">Masuk</Button>
      </div>
    </header>

    <!-- Mobile: bilah tab bawah. Tab Menu membuka laci berisi semua bagian dan kontak. -->
    <nav v-if="!desktop" class="fixed inset-x-0 bottom-0 z-30 flex border-t bg-background pb-[env(safe-area-inset-bottom)]" aria-label="Menu bawah" data-testid="menu-bawah" :inert="bukaMenu || undefined">
      <a href="#" class="flex min-h-14 flex-1 flex-col items-center justify-center gap-0.5 text-[11px] font-medium" :class="aktif === '' ? 'text-primary' : 'text-muted-foreground'" @click="aktif = ''"><Home :size="22" aria-hidden="true" /><span>Beranda</span></a>
      <a v-for="b in tabBawah" :key="b.id" :href="`#${b.id}`" :data-testid="`tab-${b.id}`" class="flex min-h-14 min-w-0 flex-1 flex-col items-center justify-center gap-0.5 px-1 text-[11px] font-medium" :class="aktif === b.id ? 'text-primary' : 'text-muted-foreground'" :aria-current="aktif === b.id ? 'location' : undefined" @click.prevent="lompat(b.id)">
        <component :is="b.ikon" :size="22" aria-hidden="true" /><span class="max-w-full truncate">{{ b.label }}</span>
      </a>
      <button type="button" class="flex min-h-14 flex-1 flex-col items-center justify-center gap-0.5 text-[11px] font-medium text-muted-foreground" aria-label="Buka menu bagian" :aria-expanded="bukaMenu" data-testid="buka-bagian" @click="bukaMenu = true"><Menu :size="22" aria-hidden="true" /><span>Menu</span></button>
    </nav>

    <Lembar v-if="!desktop && bukaMenu" judul="Menu" cadangan="[data-testid=buka-bagian]" @tutup="bukaMenu = false">
      <nav aria-label="Navigasi situs" class="flex flex-col gap-4">
        <ul class="flex flex-col gap-1">
          <li v-for="b in bagian" :key="b.id">
            <a :href="`#${b.id}`" class="flex min-h-12 items-center gap-3 rounded-xl px-3 font-medium hover:bg-accent" :class="aktif === b.id && 'bg-accent text-accent-foreground'" @click.prevent="lompat(b.id)"><component :is="b.ikon" :size="20" class="shrink-0 text-primary" aria-hidden="true" />{{ b.label }}</a>
          </li>
        </ul>
        <Button size="lg" class="w-full" :suffix-icon="ArrowRight" @click="bukaMenu = false; $emit('masuk')">Masuk ke laporan</Button>
        <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp)" class="flex min-h-12 items-center justify-center gap-2 rounded-xl border font-semibold"><MessageCircle :size="18" aria-hidden="true" />WhatsApp</a>
      </nav>
    </Lembar>

    <main>
      <section ref="hero" class="relative overflow-hidden border-b bg-accent/40">
        <div class="parallax pointer-events-none absolute -top-24 -right-24 size-96 rounded-full bg-primary/15 blur-3xl" style="--laju:.12" aria-hidden="true"></div>
        <div class="parallax pointer-events-none absolute -bottom-32 -left-20 size-80 rounded-full bg-primary/10 blur-3xl" style="--laju:-.08" aria-hidden="true"></div>
        <div class="relative mx-auto grid max-w-7xl items-center" :class="desktop ? 'grid-cols-[1.05fr_1fr] gap-14 px-8 py-24' : 'gap-8 px-4 py-10'">
          <div>
            <h1 class="max-w-[18ch] font-bold leading-[1.06] tracking-tight text-balance" :class="desktop ? 'text-5xl xl:text-6xl' : 'text-4xl wrap-anywhere'">{{ judul }}</h1>
            <p class="mt-5 max-w-lg leading-relaxed text-muted-foreground" :class="desktop ? 'text-lg' : 'text-base'">{{ subjudul }}</p>
            <div class="mt-8 flex items-center gap-4" :class="desktop ? 'flex-wrap' : 'flex-col items-stretch'">
              <Button size="lg" class="min-h-12" :suffix-icon="ArrowRight" @click="$emit('masuk')">Masuk ke laporan</Button>
              <a :href="k.paket.length ? '#harga' : '#fitur'" class="inline-flex min-h-12 items-center justify-center rounded-lg px-2 text-sm font-semibold text-accent-foreground hover:underline" :class="!desktop && 'border bg-background'">{{ k.paket.length ? 'Lihat harga' : 'Jelajahi fitur' }}</a>
            </div>
            <ul class="mt-8 flex flex-wrap gap-2" aria-label="Keunggulan">
              <li v-for="f in fitur.slice(0, 3)" :key="f.judul" class="flex items-center gap-1.5 rounded-full border bg-background px-3 py-1.5 text-xs font-medium"><Check :size="14" class="text-primary" aria-hidden="true" />{{ f.judul }}</li>
            </ul>
          </div>
          <!-- Pratinjau laporan: contoh tampilan, bukan data nyata. -->
          <div class="parallax mx-auto w-full" style="--laju:-.06" :class="desktop ? 'max-w-lg' : 'max-w-sm'" data-testid="pratinjau">
            <div class="rounded-[1.75rem] border bg-background p-3 shadow-[0_24px_60px_-20px_rgb(80_36_107/0.35)]">
              <div class="overflow-hidden rounded-2xl border bg-muted/50">
                <div class="flex items-center justify-between gap-2 border-b bg-background px-4 py-3">
                  <span class="flex items-center gap-2 text-sm font-semibold"><Store :size="16" class="text-primary" aria-hidden="true" /> Laporan usaha</span>
                  <Badge variant="brand" size="sm">Semua kantor</Badge>
                </div>
                <div class="flex flex-col gap-3 p-4">
                  <div class="kartu p-4">
                    <p class="text-xs text-muted-foreground">Penjualan 7 hari terakhir</p>
                    <div class="mt-3 flex h-24 items-end gap-2" aria-hidden="true">
                      <span v-for="(b, i) in BATANG" :key="i" class="flex-1 rounded-t-md bg-primary/80" :class="i === 5 && '!bg-primary'" :style="{ height: `${b}%` }"></span>
                    </div>
                  </div>
                  <div class="grid grid-cols-2 gap-3">
                    <div v-for="l in LAPORAN" :key="l.nama" class="kartu flex items-center gap-2.5 p-3">
                      <span class="shrink-0 rounded-lg bg-accent p-2 text-accent-foreground"><component :is="l.ikon" :size="16" aria-hidden="true" /></span>
                      <div class="min-w-0"><p class="text-sm font-semibold">{{ l.nama }}</p><p class="truncate text-xs text-muted-foreground">{{ l.keterangan }}</p></div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      <section id="fitur" tabindex="-1" aria-labelledby="fitur-judul" class="mx-auto max-w-7xl scroll-mt-16 outline-none" :class="desktop ? 'px-8 py-20' : 'px-4 py-14'">
        <h2 v-muncul id="fitur-judul" class="max-w-xl font-bold tracking-tight text-balance" :class="desktop ? 'text-4xl' : 'text-3xl'">Semua yang pemilik usaha perlu lihat</h2>
        <p class="mt-3 max-w-xl text-muted-foreground">Kasir tetap jalan tanpa internet. Laporan tersedia online kapan saja.</p>
        <ul v-muncul class="mt-10 grid gap-4" :class="desktop ? 'grid-cols-4' : 'grid-cols-1'">
          <li v-for="(f, i) in fitur" :key="f.judul" class="angkat flex flex-col gap-3 rounded-2xl border p-6" :class="[i === 0 ? (desktop ? 'col-span-2 row-span-1 bg-primary text-primary-foreground' : 'bg-primary text-primary-foreground') : 'bg-card', desktop && i === 1 && 'col-span-2']">
            <span class="grid size-11 place-items-center rounded-xl" :class="i === 0 ? 'bg-primary-foreground/15' : 'bg-accent text-accent-foreground'"><component :is="f.ikon" :size="22" aria-hidden="true" /></span>
            <h3 class="text-lg font-semibold">{{ f.judul }}</h3>
            <p class="text-sm leading-relaxed" :class="i === 0 ? 'text-primary-foreground/90' : 'text-muted-foreground'">{{ f.isi }}</p>
          </li>
        </ul>
      </section>

      <section id="usaha" tabindex="-1" aria-labelledby="usaha-judul" data-testid="usaha" class="mx-auto max-w-7xl scroll-mt-16 outline-none" :class="desktop ? 'px-8 py-20' : 'px-4 py-14'">
        <h2 v-muncul id="usaha-judul" class="max-w-xl font-bold tracking-tight text-balance" :class="desktop ? 'text-4xl' : 'text-3xl'">Untuk usaha apa saja</h2>
        <ul v-muncul class="mt-10 grid gap-4" :class="desktop ? 'grid-cols-4' : 'grid-cols-1'">
          <li v-for="u in USAHA" :key="u.nama" class="angkat flex flex-col gap-3 rounded-2xl border bg-card p-6">
            <span class="grid size-11 place-items-center rounded-xl bg-accent text-accent-foreground"><component :is="u.ikon" :size="22" aria-hidden="true" /></span>
            <h3 class="text-lg font-semibold">{{ u.nama }}</h3>
            <p class="text-sm leading-relaxed text-muted-foreground">{{ u.isi }}</p>
          </li>
        </ul>
      </section>

      <section id="cara" tabindex="-1" aria-labelledby="cara-judul" class="scroll-mt-16 bg-muted/50 outline-none">
        <div class="mx-auto max-w-7xl" :class="desktop ? 'px-8 py-20' : 'px-4 py-14'">
          <h2 v-muncul id="cara-judul" class="font-bold tracking-tight" :class="desktop ? 'text-4xl' : 'text-3xl'">Cara kerja</h2>
          <ol v-muncul class="mt-10 grid gap-6" :class="desktop ? 'grid-cols-3' : 'grid-cols-1'">
            <li v-for="(l, i) in langkah" :key="l" class="relative flex gap-4" :class="desktop && 'flex-col'">
              <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-primary text-lg font-bold text-primary-foreground">{{ i + 1 }}</span>
              <span v-if="desktop && i < langkah.length - 1" class="absolute top-5 left-14 -right-4 h-px border-t-2 border-dashed border-primary/30" aria-hidden="true"></span>
              <p class="text-lg font-semibold leading-snug">{{ l }}</p>
            </li>
          </ol>
        </div>
      </section>

      <section v-if="k.paket.length" id="harga" tabindex="-1" aria-labelledby="harga-judul" data-testid="harga" class="mx-auto max-w-7xl scroll-mt-16 outline-none" :class="desktop ? 'px-8 py-20' : 'px-4 py-14'">
        <h2 v-muncul id="harga-judul" class="font-bold tracking-tight" :class="desktop ? 'text-4xl' : 'text-3xl'">Harga</h2>
        <ul v-muncul class="mt-10 gap-5" :class="desktop ? 'grid grid-cols-[repeat(auto-fit,minmax(16rem,1fr))]' : 'flex flex-col'">
          <li v-for="p in k.paket" :key="p.nama" class="angkat flex flex-col gap-5 rounded-2xl border p-7" :class="p.sorot ? 'border-primary bg-accent/60 shadow-[0_20px_50px_-24px_rgb(80_36_107/0.5)] ring-2 ring-primary' : 'bg-card'">
            <h3 class="font-semibold">{{ p.nama }}<Badge v-if="p.sorot" variant="brand" size="sm" class="ml-2">Paling dipilih</Badge></h3>
            <p><span class="text-4xl font-bold tracking-tight">{{ p.harga }}</span> <span class="text-sm text-muted-foreground">{{ p.periode }}</span></p>
            <ul class="flex flex-1 flex-col gap-2 text-sm"><li v-for="f in p.fitur" :key="f" class="flex gap-2"><Check :size="16" class="mt-0.5 shrink-0 text-primary" aria-hidden="true" />{{ f }}</li></ul>
            <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp, p.nama)" class="inline-flex min-h-11 items-center justify-center rounded-lg px-4 text-sm font-semibold" :class="p.sorot ? 'bg-primary text-primary-foreground' : 'border'">Pesan lewat WhatsApp</a>
            <a v-else-if="k.email" :href="`mailto:${k.email}`" class="inline-flex min-h-11 items-center justify-center rounded-lg border px-4 text-sm font-semibold">Hubungi kami</a>
          </li>
        </ul>
      </section>

      <section v-if="k.faq.length" id="faq" tabindex="-1" aria-labelledby="faq-judul" class="scroll-mt-16 bg-muted/50 outline-none">
        <div class="mx-auto max-w-3xl" :class="desktop ? 'px-8 py-20' : 'px-4 py-14'">
          <h2 v-muncul id="faq-judul" class="mb-8 font-bold tracking-tight" :class="desktop ? 'text-4xl' : 'text-3xl'">Pertanyaan umum</h2>
          <div v-muncul class="flex flex-col gap-2">
            <Accordion v-for="f in k.faq" :key="f.tanya" :title="f.tanya">{{ f.jawab }}</Accordion>
          </div>
        </div>
      </section>

      <section v-if="adaKontak" id="kontak" tabindex="-1" aria-labelledby="kontak-judul" data-testid="kontak" class="mx-auto max-w-7xl scroll-mt-16 outline-none" :class="desktop ? 'px-8 py-20' : 'px-4 py-14'">
        <div v-muncul class="rounded-3xl bg-primary p-8 text-primary-foreground" :class="desktop && 'flex items-center justify-between gap-8 p-12'">
          <div>
            <h2 id="kontak-judul" class="font-bold tracking-tight text-balance" :class="desktop ? 'text-3xl' : 'text-2xl'">Siap mencoba UsahaKu?</h2>
            <p class="mt-2 text-primary-foreground/90">Hubungi kami, atau masuk bila Anda sudah punya akun.</p>
          </div>
          <div class="flex gap-3" :class="desktop ? 'shrink-0 flex-wrap' : 'mt-6 flex-col'">
            <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp)" class="inline-flex min-h-12 items-center justify-center gap-2 rounded-lg bg-background px-5 font-semibold text-foreground"><MessageCircle :size="18" aria-hidden="true" />WhatsApp {{ k.whatsapp }}</a>
            <a v-if="k.email" :href="`mailto:${k.email}`" class="inline-flex min-h-12 items-center justify-center gap-2 rounded-lg border border-primary-foreground/40 px-5 font-semibold wrap-anywhere"><Mail :size="18" aria-hidden="true" />{{ k.email }}</a>
          </div>
        </div>
      </section>
    </main>

    <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp)" class="fixed right-4 z-20 grid size-12 place-items-center rounded-full bg-primary text-primary-foreground shadow-lg transition-transform hover:scale-105" :class="desktop ? 'bottom-6' : 'bottom-20'" aria-label="Chat WhatsApp" data-testid="wa-melayang"><MessageCircle :size="22" aria-hidden="true" /></a>

    <footer class="border-t px-4 py-6 text-center text-sm text-muted-foreground">{{ k.footer || 'UsahaKu · kasir offline-first untuk usaha kecil' }} · v{{ versi }}</footer>
  </div>
</template>
