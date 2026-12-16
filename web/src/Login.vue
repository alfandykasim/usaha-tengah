<script setup lang="ts">
import { pesanInline, toastGalat } from '@/lib/toast'
import { version as versi } from '../package.json'
import { nextTick, onMounted, ref } from 'vue'
import { Alert, Button } from '@idds/vue'
import Bidang from './Bidang.vue'
import MerekAplikasi from './components/MerekAplikasi.vue'
import { ArrowLeft } from '@lucide/vue'
import { api } from '@/lib/api'
import { t } from '@/lib/tampilan'
import PilihTampilan from './components/PilihTampilan.vue'

const emit = defineEmits<{ masuk: []; kembali: []; lupa: [] }>()
const email = ref('')
const kataSandi = ref('')
const galat = ref('')
const mengirim = ref(false)
// Akun dengan verifikasi dua langkah: kata sandi benar memberi tantangan yang ditukar dengan kode 6 digit.
const tantangan = ref('')
const kode = ref('')
const inputKode = ref<HTMLInputElement | null>(null)
// Hanya ada bila server menyalakan DEV_LOGIN=1 (404 → tidak tampil).
const akunDev = ref<{ email: string; role: string }[]>([])
// Server baru tanpa superadmin: form pengaturan awal menggantikan form masuk.
const awal = ref(false)
const ulangi = ref('')
async function aturAwal() {
  if (mengirim.value) return
  if (kataSandi.value !== ulangi.value) return toastGalat(t('Kata sandi dan pengulangannya tidak sama.'))
  mengirim.value = true
  try {
    await api('/auth/awal', { method: 'POST', body: JSON.stringify({ email: email.value, kata_sandi: kataSandi.value }), sukses: t('Superadmin dibuat. Selamat datang!') })
    emit('masuk')
  } catch (e) {
    if ((e as { status?: number }).status === 409) awal.value = false
  } finally {
    mengirim.value = false
  }
}
onMounted(async () => {
  awal.value = (await api<{ perlu: boolean }>('/auth/awal').catch(() => null))?.perlu === true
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
    const hasil = await api<{ perlu_2fa?: boolean; tantangan?: string }>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email: email.value, kata_sandi: kataSandi.value }),
    })
    if (hasil?.perlu_2fa && hasil.tantangan) {
      tantangan.value = hasil.tantangan
      kataSandi.value = ''
      await nextTick()
      inputKode.value?.focus()
      return
    }
    emit('masuk')
  } catch (e) {
    galat.value = pesanInline(e)
  } finally {
    mengirim.value = false
  }
}

async function verifikasi() {
  if (mengirim.value) return
  mengirim.value = true
  galat.value = ''
  try {
    await api('/auth/login/2fa', {
      method: 'POST',
      body: JSON.stringify({ tantangan: tantangan.value, kode: kode.value }),
    })
    emit('masuk')
  } catch (e) {
    galat.value = pesanInline(e)
    kode.value = ''
    // Tantangan habis (waktu, terlalu banyak salah): kembali ke kata sandi.
    if ((e as { status?: number }).status === 401) tantangan.value = ''
  } finally {
    mengirim.value = false
  }
}

function batalVerifikasi() {
  tantangan.value = kode.value = galat.value = ''
}
</script>

<template>
  <div class="min-h-dvh bg-muted">
    <header class="border-b bg-background">
      <div class="mx-auto flex h-16 max-w-7xl items-center justify-between px-4 sm:px-8">
        <span class="font-bold"><MerekAplikasi /></span>
        <div class="flex items-center gap-2">
          <PilihTampilan ringkas />
          <Button hierarchy="tertiary" size="sm" :prefix-icon="ArrowLeft" @click="$emit('kembali')">{{ t('Halaman depan') }}</Button>
        </div>
      </div>
    </header>
    <main class="mx-auto flex max-w-lg flex-col justify-center px-4 py-10 sm:py-20">
      <form v-if="awal" class="kartu flex w-full flex-col gap-5 p-5 sm:p-8" data-testid="pengaturan-awal" @submit.prevent="aturAwal">
        <div>
          <h1 class="text-3xl font-bold tracking-tight">{{ t('Pengaturan awal') }}</h1>
          <p class="mt-2 text-sm leading-relaxed text-muted-foreground">{{ t('Server ini belum punya superadmin. Buat akun superadmin pertama; setelah itu form ini tidak muncul lagi.') }}</p>
        </div>
        <Bidang :label="t('Email superadmin')"><input v-model="email" type="email" autocomplete="username" required class="isian min-h-11" /></Bidang>
        <Bidang :label="t('Kata sandi')" :hint="t('Minimal 8 karakter.')"><input v-model="kataSandi" type="password" autocomplete="new-password" minlength="8" required class="isian min-h-11" /></Bidang>
        <Bidang :label="t('Ulangi kata sandi')"><input v-model="ulangi" type="password" autocomplete="new-password" minlength="8" required class="isian min-h-11" /></Bidang>
        <Button :disabled="mengirim" size="lg" type="submit">{{ mengirim ? t('Memproses…') : t('Buat superadmin') }}</Button>
      </form>
      <form v-else-if="tantangan" class="kartu flex w-full flex-col gap-5 p-5 sm:p-8" data-testid="langkah-2fa" @submit.prevent="verifikasi">
        <div>
          <h1 class="text-3xl font-bold tracking-tight">{{ t('Verifikasi dua langkah') }}</h1>
          <p class="mt-2 text-sm leading-relaxed text-muted-foreground">{{ t('Buka aplikasi autentikator di ponsel Anda, lalu masukkan kode 6 digit untuk akun ini. Ponsel hilang? Masukkan salah satu kode cadangan.') }}</p>
        </div>
        <Bidang :label="t('Kode verifikasi')"><input :ref="(el) => { inputKode = el as HTMLInputElement | null }" v-model="kode" autocomplete="one-time-code" maxlength="11" autocapitalize="characters" required class="isian min-h-11 tracking-widest" /></Bidang>
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <Button :disabled="mengirim" size="lg" type="submit">{{ mengirim ? t('Memeriksa…') : t('Verifikasi') }}</Button>
        <Button type="button" hierarchy="tertiary" :disabled="mengirim" @click="batalVerifikasi">{{ t('Masuk dengan akun lain') }}</Button>
      </form>
      <form v-else class="kartu flex w-full flex-col gap-5 p-5 sm:p-8" @submit.prevent="masuk">
        <div>
          <h1 class="text-3xl font-bold tracking-tight">{{ t('Masuk') }}</h1>
          <p class="mt-2 text-sm leading-relaxed text-muted-foreground">{{ t('Masuk dengan akun usaha Anda untuk membuka dasbor.') }}</p>
        </div>
        <Bidang :label="t('Email')"><input v-model="email" type="email" autocomplete="username" required class="isian min-h-11" /></Bidang>
        <Bidang :label="t('Kata sandi')"><input v-model="kataSandi" type="password" autocomplete="current-password" required class="isian min-h-11" /></Bidang>
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <Button :disabled="mengirim" size="lg" type="submit">{{ mengirim ? t('Memproses…') : t('Masuk') }}</Button>
        <p class="text-sm leading-relaxed text-muted-foreground">{{ t('Lupa kata sandi?') }} <button type="button" class="font-semibold text-primary underline" data-testid="lupa-sandi" @click="emit('lupa')">{{ t('Atur ulang lewat email') }}</button></p>
        <div v-if="akunDev.length" data-testid="akun-dev" class="flex flex-col gap-2 border-t pt-4">
          <p class="text-xs font-medium text-muted-foreground">{{ t('Masuk sebagai (khusus dev, tanpa kata sandi)') }}</p>
          <Button v-for="a in akunDev" :key="a.email" :disabled="mengirim" hierarchy="secondary" size="sm" @click="masukDev(a.email)">
            {{ a.email }} <span class="text-xs text-muted-foreground">{{ a.role }}</span>
          </Button>
        </div>
      </form>
      <p class="mt-4 text-center text-xs text-muted-foreground" data-testid="versi">{{ t('Versi') }} {{ versi }}</p>
    </main>
  </div>
</template>
