<script setup lang="ts">
import { Button } from '@idds/vue'
import { ref } from 'vue'
import Bidang from './Bidang.vue'
import MerekAplikasi from './components/MerekAplikasi.vue'
import { api } from '@/lib/api'
import { aplikasi, muatAplikasi } from '@/lib/aplikasi'
import { konfirmasi } from '@/lib/konfirmasi'
import { toastGalat, toastSukses } from '@/lib/toast'

// Pengaturan sistem → Aplikasi: nama, deskripsi, dan logo yang tampil di halaman Masuk, Landing page, dan sidebar.
const nama = ref(aplikasi.nama)
const deskripsi = ref(aplikasi.deskripsi)
const sibuk = ref(false)
const berkas = ref<HTMLInputElement>()
const MAKS = 512 * 1024

async function simpan() {
  if (sibuk.value) return
  sibuk.value = true
  try {
    await api('/admin/aplikasi', { method: 'PUT', body: JSON.stringify({ nama: nama.value, deskripsi: deskripsi.value }), sukses: 'Nama dan deskripsi aplikasi tersimpan.' })
    await muatAplikasi()
  } catch {
    // Toast galat sudah tampil dari api().
  } finally {
    sibuk.value = false
  }
}

async function unggah(e: Event) {
  const input = e.target as HTMLInputElement
  const f = input.files?.[0]
  input.value = ''
  if (!f) return
  if (f.size > MAKS) return toastGalat('Logo maksimal 512 KB.', 'Logo terlalu besar')
  sibuk.value = true
  try {
    const res = await fetch('/api/v1/admin/aplikasi/logo', { method: 'POST', credentials: 'same-origin', headers: { 'Content-Type': 'application/octet-stream' }, body: f })
    if (!res.ok) throw new Error((await res.json().catch(() => ({})))?.error?.pesan ?? 'Logo gagal diunggah.')
    toastSukses('Logo diperbarui.')
    await muatAplikasi()
  } catch (err) {
    toastGalat((err as Error).message)
  } finally {
    sibuk.value = false
  }
}

async function hapusLogo() {
  if (!(await konfirmasi({ judul: 'Hapus logo?', pesan: 'Logo diganti ikon bawaan di halaman Masuk, Landing page, dan sidebar.', ok: 'Hapus logo', bahaya: true }))) return
  sibuk.value = true
  try {
    await api('/admin/aplikasi/logo', { method: 'DELETE', sukses: 'Logo dihapus.' })
    await muatAplikasi()
  } catch {
    // Toast galat sudah tampil dari api().
  } finally {
    sibuk.value = false
  }
}
</script>

<template>
  <form class="kartu flex flex-col gap-5 p-5" data-testid="form-merek" @submit.prevent="simpan">
    <div>
      <h2 class="text-lg font-semibold">Identitas aplikasi</h2>
      <p class="mt-1 text-sm text-muted-foreground">Nama, deskripsi, dan logo tampil di halaman Masuk, Landing page, sidebar, judul tab peramban, dan ikon tab.</p>
    </div>
    <div class="grid gap-4 sm:grid-cols-2">
      <Bidang label="Nama aplikasi" hint="Maksimal 60 karakter."><input v-model="nama" class="isian" required maxlength="60" /></Bidang>
      <Bidang label="Deskripsi singkat" hint="Maksimal 200 karakter; dipakai di footer Landing dan deskripsi halaman."><input v-model="deskripsi" class="isian" maxlength="200" /></Bidang>
    </div>
    <div><Button type="submit" :disabled="sibuk">{{ sibuk ? 'Menyimpan…' : 'Simpan' }}</Button></div>
  </form>
  <section class="kartu flex flex-col gap-4 p-5" aria-labelledby="h-logo">
    <div>
      <h2 id="h-logo" class="text-lg font-semibold">Logo</h2>
      <p class="mt-1 text-sm text-muted-foreground">PNG, JPEG, WebP, atau SVG, maksimal 512 KB. Gambar persegi paling rapi.</p>
    </div>
    <div class="flex flex-wrap items-center gap-4">
      <span class="rounded-xl border bg-background p-3 text-base font-bold" data-testid="pratinjau-merek"><MerekAplikasi kotak="primer" /></span>
      <input ref="berkas" type="file" accept="image/png,image/jpeg,image/webp,image/svg+xml" class="sr-only" aria-label="Pilih berkas logo" data-testid="berkas-logo" @change="unggah" />
      <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="berkas?.click()">{{ aplikasi.logoUrl ? 'Ganti logo' : 'Unggah logo' }}</Button>
      <Button v-if="aplikasi.logoUrl" type="button" hierarchy="secondary" :disabled="sibuk" data-testid="hapus-logo" @click="hapusLogo">Hapus logo</Button>
    </div>
  </section>
</template>
