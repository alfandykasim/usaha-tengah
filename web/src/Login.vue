<script setup lang="ts">
import { onMounted, ref } from 'vue'
import Bidang from './Bidang.vue'
import { Button } from '@/components/ui/button'
import { api } from '@/lib/api'

const emit = defineEmits<{ masuk: [] }>()
const email = ref('')
const kataSandi = ref('')
const galat = ref('')
// Hanya ada bila server menyalakan DEV_LOGIN=1 (404 → tidak tampil).
const akunDev = ref<{ email: string; role: string }[]>([])
onMounted(async () => {
  akunDev.value = await api<{ email: string; role: string }[]>('/auth/dev/akun').catch(() => [])
})

async function masukDev(email: string) {
  galat.value = ''
  try {
    await api('/auth/dev/masuk', { method: 'POST', body: JSON.stringify({ email }) })
    emit('masuk')
  } catch (e) {
    galat.value = (e as Error).message
  }
}

async function masuk() {
  galat.value = ''
  try {
    await api('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email: email.value, kata_sandi: kataSandi.value }),
    })
    emit('masuk')
  } catch (e) {
    galat.value = (e as Error).message
  }
}
</script>

<template>
  <div class="grid min-h-screen lg:grid-cols-2">
    <aside class="hidden flex-col justify-between bg-gradient-to-br from-[#3e135f] via-[#631f99] to-[#8935cb] p-12 text-white lg:flex">
      <span class="text-xl font-bold">UsahaKu</span>
      <div>
        <p class="text-3xl font-bold leading-tight">Pantau usaha Anda dari mana saja.</p>
        <p class="mt-3 text-white/80">Omzet, kas, dan stok semua kantor dalam satu tempat.</p>
      </div>
      <span class="text-sm text-white/60">Kasir offline-first untuk usaha kecil</span>
    </aside>
    <main class="flex items-center justify-center bg-muted/40 px-4">
      <form class="kartu flex w-full max-w-sm flex-col gap-4 p-6" @submit.prevent="masuk">
        <div>
          <h1 class="text-2xl font-bold">Masuk</h1>
          <p class="text-sm text-muted-foreground">Gunakan akun yang diberikan penjual aplikasi.</p>
        </div>
        <Bidang label="Email"><input v-model="email" type="email" required aria-label="Email" autocomplete="username" class="isian" /></Bidang>
        <Bidang label="Kata sandi" hint="Lupa kata sandi? Hubungi penjual aplikasi."><input v-model="kataSandi" type="password" required aria-label="Kata sandi" autocomplete="current-password" class="isian" /></Bidang>
        <p v-if="galat" role="alert" class="text-sm text-destructive">{{ galat }}</p>
        <Button type="submit">Masuk</Button>
        <div v-if="akunDev.length" data-testid="akun-dev" class="flex flex-col gap-2 border-t pt-4">
          <p class="text-xs font-medium text-muted-foreground">Masuk sebagai (khusus dev, tanpa kata sandi)</p>
          <Button v-for="a in akunDev" :key="a.email" type="button" variant="outline" size="sm" @click="masukDev(a.email)">
            {{ a.email }} <span class="text-xs text-muted-foreground">{{ a.role }}</span>
          </Button>
        </div>
      </form>
    </main>
  </div>
</template>
