<script setup lang="ts">
import { pesanInline } from '@/lib/toast'
import HalamanPanel from './components/HalamanPanel.vue'
import { computed, onMounted, ref, watch } from 'vue'
import PilihUsaha from './components/PilihUsaha.vue'
import { denganUsaha } from '@/lib/usaha'
import { useParam } from '@/lib/rute'
import Bidang from './Bidang.vue'
import { useLayout } from '@/lib/layout'
import { Button } from '@idds/vue'
import { api } from '@/lib/api'

interface Profil {
  nama: string
  email_kontak: string | null
  telepon: string | null
}

const props = defineProps<{ usaha?: { id: string; nama: string }[] }>()
const pilihan = useParam('usaha')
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
  galat.value = pesanInline(error)
}

async function muat() {
  memuat.value = true
  galat.value = ''
  try {
    isi(await api<Profil>(denganUsaha('/tenant/profil', pilihan.value)))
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
    const data = await api<Profil>(denganUsaha('/tenant/profil', pilihan.value), {
      method: 'PUT',
      body: JSON.stringify({ nama: nama.value, email_kontak: email.value, telepon: telepon.value }),
      sukses: 'Profil usaha tersimpan.',
    })
    isi(data)
    // Nama di sidebar adalah usaha pertama akun; hanya itu yang ikut berubah.
    if (!pilihan.value) emit('tersimpan', data.nama)
    berhasil.value = true
  } catch (error) {
    tangani(error)
  } finally {
    menyimpan.value = false
  }
}

watch(pilihan, muat)
onMounted(muat)
</script>

<template>
  <HalamanPanel judul="Pengaturan usaha" deskripsi="Ubah nama usaha yang tampil di dasbor dan simpan informasi kontaknya." lebar="sempit">

    <PilihUsaha v-model="pilihan" :usaha="props.usaha ?? []" />
    <p v-if="memuat" role="status" class="text-sm text-muted-foreground">Memuat profil usaha…</p>
    <p v-if="galat" role="alert" class="rounded-lg border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">{{ galat }}</p>
    <Button v-if="galat && !profil && !memuat" hierarchy="secondary" class="self-start" @click="muat">Coba lagi</Button>
    <p v-if="berhasil && !adaPerubahan" role="status" class="rounded-lg border border-emerald-300 bg-emerald-50 px-3 py-2 text-sm text-emerald-900">Profil usaha tersimpan.</p>

    <form v-if="profil" class="kartu p-5" @submit.prevent="simpan">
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
    <section class="kartu flex flex-col gap-3 p-5" aria-labelledby="h-ekspor-usaha">
      <h2 id="h-ekspor-usaha" class="text-lg font-semibold">Unduh semua data usaha</h2>
      <p class="text-sm text-muted-foreground">Satu file JSON berisi semua kantor dan semua data yang sudah dikirim aplikasi UsahaKu (produk, transaksi, pelanggan, stok, dan lainnya). Simpan sebagai arsip atau bawa ke sistem lain. Setiap unduhan dicatat di audit log.</p>
      <div><a :href="denganUsaha('/api/v1/usaha/ekspor', pilihan)" download data-testid="ekspor-usaha" class="inline-flex min-h-11 items-center rounded-lg border px-4 text-sm font-semibold hover:bg-accent">Unduh data usaha (.json)</a></div>
    </section>
  </HalamanPanel>
</template>
