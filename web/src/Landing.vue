<script setup lang="ts">
import { ArrowRight, BarChart3, Building2, CloudOff, Package, RefreshCw, Store, Wallet } from '@lucide/vue'
import { computed, onMounted, ref } from 'vue'
import { Accordion, Badge, Button } from '@idds/vue'
import { api } from '@/lib/api'
import { BAWAAN, kosong, type Konten, tautanWa } from '@/lib/landing'

defineEmits<{ masuk: [] }>()

// Gagal memuat konfigurasi → tetap tampil dengan teks bawaan (docs/api/landing.md).
const k = ref<Konten>(kosong())
onMounted(async () => {
  k.value = { ...kosong(), ...(await api<Konten>('/landing').catch(() => kosong())) }
})

const IKON = [CloudOff, RefreshCw, BarChart3, Building2]
const judul = computed(() => k.value.judul || BAWAAN.judul)
const subjudul = computed(() => k.value.subjudul || BAWAAN.subjudul)
const fitur = computed(() => (k.value.fitur.length ? k.value.fitur : BAWAAN.fitur).map((f, i) => ({ ...f, ikon: IKON[i % IKON.length] })))
const langkah = computed(() => (k.value.langkah.length ? k.value.langkah : BAWAAN.langkah))
const adaKontak = computed(() => k.value.whatsapp || k.value.email)
</script>

<template>
  <div class="min-h-screen bg-background">
    <header class="sticky top-0 z-20 border-b bg-background/95 backdrop-blur">
      <div class="mx-auto flex h-16 max-w-7xl items-center justify-between px-4 lg:px-8">
        <a href="#" class="flex items-center gap-2 font-bold tracking-tight" aria-label="UsahaKu, halaman depan">
          <Store :size="20" class="text-primary" aria-hidden="true" /> UsahaKu
        </a>
        <nav aria-label="Navigasi situs" class="flex items-center gap-3 sm:gap-6">
          <a href="#fitur" class="hidden text-sm text-muted-foreground hover:text-primary sm:inline">Fitur</a>
          <a href="#cara" class="hidden text-sm text-muted-foreground hover:text-primary sm:inline">Cara kerja</a>
          <a v-if="k.paket.length" href="#harga" class="text-sm text-muted-foreground hover:text-primary">Harga</a>
          <Button data-testid="masuk" size="sm" @click="$emit('masuk')">Masuk</Button>
        </nav>
      </div>
    </header>

    <main>
      <section class="border-b bg-[#faf7fd]">
        <div class="mx-auto grid max-w-7xl items-center gap-10 px-4 py-12 sm:px-8 lg:grid-cols-[1.05fr_1fr] lg:py-24">
          <div>
            <h1 class="max-w-[18ch] text-4xl font-bold leading-[1.08] tracking-tight text-[#29163b] sm:text-5xl xl:text-6xl">{{ judul }}</h1>
            <p class="mt-5 max-w-lg text-base leading-relaxed text-muted-foreground sm:text-lg">{{ subjudul }}</p>
            <div class="mt-7 flex flex-wrap items-center gap-4">
              <Button size="lg" :suffix-icon="ArrowRight" @click="$emit('masuk')">Masuk ke laporan</Button>
              <a :href="k.paket.length ? '#harga' : '#fitur'" class="rounded-sm text-sm font-semibold text-accent-foreground underline underline-offset-4">{{ k.paket.length ? 'Lihat harga' : 'Jelajahi fitur' }}</a>
            </div>
          </div>
          <div class="rounded-3xl border border-[#e5d4f2] bg-[#efe4f7] p-4 sm:p-7">
            <div class="overflow-hidden rounded-xl border bg-white shadow-[0_16px_40px_#50246b12]">
              <div class="flex items-center justify-between gap-2 border-b px-4 py-3 sm:px-5">
                <span class="flex items-center gap-2 text-sm font-semibold"><Store :size="16" class="text-primary" aria-hidden="true" /> Laporan usaha</span>
                <Badge variant="brand" size="sm">Semua kantor</Badge>
              </div>
              <div class="grid gap-2 bg-muted/60 p-3 sm:grid-cols-2 sm:gap-3 sm:p-5">
                <div v-for="[nama, ikon, keterangan] in [
                  ['Penjualan', BarChart3, 'Omzet dan transaksi'],
                  ['Kas', Wallet, 'Kas masuk dan keluar'],
                  ['Stok', Package, 'Barang dan stok menipis'],
                  ['Kantor', Building2, 'Status sinkronisasi'],
                ] as const" :key="nama" class="kartu flex items-center gap-3 p-3">
                  <span class="shrink-0 rounded-lg bg-accent p-2 text-accent-foreground"><component :is="ikon" :size="18" aria-hidden="true" /></span>
                  <div><p class="text-sm font-semibold">{{ nama }}</p><p class="text-xs leading-relaxed text-muted-foreground">{{ keterangan }}</p></div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      <section id="fitur" aria-labelledby="fitur-judul" class="mx-auto max-w-7xl px-4 py-16 lg:px-8">
        <h2 id="fitur-judul" class="mb-8 text-3xl font-bold tracking-tight">Fitur</h2>
        <ul class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <li v-for="f in fitur" :key="f.judul" class="kartu flex flex-col gap-3 p-5">
            <span class="w-fit rounded-lg bg-accent p-2.5 text-accent-foreground"><component :is="f.ikon" :size="22" aria-hidden="true" /></span>
            <h3 class="font-semibold">{{ f.judul }}</h3>
            <p class="text-sm text-muted-foreground">{{ f.isi }}</p>
          </li>
        </ul>
      </section>

      <section id="cara" aria-labelledby="cara-judul" class="bg-muted/40">
        <div class="mx-auto max-w-7xl px-4 py-16 lg:px-8">
          <h2 id="cara-judul" class="mb-8 text-3xl font-bold tracking-tight">Cara kerja</h2>
          <ol class="grid gap-4 md:grid-cols-3">
            <li v-for="(l, i) in langkah" :key="l" class="kartu flex items-center gap-4 p-5">
              <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-primary font-semibold text-primary-foreground">{{ i + 1 }}</span>
              <p class="font-semibold">{{ l }}</p>
            </li>
          </ol>
        </div>
      </section>

      <section v-if="k.paket.length" id="harga" aria-labelledby="harga-judul" data-testid="harga" class="mx-auto max-w-7xl px-4 py-16 lg:px-8">
        <h2 id="harga-judul" class="mb-8 text-3xl font-bold tracking-tight">Harga</h2>
        <ul class="grid gap-4 sm:grid-cols-[repeat(auto-fit,minmax(16rem,1fr))]">
          <li v-for="p in k.paket" :key="p.nama" class="kartu flex flex-col gap-4 p-6" :class="p.sorot && 'border-primary bg-accent'">
            <h3 class="font-semibold">{{ p.nama }}<Badge v-if="p.sorot" variant="brand" size="sm" class="ml-2">Paling dipilih</Badge></h3>
            <p><span class="text-3xl font-bold tracking-tight">{{ p.harga }}</span> <span class="text-sm text-muted-foreground">{{ p.periode }}</span></p>
            <ul class="flex-1 list-disc pl-5 text-sm text-muted-foreground"><li v-for="f in p.fitur" :key="f">{{ f }}</li></ul>
            <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp, p.nama)" class="w-fit text-sm font-semibold text-accent-foreground underline underline-offset-4">Pesan lewat WhatsApp</a>
            <a v-else-if="k.email" :href="`mailto:${k.email}`" class="w-fit text-sm font-semibold text-accent-foreground underline underline-offset-4">Hubungi kami</a>
          </li>
        </ul>
      </section>

      <section v-if="k.faq.length" aria-labelledby="faq-judul" class="bg-muted/40">
        <div class="mx-auto max-w-3xl px-4 py-16 lg:px-8">
          <h2 id="faq-judul" class="mb-8 text-3xl font-bold tracking-tight">Pertanyaan umum</h2>
          <div class="flex flex-col gap-2">
            <Accordion v-for="f in k.faq" :key="f.tanya" :title="f.tanya">{{ f.jawab }}</Accordion>
          </div>
        </div>
      </section>

      <section v-if="adaKontak" aria-labelledby="kontak-judul" data-testid="kontak" class="mx-auto max-w-7xl px-4 py-16 lg:px-8">
        <h2 id="kontak-judul" class="mb-3 text-3xl font-bold tracking-tight">Hubungi kami</h2>
        <p class="flex flex-wrap gap-6">
          <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp)" class="text-primary underline">WhatsApp {{ k.whatsapp }}</a>
          <a v-if="k.email" :href="`mailto:${k.email}`" class="text-primary underline">{{ k.email }}</a>
        </p>
      </section>
    </main>

    <footer class="border-t py-6 text-center text-sm text-muted-foreground">{{ k.footer || 'UsahaKu · kasir offline-first untuk usaha kecil' }}</footer>
  </div>
</template>
