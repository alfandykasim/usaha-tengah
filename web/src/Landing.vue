<script setup lang="ts">
import { BarChart3, Building2, CloudOff, RefreshCw } from '@lucide/vue'
import { computed, onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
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
    <header class="sticky top-0 z-10 border-b bg-background/90 backdrop-blur">
      <div class="mx-auto flex max-w-6xl items-center justify-between px-4 py-3 lg:px-8">
        <span class="text-lg font-bold text-primary">UsahaKu</span>
        <nav class="flex items-center gap-6 text-sm">
          <a href="#fitur" class="hidden text-muted-foreground hover:text-foreground sm:inline">Fitur</a>
          <a href="#cara" class="hidden text-muted-foreground hover:text-foreground sm:inline">Cara kerja</a>
          <Button data-testid="masuk" @click="$emit('masuk')">Masuk</Button>
        </nav>
      </div>
    </header>

    <main>
      <section class="bg-gradient-to-br from-[#3e135f] via-[#631f99] to-[#8935cb] text-white">
        <div class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-20 lg:px-8 lg:py-28">
          <h1 class="max-w-3xl text-4xl font-bold leading-tight md:text-6xl">{{ judul }}</h1>
          <p class="max-w-xl text-lg text-white/80">{{ subjudul }}</p>
          <div class="flex flex-wrap gap-3">
            <Button v-if="k.paket.length" as="a" href="#harga" size="lg">Lihat harga</Button>
            <Button size="lg" variant="secondary" @click="$emit('masuk')">Masuk ke laporan</Button>
          </div>
        </div>
      </section>

      <section id="fitur" aria-labelledby="fitur-judul" class="mx-auto max-w-6xl px-4 py-16 lg:px-8">
        <h2 id="fitur-judul" class="mb-8 text-3xl font-bold">Fitur</h2>
        <ul class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <li v-for="f in fitur" :key="f.judul" class="kartu flex flex-col gap-3 p-5">
            <span class="w-fit rounded-lg bg-accent p-2.5 text-accent-foreground"><component :is="f.ikon" :size="22" aria-hidden="true" /></span>
            <h3 class="font-semibold">{{ f.judul }}</h3>
            <p class="text-sm text-muted-foreground">{{ f.isi }}</p>
          </li>
        </ul>
      </section>

      <section id="cara" aria-labelledby="cara-judul" class="bg-muted/40">
        <div class="mx-auto max-w-6xl px-4 py-16 lg:px-8">
          <h2 id="cara-judul" class="mb-8 text-3xl font-bold">Cara kerja</h2>
          <ol class="grid gap-4 md:grid-cols-3">
            <li v-for="(l, i) in langkah" :key="l" class="kartu flex items-center gap-4 p-5">
              <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-primary font-semibold text-primary-foreground">{{ i + 1 }}</span>
              <p class="font-semibold">{{ l }}</p>
            </li>
          </ol>
        </div>
      </section>

      <section v-if="k.paket.length" id="harga" aria-labelledby="harga-judul" data-testid="harga" class="mx-auto max-w-6xl px-4 py-16 lg:px-8">
        <h2 id="harga-judul" class="mb-8 text-3xl font-bold">Harga</h2>
        <ul class="grid gap-4 md:grid-cols-3">
          <li v-for="p in k.paket" :key="p.nama" class="kartu flex flex-col gap-3 p-5" :class="p.sorot && 'ring-2 ring-primary'">
            <h3 class="font-semibold">{{ p.nama }}<span v-if="p.sorot" class="ml-2 rounded-full bg-primary px-2 py-0.5 text-xs text-primary-foreground">Paling dipilih</span></h3>
            <p><span class="text-3xl font-bold">{{ p.harga }}</span> <span class="text-sm text-muted-foreground">{{ p.periode }}</span></p>
            <ul class="flex-1 list-disc pl-5 text-sm text-muted-foreground"><li v-for="f in p.fitur" :key="f">{{ f }}</li></ul>
            <Button v-if="k.whatsapp" as="a" :href="tautanWa(k.whatsapp, p.nama)" :variant="p.sorot ? 'default' : 'outline'">Pesan lewat WhatsApp</Button>
            <Button v-else-if="k.email" as="a" :href="`mailto:${k.email}`" :variant="p.sorot ? 'default' : 'outline'">Hubungi kami</Button>
          </li>
        </ul>
      </section>

      <section v-if="k.faq.length" aria-labelledby="faq-judul" class="bg-muted/40">
        <div class="mx-auto max-w-3xl px-4 py-16 lg:px-8">
          <h2 id="faq-judul" class="mb-8 text-3xl font-bold">Pertanyaan umum</h2>
          <div class="flex flex-col gap-2">
            <details v-for="f in k.faq" :key="f.tanya" class="kartu p-4">
              <summary class="cursor-pointer font-medium">{{ f.tanya }}</summary>
              <p class="mt-2 text-sm text-muted-foreground">{{ f.jawab }}</p>
            </details>
          </div>
        </div>
      </section>

      <section v-if="adaKontak" aria-labelledby="kontak-judul" data-testid="kontak" class="mx-auto max-w-6xl px-4 py-16 lg:px-8">
        <h2 id="kontak-judul" class="mb-3 text-3xl font-bold">Hubungi kami</h2>
        <p class="flex flex-wrap gap-6">
          <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp)" class="text-primary underline">WhatsApp {{ k.whatsapp }}</a>
          <a v-if="k.email" :href="`mailto:${k.email}`" class="text-primary underline">{{ k.email }}</a>
        </p>
      </section>
    </main>

    <footer class="border-t py-6 text-center text-sm text-muted-foreground">{{ k.footer || 'UsahaKu · kasir offline-first untuk usaha kecil' }}</footer>
  </div>
</template>
