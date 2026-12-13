<script setup lang="ts">
import { Button } from '@/components/ui/button'

defineEmits<{ masuk: [] }>()

const fitur = [
  { judul: 'Kasir tetap jalan tanpa internet', isi: 'Transaksi dicatat di perangkat dan tidak terhenti saat koneksi mati.' },
  { judul: 'Sinkron otomatis', isi: 'Data terkirim ke pusat di latar belakang begitu internet tersedia.' },
  { judul: 'Laporan online', isi: 'Lihat omzet, kas, dan stok dari mana saja, per kantor atau gabungan.' },
  { judul: 'Banyak kantor, satu akun', isi: 'Pantau semua cabang usaha Anda dalam satu tempat.' },
]
const langkah = ['Pasang aplikasi UsahaKu', 'Aktifkan dengan serial', 'Lihat laporan di web']
</script>

<template>
  <div class="min-h-screen">
    <header class="mx-auto flex max-w-4xl items-center justify-between px-4 py-4">
      <span class="text-lg font-semibold">UsahaKu</span>
      <Button data-testid="masuk" @click="$emit('masuk')">Masuk</Button>
    </header>

    <main class="mx-auto flex max-w-4xl flex-col gap-12 px-4 pb-16">
      <section class="flex flex-col gap-4 py-12">
        <h1 class="text-3xl font-bold md:text-5xl">Kasir untuk usaha kecil, tetap jalan tanpa internet.</h1>
        <p class="max-w-xl text-lg text-gray-600">
          Catat penjualan di kasir, dan pantau laporan usaha Anda secara online kapan saja.
        </p>
        <div><Button size="lg" @click="$emit('masuk')">Masuk ke laporan</Button></div>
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
    </main>
  </div>
</template>
