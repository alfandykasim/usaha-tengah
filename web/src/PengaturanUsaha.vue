<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import Bidang from './Bidang.vue'
import { useLayout } from '@/lib/layout'
import { Button } from '@idds/vue'
import { api } from '@/lib/api'

interface Profil {
  nama: string
  email_kontak: string | null
  telepon: string | null
}

const { desktop } = useLayout()
const emit = defineEmits<{ keluar: []; tersimpan: [nama: string] }>()
const profil = ref<Profil | null>(null)
const nama = ref('')
const email = ref('')
const telepon = ref('')
const memuat = ref(false)
const menyimpan = ref(false)
const galat = ref('')
const berhasil = ref(false)

const adaPerubahan = computed(() => profil.value !== null && (
  nama.value.trim() !== profil.value.nama
  || (email.value.trim() || null) !== profil.value.email_kontak
  || (telepon.value.trim() || null) !== profil.value.telepon
))

function isi(data: Profil) {
  profil.value = data
  nama.value = data.nama
  email.value = data.email_kontak ?? ''
  telepon.value = data.telepon ?? ''
}

function tangani(error: unknown) {
  if ((error as { status?: number }).status === 401) {
    emit('keluar')
    return
  }
  galat.value = (error as Error).message
}

async function muat() {
  memuat.value = true
  galat.value = ''
  try {
    isi(await api<Profil>('/tenant/profil'))
  } catch (error) {
    tangani(error)
  } finally {
    memuat.value = false
  }
}

async function simpan() {
  if (menyimpan.value || !adaPerubahan.value) return
  menyimpan.value = true
  galat.value = ''
  berhasil.value = false
  try {
    const data = await api<Profil>('/tenant/profil', {
      method: 'PUT',
      body: JSON.stringify({ nama: nama.value, email_kontak: email.value, telepon: telepon.value }),
    })
    isi(data)
    emit('tersimpan', data.nama)
    berhasil.value = true
  } catch (error) {
    tangani(error)
  } finally {
    menyimpan.value = false
  }
}

onMounted(muat)
</script>

<template>
  <main class="mx-auto flex max-w-3xl flex-col gap-5 px-4 py-6 lg:px-8">
    <header>
      <h1 class="text-2xl font-bold">Pengaturan usaha</h1>
      <p class="text-sm text-muted-foreground">Ubah nama usaha yang tampil di dasbor dan simpan informasi kontaknya.</p>
    </header>

    <p v-if="memuat" role="status" class="text-sm text-muted-foreground">Memuat profil usaha…</p>
    <p v-if="galat" role="alert" class="rounded-lg border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">{{ galat }}</p>
    <Button v-if="galat && !profil && !memuat" hierarchy="secondary" class="self-start" @click="muat">Coba lagi</Button>
    <p v-if="berhasil && !adaPerubahan" role="status" class="rounded-lg border border-emerald-300 bg-emerald-50 px-3 py-2 text-sm text-emerald-900">Profil usaha tersimpan.</p>

    <form v-if="profil" class="kartu p-4 sm:p-6" @submit.prevent="simpan">
      <fieldset :disabled="menyimpan" class="grid gap-4 sm:grid-cols-2">
        <Bidang label="Nama usaha" class="sm:col-span-2">
          <input v-model="nama" class="isian" autocomplete="organization" required maxlength="120" />
        </Bidang>
        <Bidang label="Email kontak" hint="Opsional. Email masuk akun tetap sama.">
          <input v-model="email" class="isian" type="email" autocomplete="email" maxlength="254" />
        </Bidang>
        <Bidang label="Nomor telepon" hint="Opsional. Contoh: +62 812-3456-7890.">
          <input v-model="telepon" class="isian" type="tel" autocomplete="tel" maxlength="40" />
        </Bidang>
        <div v-if="desktop" class="flex items-center gap-2 sm:col-span-2">
          <Button type="submit" :disabled="menyimpan || !adaPerubahan">{{ menyimpan ? 'Menyimpan…' : 'Simpan perubahan' }}</Button>
          <Button v-if="adaPerubahan" type="button" hierarchy="secondary" @click="isi(profil)">Batalkan</Button>
        </div>
      </fieldset>
      <div v-if="!desktop" data-testid="bilah-simpan" class="sticky bottom-14 -mx-4 mt-4 flex gap-2 border-t bg-background px-4 py-3">
        <Button v-if="adaPerubahan" type="button" hierarchy="secondary" size="lg" @click="isi(profil)">Batalkan</Button>
        <Button type="submit" size="lg" class="flex-1" :disabled="menyimpan || !adaPerubahan">{{ menyimpan ? 'Menyimpan…' : 'Simpan perubahan' }}</Button>
      </div>
    </form>
  </main>
</template>
