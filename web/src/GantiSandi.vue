<script setup lang="ts">
import { pesanInline, toastGalat } from '@/lib/toast'
import HalamanPanel from './components/HalamanPanel.vue'
import { ref } from 'vue'
import Bidang from './Bidang.vue'
import DuaLangkah from './DuaLangkah.vue'
import PilihTampilan from './components/PilihTampilan.vue'
import { t } from '@/lib/tampilan'
import { useLayout } from '@/lib/layout'
import { Button } from '@idds/vue'
import { api } from '@/lib/api'

const { desktop } = useLayout()
const emit = defineEmits<{ tutup: []; keluar: [] }>()
const lama = ref('')
const baru = ref('')
const ulang = ref('')
const galat = ref('')
const berhasil = ref(false)

async function kirim() {
  galat.value = ''
  berhasil.value = false
  if (baru.value !== ulang.value) {
    toastGalat('Kata sandi baru dan pengulangannya tidak sama.')
    return
  }
  try {
    await api('/auth/ganti-kata-sandi', {
      method: 'POST',
      body: JSON.stringify({ kata_sandi_lama: lama.value, kata_sandi_baru: baru.value }),
      sukses: 'Kata sandi diganti. Sesi di perangkat lain diakhiri.',
    })
    lama.value = baru.value = ulang.value = ''
    berhasil.value = true
  } catch (e) {
    if ((e as { status?: number }).status === 401) return emit('keluar')
    galat.value = pesanInline(e)
  }
}
</script>

<template>
  <HalamanPanel judul="Keamanan akun" deskripsi="Ganti kata sandi, atur verifikasi dua langkah, dan pilih tema serta bahasa." lebar="sempit">
  <form class="kartu flex flex-col gap-3 p-5" aria-labelledby="judul-sandi" @submit.prevent="kirim">
    <h2 id="judul-sandi" class="text-lg font-semibold">Ganti kata sandi</h2>
    <p class="text-sm text-muted-foreground">Kata sandi baru berlaku segera dan mengeluarkan akun ini dari perangkat lain.</p>
    <Bidang label="Kata sandi lama"><input v-model="lama" type="password" required autocomplete="current-password" aria-label="Kata sandi lama" class="isian" /></Bidang>
    <Bidang label="Kata sandi baru" hint="Minimal 8 karakter dan harus berbeda dari yang lama."><input v-model="baru" type="password" required minlength="8" autocomplete="new-password" aria-label="Kata sandi baru" class="isian" /></Bidang>
    <Bidang label="Ulangi kata sandi baru"><input v-model="ulang" type="password" required autocomplete="new-password" aria-label="Ulangi kata sandi baru" class="isian" /></Bidang>
    <p v-if="galat" role="alert" class="text-sm text-red-600">{{ galat }}</p>
    <p v-if="berhasil" role="status" class="text-sm text-green-700">Kata sandi diganti. Sesi di perangkat lain diakhiri.</p>
    <div :class="desktop ? 'flex gap-2' : 'flex flex-col gap-2'">
      <Button type="submit" :size="desktop ? 'md' : 'lg'">Simpan</Button>
      <Button type="button" hierarchy="secondary" :size="desktop ? 'md' : 'lg'" @click="emit('tutup')">Tutup</Button>
    </div>
  </form>
  <DuaLangkah @keluar="emit('keluar')" />
  <section class="kartu flex flex-col gap-3 p-5" aria-labelledby="judul-tampilan" data-testid="pengaturan-tampilan">
    <h2 id="judul-tampilan" class="text-lg font-semibold">{{ t('Tampilan') }}</h2>
    <p class="text-sm text-muted-foreground">{{ t('Tema dan bahasa tersimpan di browser ini.') }}</p>
    <PilihTampilan />
  </section>
  </HalamanPanel>
</template>
