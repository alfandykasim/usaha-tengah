<script setup lang="ts">
import { ArrowRight, BarChart3, Building2, CloudOff, Menu, Package, RefreshCw, Store, Wallet } from '@lucide/vue'
import { computed, onMounted, ref, watch } from 'vue'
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
  { id: 'fitur', label: 'Fitur' },
  { id: 'cara', label: 'Cara kerja' },
  ...(k.value.paket.length ? [{ id: 'harga', label: 'Harga' }] : []),
  ...(k.value.faq.length ? [{ id: 'faq', label: 'Pertanyaan umum' }] : []),
  ...(adaKontak.value ? [{ id: 'kontak', label: 'Kontak' }] : []),
])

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
  <div class="min-h-screen bg-background" :data-tata="desktop ? 'desktop' : 'mobile'">
    <header class="sticky top-0 z-20 border-b bg-background/95 backdrop-blur">
      <div v-if="desktop" class="mx-auto flex h-16 max-w-7xl items-center justify-between gap-6 px-8">
        <a href="#" class="flex items-center gap-2 font-bold tracking-tight" aria-label="UsahaKu, halaman depan">
          <Store :size="20" class="text-primary" aria-hidden="true" /> UsahaKu
        </a>
        <nav aria-label="Navigasi situs" class="flex items-center gap-6">
          <a v-for="b in bagian" :key="b.id" :href="`#${b.id}`" class="text-sm text-muted-foreground hover:text-primary">{{ b.label }}</a>
          <Button data-testid="masuk" size="sm" @click="$emit('masuk')">Masuk</Button>
        </nav>
      </div>
      <div v-else class="flex h-14 items-center justify-between gap-2 px-2">
        <a href="#" class="flex min-h-11 items-center gap-2 px-2 font-bold tracking-tight" aria-label="UsahaKu, halaman depan">
          <Store :size="20" class="text-primary" aria-hidden="true" /> UsahaKu
        </a>
        <div class="flex items-center gap-1">
          <Button data-testid="masuk" size="sm" class="min-h-11" @click="$emit('masuk')">Masuk</Button>
          <button type="button" class="grid size-11 place-items-center rounded-lg hover:bg-accent" aria-label="Buka menu bagian" :aria-expanded="bukaMenu" data-testid="buka-bagian" @click="bukaMenu = true">
            <Menu :size="20" aria-hidden="true" />
          </button>
        </div>
      </div>
    </header>

    <Lembar v-if="!desktop && bukaMenu" judul="Bagian halaman" cadangan="[data-testid=buka-bagian]" @tutup="bukaMenu = false">
      <nav aria-label="Navigasi situs">
        <ul class="flex flex-col">
          <li v-for="b in bagian" :key="b.id">
            <a :href="`#${b.id}`" class="flex min-h-11 items-center rounded-lg px-3 font-medium hover:bg-accent" @click.prevent="lompat(b.id)">{{ b.label }}</a>
          </li>
        </ul>
      </nav>
    </Lembar>

    <main>
      <section class="border-b bg-[#faf7fd]">
        <div class="mx-auto grid max-w-7xl items-center" :class="desktop ? 'grid-cols-[1.05fr_1fr] gap-10 px-8 py-24' : 'gap-6 px-4 py-10'">
          <div>
            <h1 class="max-w-[18ch] font-bold leading-[1.08] tracking-tight text-[#29163b]" :class="desktop ? 'text-5xl xl:text-6xl' : 'text-3xl wrap-anywhere'">{{ judul }}</h1>
            <p class="mt-5 max-w-lg leading-relaxed text-muted-foreground" :class="desktop ? 'text-lg' : 'text-base'">{{ subjudul }}</p>
            <div class="mt-7 flex flex-wrap items-center gap-4">
              <Button size="lg" class="min-h-11" :suffix-icon="ArrowRight" @click="$emit('masuk')">Masuk ke laporan</Button>
              <a :href="k.paket.length ? '#harga' : '#fitur'" class="inline-flex min-h-11 items-center rounded-sm text-sm font-semibold text-accent-foreground underline underline-offset-4">{{ k.paket.length ? 'Lihat harga' : 'Jelajahi fitur' }}</a>
            </div>
          </div>
          <!-- Desktop: pratinjau laporan di samping judul. Mobile: ringkasan pendek setelah judul dan tombol. -->
          <div v-if="desktop" class="rounded-3xl border border-[#e5d4f2] bg-[#efe4f7] p-7" data-testid="pratinjau">
            <div class="overflow-hidden rounded-xl border bg-white shadow-[0_16px_40px_#50246b12]">
              <div class="flex items-center justify-between gap-2 border-b px-5 py-3">
                <span class="flex items-center gap-2 text-sm font-semibold"><Store :size="16" class="text-primary" aria-hidden="true" /> Laporan usaha</span>
                <Badge variant="brand" size="sm">Semua kantor</Badge>
              </div>
              <div class="grid grid-cols-2 gap-3 bg-muted/60 p-5">
                <div v-for="l in LAPORAN" :key="l.nama" class="kartu flex items-center gap-3 p-3">
                  <span class="shrink-0 rounded-lg bg-accent p-2 text-accent-foreground"><component :is="l.ikon" :size="18" aria-hidden="true" /></span>
                  <div><p class="text-sm font-semibold">{{ l.nama }}</p><p class="text-xs leading-relaxed text-muted-foreground">{{ l.keterangan }}</p></div>
                </div>
              </div>
            </div>
          </div>
          <div v-else class="rounded-2xl border border-[#e5d4f2] bg-white p-4" data-testid="pratinjau">
            <p class="flex items-center gap-2 text-sm font-semibold"><Store :size="16" class="text-primary" aria-hidden="true" /> Laporan usaha di satu tempat</p>
            <ul class="mt-3 grid grid-cols-2 gap-2 text-sm">
              <li v-for="l in LAPORAN" :key="l.nama" class="flex items-center gap-2"><component :is="l.ikon" :size="16" class="shrink-0 text-accent-foreground" aria-hidden="true" />{{ l.nama }}</li>
            </ul>
          </div>
        </div>
      </section>

      <section id="fitur" tabindex="-1" aria-labelledby="fitur-judul" class="mx-auto max-w-7xl scroll-mt-16 outline-none" :class="desktop ? 'px-8 py-16' : 'px-4 py-12'">
        <h2 id="fitur-judul" class="mb-8 font-bold tracking-tight" :class="desktop ? 'text-3xl' : 'text-2xl'">Fitur</h2>
        <ul class="grid gap-4" :class="desktop ? 'grid-cols-2 xl:grid-cols-4' : 'grid-cols-1'">
          <li v-for="f in fitur" :key="f.judul" class="kartu flex flex-col gap-3 p-5">
            <span class="w-fit rounded-lg bg-accent p-2.5 text-accent-foreground"><component :is="f.ikon" :size="22" aria-hidden="true" /></span>
            <h3 class="font-semibold">{{ f.judul }}</h3>
            <p class="text-sm text-muted-foreground">{{ f.isi }}</p>
          </li>
        </ul>
      </section>

      <section id="cara" tabindex="-1" aria-labelledby="cara-judul" class="scroll-mt-16 bg-muted/40 outline-none">
        <div class="mx-auto max-w-7xl" :class="desktop ? 'px-8 py-16' : 'px-4 py-12'">
          <h2 id="cara-judul" class="mb-8 font-bold tracking-tight" :class="desktop ? 'text-3xl' : 'text-2xl'">Cara kerja</h2>
          <ol class="grid gap-4" :class="desktop ? 'grid-cols-3' : 'grid-cols-1'">
            <li v-for="(l, i) in langkah" :key="l" class="kartu flex items-center gap-4 p-5">
              <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-primary font-semibold text-primary-foreground">{{ i + 1 }}</span>
              <p class="font-semibold">{{ l }}</p>
            </li>
          </ol>
        </div>
      </section>

      <section v-if="k.paket.length" id="harga" tabindex="-1" aria-labelledby="harga-judul" data-testid="harga" class="mx-auto max-w-7xl scroll-mt-16 outline-none" :class="desktop ? 'px-8 py-16' : 'px-4 py-12'">
        <h2 id="harga-judul" class="mb-8 font-bold tracking-tight" :class="desktop ? 'text-3xl' : 'text-2xl'">Harga</h2>
        <ul class="gap-4" :class="desktop ? 'grid grid-cols-[repeat(auto-fit,minmax(16rem,1fr))]' : 'flex flex-col'">
          <li v-for="p in k.paket" :key="p.nama" class="kartu flex flex-col gap-4 p-6" :class="p.sorot && 'border-primary bg-accent'">
            <h3 class="font-semibold">{{ p.nama }}<Badge v-if="p.sorot" variant="brand" size="sm" class="ml-2">Paling dipilih</Badge></h3>
            <p><span class="text-3xl font-bold tracking-tight">{{ p.harga }}</span> <span class="text-sm text-muted-foreground">{{ p.periode }}</span></p>
            <ul class="flex-1 list-disc pl-5 text-sm text-muted-foreground"><li v-for="f in p.fitur" :key="f">{{ f }}</li></ul>
            <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp, p.nama)" class="inline-flex min-h-11 w-fit items-center text-sm font-semibold text-accent-foreground underline underline-offset-4">Pesan lewat WhatsApp</a>
            <a v-else-if="k.email" :href="`mailto:${k.email}`" class="inline-flex min-h-11 w-fit items-center text-sm font-semibold text-accent-foreground underline underline-offset-4">Hubungi kami</a>
          </li>
        </ul>
      </section>

      <section v-if="k.faq.length" id="faq" tabindex="-1" aria-labelledby="faq-judul" class="scroll-mt-16 bg-muted/40 outline-none">
        <div class="mx-auto max-w-3xl" :class="desktop ? 'px-8 py-16' : 'px-4 py-12'">
          <h2 id="faq-judul" class="mb-8 font-bold tracking-tight" :class="desktop ? 'text-3xl' : 'text-2xl'">Pertanyaan umum</h2>
          <div class="flex flex-col gap-2">
            <Accordion v-for="f in k.faq" :key="f.tanya" :title="f.tanya">{{ f.jawab }}</Accordion>
          </div>
        </div>
      </section>

      <section v-if="adaKontak" id="kontak" tabindex="-1" aria-labelledby="kontak-judul" data-testid="kontak" class="mx-auto max-w-7xl scroll-mt-16 outline-none" :class="desktop ? 'px-8 py-16' : 'px-4 py-12'">
        <h2 id="kontak-judul" class="mb-3 font-bold tracking-tight" :class="desktop ? 'text-3xl' : 'text-2xl'">Hubungi kami</h2>
        <p class="flex flex-wrap" :class="desktop ? 'gap-6' : 'flex-col gap-2'">
          <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp)" class="inline-flex min-h-11 items-center text-primary underline">WhatsApp {{ k.whatsapp }}</a>
          <a v-if="k.email" :href="`mailto:${k.email}`" class="inline-flex min-h-11 items-center text-primary underline wrap-anywhere">{{ k.email }}</a>
        </p>
      </section>
    </main>

    <footer class="border-t px-4 py-6 text-center text-sm text-muted-foreground">{{ k.footer || 'UsahaKu · kasir offline-first untuk usaha kecil' }}</footer>
  </div>
</template>
