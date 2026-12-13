<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import { Button } from '@idds/vue'
import { api } from '@/lib/api'
import { useLayout } from '@/lib/layout'

interface Akun {
  id: string
  email: string
  role: 'owner' | 'manajer'
  aktif: boolean
  tenants: { id: string; nama: string }[]
}

const emit = defineEmits<{ keluar: [] }>()
const { desktop } = useLayout()
const akun = ref<Akun[]>([])
const pencarian = ref('')
const peran = ref('')
const memuat = ref(false)
const siap = ref(false)
const menyimpan = ref(false)
const galat = ref('')
const info = ref('')
const sasaran = ref<Akun | null>(null)
const sandi = ref('')
const inputSandi = ref<HTMLInputElement | null>(null)

const namaPeran = { owner: 'Pemilik', manajer: 'Manajer' }
const hasil = computed(() => {
  const kata = pencarian.value.trim().toLowerCase()
  return akun.value.filter((item) =>
    (!peran.value || item.role === peran.value)
    && (item.email.toLowerCase().includes(kata) || item.tenants.some((t) => t.nama.toLowerCase().includes(kata))),
  )
})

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
    akun.value = await api<Akun[]>('/admin/pengguna')
    siap.value = true
  } catch (error) {
    tangani(error)
  } finally {
    memuat.value = false
  }
}

async function buka(item: Akun) {
  sasaran.value = item
  sandi.value = galat.value = info.value = ''
  await nextTick()
  inputSandi.value?.focus()
}

function tutup() {
  sasaran.value = null
  sandi.value = galat.value = ''
}

async function simpan() {
  const item = sasaran.value
  if (!item || menyimpan.value) return
  menyimpan.value = true
  galat.value = ''
  try {
    await api(`/admin/pengguna/${item.id}/reset-kata-sandi`, {
      method: 'POST',
      body: JSON.stringify({ kata_sandi: sandi.value }),
    })
    tutup()
    info.value = `Kata sandi ${item.email} sudah direset dan semua sesinya diakhiri.`
  } catch (error) {
    tangani(error)
  } finally {
    menyimpan.value = false
  }
}

watch(hasil, (items) => {
  if (sasaran.value && !items.includes(sasaran.value) && !menyimpan.value) tutup()
})
// Saat layout berganti, formulir reset pindah antara baris (desktop) dan panel (mobile); isiannya tetap.
watch(desktop, async () => {
  if (!sasaran.value) return
  await nextTick()
  inputSandi.value?.focus()
})
onMounted(muat)
</script>

<template>
  <main class="mx-auto flex max-w-5xl flex-col gap-5 px-4 py-6 lg:px-8">
    <header>
      <h1 class="text-2xl font-bold">Pengguna tenant</h1>
      <p class="text-sm text-muted-foreground">Cari pemilik atau manajer lintas tenant dan bantu pengguna yang lupa kata sandi.</p>
    </header>

    <p v-if="info" role="status" class="rounded-lg border border-emerald-300 bg-emerald-50 px-3 py-2 text-sm text-emerald-900">{{ info }}</p>
    <p v-if="memuat" role="status" class="text-sm text-muted-foreground">Memuat pengguna…</p>
    <div v-if="galat && !sasaran" class="flex flex-wrap items-center gap-2">
      <p role="alert" class="text-sm text-destructive">{{ galat }}</p>
      <Button v-if="!siap" hierarchy="secondary" :class="!desktop && 'min-h-11'" @click="muat">Coba lagi</Button>
    </div>

    <section v-if="siap" class="kartu flex flex-col gap-4 p-4 sm:p-6" aria-labelledby="judul-daftar-akun">
      <h2 id="judul-daftar-akun" class="text-lg font-semibold">Daftar pengguna</h2>
      <div class="grid gap-3" :class="desktop && 'grid-cols-[1fr_12rem]'">
        <Bidang label="Cari email atau nama usaha">
          <input v-model="pencarian" :disabled="menyimpan" type="search" class="isian" :class="!desktop && 'min-h-11'" />
        </Bidang>
        <Bidang label="Peran">
          <select v-model="peran" :disabled="menyimpan" class="isian" :class="!desktop && 'min-h-11'">
            <option value="">Semua peran</option>
            <option value="owner">Pemilik</option>
            <option value="manajer">Manajer</option>
          </select>
        </Bidang>
      </div>
      <p v-if="!hasil.length" class="text-sm text-muted-foreground">{{ akun.length ? 'Tidak ada pengguna yang cocok dengan filter.' : 'Belum ada pengguna tenant.' }}</p>
      <ul v-else-if="desktop" class="divide-y" data-testid="akun-tenant">
        <li v-for="item in hasil" :key="item.id" class="flex flex-col gap-3 py-3">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="min-w-0">
              <p class="break-all font-medium">{{ item.email }}</p>
              <p class="text-sm text-muted-foreground">{{ namaPeran[item.role] }} · {{ item.aktif ? 'Aktif' : 'Nonaktif' }} · {{ item.tenants.map(t => t.nama).join(', ') }}</p>
            </div>
            <Button :disabled="menyimpan" hierarchy="secondary" size="sm" @click="buka(item)">Reset kata sandi</Button>
          </div>
          <form v-if="sasaran?.id === item.id" class="flex flex-col gap-3 rounded-lg border bg-muted/40 p-3" @submit.prevent="simpan">
            <p class="text-sm">Sesi aktif pengguna ini akan diakhiri. Sampaikan kata sandi sementara secara pribadi.</p>
            <p v-if="galat" role="alert" class="text-sm text-destructive">{{ galat }}</p>
            <Bidang label="Kata sandi sementara" hint="Minimal 8 karakter.">
              <input :ref="(el) => { inputSandi = el as HTMLInputElement | null }" v-model="sandi" :disabled="menyimpan" required minlength="8" maxlength="1024" type="password" autocomplete="new-password" class="isian" />
            </Bidang>
            <div class="flex flex-wrap gap-2">
              <Button :disabled="menyimpan" type="submit">{{ menyimpan ? 'Mereset…' : 'Reset dan akhiri sesi' }}</Button>
              <Button :disabled="menyimpan" type="button" hierarchy="secondary" @click="tutup">Batal</Button>
            </div>
          </form>
        </li>
      </ul>
      <!-- Mobile: kartu ringkas; reset kata sandi dibuka di panel terpisah. -->
      <ul v-else class="flex flex-col gap-2" data-testid="akun-tenant">
        <li v-for="item in hasil" :key="item.id" class="flex flex-col gap-2 rounded-lg border p-3">
          <p class="break-all font-medium">{{ item.email }}</p>
          <p class="text-sm text-muted-foreground">{{ namaPeran[item.role] }} · {{ item.aktif ? 'Aktif' : 'Nonaktif' }} · {{ item.tenants.map(t => t.nama).join(', ') }}</p>
          <Button :disabled="menyimpan" hierarchy="secondary" class="min-h-11 self-start" @click="buka(item)">Reset kata sandi</Button>
        </li>
      </ul>
    </section>

    <Lembar v-if="!desktop && sasaran" judul="Reset kata sandi" @tutup="tutup">
      <form class="flex flex-col gap-3" @submit.prevent="simpan">
        <p class="break-all text-sm font-medium">{{ sasaran.email }}</p>
        <p class="text-sm">Sesi aktif pengguna ini akan diakhiri. Sampaikan kata sandi sementara secara pribadi.</p>
        <p v-if="galat" role="alert" class="text-sm text-destructive">{{ galat }}</p>
        <Bidang label="Kata sandi sementara" hint="Minimal 8 karakter.">
          <input :ref="(el) => { inputSandi = el as HTMLInputElement | null }" v-model="sandi" :disabled="menyimpan" required minlength="8" maxlength="1024" type="password" autocomplete="new-password" class="isian min-h-11" />
        </Bidang>
        <div class="flex flex-wrap justify-end gap-2 pt-2">
          <Button :disabled="menyimpan" type="button" hierarchy="secondary" class="min-h-11" @click="tutup">Batal</Button>
          <Button :disabled="menyimpan" type="submit" class="min-h-11">{{ menyimpan ? 'Mereset…' : 'Reset dan akhiri sesi' }}</Button>
        </div>
      </form>
    </Lembar>
  </main>
</template>
