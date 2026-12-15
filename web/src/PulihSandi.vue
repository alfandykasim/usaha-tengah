<script setup lang="ts">
import { pesanInline, toastGalat } from '@/lib/toast'
import { ArrowLeft, Store } from '@lucide/vue'
import { Alert, Button } from '@idds/vue'
import { ref } from 'vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'
import { lokasi } from '@/lib/rute'

// Dua layar publik: minta tautan (`/lupa-sandi`) dan memilih kata sandi baru dari tautan email (`/atur-ulang?token=`).
const props = defineProps<{ mode: 'lupa' | 'atur' }>()
const emit = defineEmits<{ kembali: [] }>()
const email = ref('')
const sandi = ref('')
const ulang = ref('')
const token = lokasi().cari.get('token') ?? ''
const sibuk = ref(false)
const galat = ref('')
const selesai = ref(false)

async function kirim() {
  if (sibuk.value) return
  galat.value = ''
  if (props.mode === 'atur' && sandi.value !== ulang.value) {
    toastGalat('Kata sandi dan pengulangannya tidak sama.')
    return
  }
  sibuk.value = true
  try {
    if (props.mode === 'lupa') await api('/auth/lupa-sandi', { method: 'POST', body: JSON.stringify({ email: email.value }) })
    else await api('/auth/atur-ulang', { method: 'POST', body: JSON.stringify({ token, kata_sandi_baru: sandi.value }) })
    selesai.value = true
  } catch (e) {
    galat.value = pesanInline(e)
  } finally {
    sibuk.value = false
  }
}
</script>

<template>
  <div class="min-h-dvh bg-[#faf7fd]">
    <header class="border-b bg-white">
      <div class="mx-auto flex h-16 max-w-7xl items-center justify-between px-4 sm:px-8">
        <span class="flex items-center gap-2 font-bold"><Store :size="20" class="text-primary" aria-hidden="true" /> UsahaKu</span>
        <Button hierarchy="tertiary" size="sm" :prefix-icon="ArrowLeft" @click="emit('kembali')">Kembali ke Masuk</Button>
      </div>
    </header>
    <main class="mx-auto flex max-w-lg flex-col justify-center px-4 py-10 sm:py-20">
      <div v-if="selesai" class="kartu flex flex-col gap-4 p-5 sm:p-8" role="status" data-testid="pulih-selesai">
        <h1 class="text-3xl font-bold tracking-tight">{{ mode === 'lupa' ? 'Periksa email Anda' : 'Kata sandi diganti' }}</h1>
        <p class="text-sm leading-relaxed text-muted-foreground">
          {{ mode === 'lupa' ? 'Bila email itu terdaftar dan pengiriman email aktif, tautan atur ulang kata sandi sudah dikirim. Tautan berlaku 1 jam.' : 'Kata sandi baru sudah berlaku dan semua sesi lama dikeluarkan. Silakan masuk.' }}
        </p>
        <Button size="lg" @click="emit('kembali')">Ke halaman Masuk</Button>
      </div>
      <form v-else class="kartu flex w-full flex-col gap-5 p-5 sm:p-8" @submit.prevent="kirim">
        <div>
          <h1 class="text-3xl font-bold tracking-tight">{{ mode === 'lupa' ? 'Lupa kata sandi' : 'Kata sandi baru' }}</h1>
          <p class="mt-2 text-sm leading-relaxed text-muted-foreground">{{ mode === 'lupa' ? 'Masukkan email akun Anda. Kami kirim tautan untuk memilih kata sandi baru.' : 'Pilih kata sandi baru (minimal 8 karakter).' }}</p>
        </div>
        <Bidang v-if="mode === 'lupa'" label="Email"><input v-model="email" type="email" autocomplete="username" required class="isian min-h-11" /></Bidang>
        <template v-else>
          <Alert v-if="!token" role="alert" variant="critical" message="Tautan tidak lengkap. Minta tautan baru dari halaman Lupa kata sandi." />
          <Bidang label="Kata sandi baru"><input v-model="sandi" type="password" autocomplete="new-password" required minlength="8" maxlength="1024" class="isian min-h-11" /></Bidang>
          <Bidang label="Ulangi kata sandi baru"><input v-model="ulang" type="password" autocomplete="new-password" required minlength="8" maxlength="1024" class="isian min-h-11" /></Bidang>
        </template>
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <Button :disabled="sibuk || (mode === 'atur' && !token)" size="lg" type="submit">{{ sibuk ? 'Memproses…' : mode === 'lupa' ? 'Kirim tautan' : 'Simpan kata sandi' }}</Button>
      </form>
    </main>
  </div>
</template>
