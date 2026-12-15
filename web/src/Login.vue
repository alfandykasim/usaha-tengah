<script setup lang="ts">
import { pesanInline } from '@/lib/toast'
import { version as versi } from '../package.json'
import { onMounted, ref } from 'vue'
import { Alert, Button } from '@idds/vue'
import Bidang from './Bidang.vue'
import { ArrowLeft, Store } from '@lucide/vue'
import { api } from '@/lib/api'

const emit = defineEmits<{ masuk: []; kembali: []; lupa: [] }>()
const email = ref('')
const kataSandi = ref('')
const galat = ref('')
const mengirim = ref(false)
// Hanya ada bila server menyalakan DEV_LOGIN=1 (404 → tidak tampil).
const akunDev = ref<{ email: string; role: string }[]>([])
onMounted(async () => {
  akunDev.value = await api<{ email: string; role: string }[]>('/auth/dev/akun').catch(() => [])
})

async function masukDev(email: string) {
  if (mengirim.value) return
  mengirim.value = true
  galat.value = ''
  try {
    await api('/auth/dev/masuk', { method: 'POST', body: JSON.stringify({ email }) })
    emit('masuk')
  } catch (e) {
    galat.value = pesanInline(e)
  } finally {
    mengirim.value = false
  }
}

async function masuk() {
  if (mengirim.value) return
  mengirim.value = true
  galat.value = ''
  try {
    await api('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email: email.value, kata_sandi: kataSandi.value }),
    })
    emit('masuk')
  } catch (e) {
    galat.value = pesanInline(e)
  } finally {
    mengirim.value = false
  }
}
</script>

<template>
  <div class="min-h-dvh bg-[#faf7fd]">
    <header class="border-b bg-white">
      <div class="mx-auto flex h-16 max-w-7xl items-center justify-between px-4 sm:px-8">
        <span class="flex items-center gap-2 font-bold"><Store :size="20" class="text-primary" aria-hidden="true" /> UsahaKu</span>
        <Button hierarchy="tertiary" size="sm" :prefix-icon="ArrowLeft" @click="$emit('kembali')">Halaman depan</Button>
      </div>
    </header>
    <main class="mx-auto flex max-w-lg flex-col justify-center px-4 py-10 sm:py-20">
      <form class="kartu flex w-full flex-col gap-5 p-5 sm:p-8" @submit.prevent="masuk">
        <div>
          <h1 class="text-3xl font-bold tracking-tight">Masuk</h1>
          <p class="mt-2 text-sm leading-relaxed text-muted-foreground">Masuk dengan akun usaha Anda untuk membuka dasbor.</p>
        </div>
        <Bidang label="Email"><input v-model="email" type="email" autocomplete="username" required class="isian min-h-11" /></Bidang>
        <Bidang label="Kata sandi"><input v-model="kataSandi" type="password" autocomplete="current-password" required class="isian min-h-11" /></Bidang>
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <Button :disabled="mengirim" size="lg" type="submit">{{ mengirim ? 'Memproses…' : 'Masuk' }}</Button>
        <p class="text-sm leading-relaxed text-muted-foreground">Lupa kata sandi? <button type="button" class="font-semibold text-primary underline" data-testid="lupa-sandi" @click="emit('lupa')">Atur ulang lewat email</button></p>
        <div v-if="akunDev.length" data-testid="akun-dev" class="flex flex-col gap-2 border-t pt-4">
          <p class="text-xs font-medium text-muted-foreground">Masuk sebagai (khusus dev, tanpa kata sandi)</p>
          <Button v-for="a in akunDev" :key="a.email" :disabled="mengirim" hierarchy="secondary" size="sm" @click="masukDev(a.email)">
            {{ a.email }} <span class="text-xs text-muted-foreground">{{ a.role }}</span>
          </Button>
        </div>
      </form>
      <p class="mt-4 text-center text-xs text-muted-foreground" data-testid="versi">Versi {{ versi }}</p>
    </main>
  </div>
</template>
