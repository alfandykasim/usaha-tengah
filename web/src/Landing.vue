<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
import { api } from '@/lib/api'
import { BAWAAN, kosong, type Konten, tautanWa } from '@/lib/landing'

defineEmits<{ masuk: [] }>()

// Gagal memuat konfigurasi → tetap tampil dengan teks bawaan.
const k = ref<Konten>(kosong())
onMounted(async () => {
  k.value = { ...kosong(), ...(await api<Konten>('/landing').catch(() => kosong())) }
})

const judul = computed(() => k.value.judul || BAWAAN.judul)
const subjudul = computed(() => k.value.subjudul || BAWAAN.subjudul)
const fitur = computed(() => (k.value.fitur.length ? k.value.fitur : BAWAAN.fitur))
const langkah = computed(() => (k.value.langkah.length ? k.value.langkah : BAWAAN.langkah))
const adaKontak = computed(() => k.value.whatsapp || k.value.email)
</script>

<template>
  <div class="min-h-screen">
    <header class="mx-auto flex max-w-4xl items-center justify-between px-4 py-4">
      <span class="text-lg font-semibold">UsahaKu</span>
      <Button data-testid="masuk" @click="$emit('masuk')">Masuk</Button>
    </header>

    <main class="mx-auto flex max-w-4xl flex-col gap-12 px-4 pb-16">
      <section class="flex flex-col gap-4 py-12">
        <h1 class="text-3xl font-bold md:text-5xl">{{ judul }}</h1>
        <p class="max-w-xl text-lg text-gray-600">{{ subjudul }}</p>
        <div class="flex flex-wrap gap-3">
          <Button v-if="k.paket.length" as="a" href="#harga" size="lg">Lihat harga</Button>
          <Button size="lg" variant="outline" @click="$emit('masuk')">Masuk ke laporan</Button>
        </div>
      </section>

      <section aria-labelledby="fitur">
        <h2 id="fitur" class="mb-4 text-2xl font-semibold">Fitur</h2>
        <ul class="grid gap-4 md:grid-cols-2">
          <li v-for="f in fitur" :key="f.judul" class="rounded border p-4">
            <h3 class="font-semibold">{{ f.judul }}</h3>
            <p class="text-gray-600">{{ f.isi }}</p>
          </li>
        </ul>
      </section>

      <section aria-labelledby="cara">
        <h2 id="cara" class="mb-4 text-2xl font-semibold">Cara kerja</h2>
        <ol class="grid gap-4 md:grid-cols-3">
          <li v-for="(l, i) in langkah" :key="l" class="rounded border p-4">
            <span class="text-sm text-gray-500">Langkah {{ i + 1 }}</span>
            <p class="font-semibold">{{ l }}</p>
          </li>
        </ol>
      </section>

      <section v-if="k.paket.length" id="harga" aria-labelledby="h-harga" data-testid="harga">
        <h2 id="h-harga" class="mb-4 text-2xl font-semibold">Harga</h2>
        <ul class="grid gap-4 md:grid-cols-3">
          <li v-for="p in k.paket" :key="p.nama" class="flex flex-col gap-3 rounded border p-4" :class="p.sorot && 'border-2 border-black'">
            <h3 class="font-semibold">{{ p.nama }}<span v-if="p.sorot" class="ml-2 text-xs">Paling dipilih</span></h3>
            <p><span class="text-2xl font-bold">{{ p.harga }}</span> <span class="text-sm text-gray-500">{{ p.periode }}</span></p>
            <ul class="flex-1 list-disc pl-5 text-gray-600"><li v-for="f in p.fitur" :key="f">{{ f }}</li></ul>
            <Button v-if="k.whatsapp" as="a" :href="tautanWa(k.whatsapp, p.nama)" :variant="p.sorot ? 'default' : 'outline'">Pesan lewat WhatsApp</Button>
            <Button v-else-if="k.email" as="a" :href="`mailto:${k.email}`" :variant="p.sorot ? 'default' : 'outline'">Hubungi kami</Button>
          </li>
        </ul>
      </section>

      <section v-if="k.faq.length" aria-labelledby="h-faq">
        <h2 id="h-faq" class="mb-4 text-2xl font-semibold">Pertanyaan umum</h2>
        <div class="flex flex-col gap-2">
          <details v-for="f in k.faq" :key="f.tanya" class="rounded border p-3">
            <summary class="cursor-pointer font-medium">{{ f.tanya }}</summary>
            <p class="mt-2 text-gray-600">{{ f.jawab }}</p>
          </details>
        </div>
      </section>

      <section v-if="adaKontak" aria-labelledby="h-kontak" data-testid="kontak">
        <h2 id="h-kontak" class="mb-2 text-2xl font-semibold">Hubungi kami</h2>
        <p class="flex flex-wrap gap-4">
          <a v-if="k.whatsapp" :href="tautanWa(k.whatsapp)" class="underline">WhatsApp {{ k.whatsapp }}</a>
          <a v-if="k.email" :href="`mailto:${k.email}`" class="underline">{{ k.email }}</a>
        </p>
      </section>
    </main>

    <footer v-if="k.footer" class="mx-auto max-w-4xl px-4 pb-8 text-sm text-gray-500">{{ k.footer }}</footer>
  </div>
</template>
