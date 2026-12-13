<script setup lang="ts">
import { BarChart3, Building2, CloudOff, RefreshCw } from '@lucide/vue'
import { Button } from '@/components/ui/button'

defineEmits<{ masuk: [] }>()

const fitur = [
  { ikon: CloudOff, judul: 'Kasir tetap jalan tanpa internet', isi: 'Transaksi dicatat di perangkat dan tidak terhenti saat koneksi mati.' },
  { ikon: RefreshCw, judul: 'Sinkron otomatis', isi: 'Data terkirim ke pusat di latar belakang begitu internet tersedia.' },
  { ikon: BarChart3, judul: 'Laporan online', isi: 'Lihat omzet, kas, dan stok dari mana saja, per kantor atau gabungan.' },
  { ikon: Building2, judul: 'Banyak kantor, satu akun', isi: 'Pantau semua cabang usaha Anda dalam satu tempat.' },
]
const langkah = [
  { judul: 'Pasang aplikasi UsahaKu', isi: 'Pasang di perangkat kasir Anda.' },
  { judul: 'Aktifkan dengan serial', isi: 'Masukkan serial dari penjual aplikasi.' },
  { judul: 'Lihat laporan di web', isi: 'Masuk dan pantau usaha dari mana saja.' },
]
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
          <h1 class="max-w-3xl text-4xl font-bold leading-tight md:text-6xl">Kasir untuk usaha kecil, tetap jalan tanpa internet.</h1>
          <p class="max-w-xl text-lg text-white/80">Catat penjualan di kasir, dan pantau laporan usaha Anda secara online kapan saja.</p>
          <div><Button size="lg" variant="secondary" @click="$emit('masuk')">Masuk ke laporan</Button></div>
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
            <li v-for="(l, i) in langkah" :key="l.judul" class="kartu flex gap-4 p-5">
              <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-primary font-semibold text-primary-foreground">{{ i + 1 }}</span>
              <div>
                <p class="font-semibold">{{ l.judul }}</p>
                <p class="text-sm text-muted-foreground">{{ l.isi }}</p>
              </div>
            </li>
          </ol>
        </div>
      </section>
    </main>

    <footer class="border-t py-6 text-center text-sm text-muted-foreground">UsahaKu · kasir offline-first untuk usaha kecil</footer>
  </div>
</template>
