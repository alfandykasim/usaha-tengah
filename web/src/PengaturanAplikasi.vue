<script setup lang="ts">
import { Alert, Badge, Button } from '@idds/vue'
import { ref } from 'vue'

defineProps<{ email: string; role: 'owner' | 'manajer'; tenant: string | null; impersonasi: boolean }>()
const emit = defineEmits<{ sandi: [] }>()
const NAMA = { owner: 'Pemilik', manajer: 'Manajer' } as const
const info = ref('')

// Pilihan Daftar/Kartu disimpan per koleksi di peramban (usahaku.tampilan.*); atur ulang mengembalikan bawaan.
function aturUlangTampilan() {
  try {
    for (const k of Object.keys(localStorage)) if (k.startsWith('usahaku.tampilan.')) localStorage.removeItem(k)
    info.value = 'Pilihan tampilan dikembalikan. Muat ulang halaman untuk melihat hasilnya.'
  } catch {
    info.value = 'Peramban tidak mengizinkan penyimpanan lokal, jadi tidak ada pilihan yang tersimpan.'
  }
}
</script>

<template>
  <main class="mx-auto flex max-w-3xl flex-col gap-5 px-4 py-6 lg:px-8">
    <header>
      <h1 class="text-2xl font-bold">Pengaturan aplikasi</h1>
      <p class="text-sm text-muted-foreground">Akun Anda, tampilan, dan informasi aplikasi.</p>
    </header>
    <Alert v-if="info" role="status" variant="success" :message="info" />

    <section class="kartu flex flex-col gap-4 p-4 sm:p-6" aria-labelledby="h-akun">
      <h2 id="h-akun" class="text-lg font-semibold">Akun</h2>
      <dl class="grid gap-3 text-sm wrap-anywhere sm:grid-cols-3">
        <div><dt class="text-muted-foreground">Email masuk</dt><dd class="font-medium">{{ email }}</dd></div>
        <div><dt class="text-muted-foreground">Peran</dt><dd><Badge variant="brand" size="sm">{{ NAMA[role] }}</Badge></dd></div>
        <div><dt class="text-muted-foreground">Usaha</dt><dd class="font-medium">{{ tenant ?? '—' }}</dd></div>
      </dl>
      <div class="action-group lg:justify-start">
        <Button v-if="!impersonasi" hierarchy="secondary" data-testid="ganti-sandi" @click="emit('sandi')">Ganti kata sandi</Button>
        <p v-else class="text-sm text-muted-foreground">Kata sandi tidak bisa diganti saat melihat sebagai pemilik.</p>
      </div>
    </section>

    <section class="kartu flex flex-col gap-3 p-4 sm:p-6" aria-labelledby="h-tampilan">
      <h2 id="h-tampilan" class="text-lg font-semibold">Tampilan</h2>
      <p class="text-sm text-muted-foreground">Daftar penjualan, kas, stok, dan lainnya mengingat pilihan Daftar atau Kartu Anda di peramban ini. Atur ulang untuk memakai bawaan: Daftar di layar lebar, Kartu di ponsel.</p>
      <div class="action-group lg:justify-start"><Button hierarchy="secondary" data-testid="atur-ulang-tampilan" @click="aturUlangTampilan">Atur ulang pilihan tampilan</Button></div>
    </section>

    <section class="kartu flex flex-col gap-2 p-4 text-sm sm:p-6" aria-labelledby="h-tentang">
      <h2 id="h-tentang" class="text-lg font-semibold">Tentang aplikasi</h2>
      <p>UsahaCentrall: laporan online untuk aplikasi kasir UsahaKu. Kasir tetap berjalan tanpa internet dan mengirim data ke sini saat tersambung.</p>
      <p class="text-muted-foreground">Butuh bantuan? Buka menu Panduan.</p>
    </section>
  </main>
</template>
