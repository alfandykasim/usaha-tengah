<script setup lang="ts">
import { pesanInline } from '@/lib/toast'
import HalamanPanel from './components/HalamanPanel.vue'
import { onMounted, ref } from 'vue'
import { Button } from '@idds/vue'
import { api } from '@/lib/api'
import { useLayout } from '@/lib/layout'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import PengaturanMerek from './PengaturanMerek.vue'
import PengaturanSmtp from './PengaturanSmtp.vue'
import TabHalaman from './components/TabHalaman.vue'
import { useParam } from '@/lib/rute'

interface Settings {
  penerbit: { aktif: boolean; enkripsi: boolean; database: boolean; bawaan: boolean }
  skema: { min: number; maks: number; database: boolean; bawaan: [number, number] }
}
const sections = { penerbit: 'Penerbitan serial', skema: 'Versi skema sinkron' }
type Section = keyof typeof sections
const emit = defineEmits<{ keluar: [] }>()
const TAB = [{ id: 'umum', label: 'Umum' }, { id: 'aplikasi', label: 'Aplikasi' }, { id: 'smtp', label: 'Email (SMTP)' }] as const
const tab = useParam('tab', 'umum', true)
const { desktop } = useLayout()
const path = '/admin/pengaturan'
const data = ref<Settings>()
const current = ref<Section>()
const resetting = ref(false)
const key = ref('')
const field = ref<HTMLInputElement>()
const lower = ref(1)
const upper = ref(1000)
const busy = ref(false)
const error = ref('')
const notice = ref('')

function handle(e: unknown) {
  if ((e as { status?: number }).status === 401) emit('keluar')
  else error.value = pesanInline(e)
}
async function load() {
  error.value = ''
  try { data.value = await api<Settings>(path) }
  catch (e) { data.value = undefined; handle(e) }
}
function edit(section: Section, reset = false) {
  if (!data.value) return
  notice.value = error.value = key.value = ''
  lower.value = data.value.skema.min
  upper.value = data.value.skema.maks
  resetting.value = reset
  current.value = section
}
function close() {
  if (busy.value) return
  key.value = error.value = ''
  current.value = undefined
}
async function save() {
  if (busy.value || !current.value) return
  const section = current.value
  const body = resetting.value ? { aksi: 'reset_' + section }
    : section === 'penerbit' ? { aksi: section, kunci: key.value.trim() }
    : { aksi: section, min: lower.value, maks: upper.value }
  const message = sections[section] + (resetting.value ? ' kembali memakai bawaan server.' : ' berhasil disimpan.')
  busy.value = true
  error.value = ''
  try {
    await api(path, { method: 'PUT', body: JSON.stringify(body), sukses: message })
    notice.value = message
    key.value = ''
    current.value = undefined
    await load()
  } catch (e) {
    handle(e)
    field.value?.focus()
  } finally { busy.value = false }
}
onMounted(load)
</script>

<template>
  <HalamanPanel judul="Pengaturan sistem" deskripsi="Perubahan langsung berlaku untuk semua tenant. Tanpa pengaturan di database, sistem mengikuti bawaan server (.env).">
    <template #tab><TabHalaman v-model="tab" :tabs="TAB" label="Bagian pengaturan sistem" /></template>
    <PengaturanMerek v-if="tab === 'aplikasi'" />
    <PengaturanSmtp v-else-if="tab === 'smtp'" @keluar="emit('keluar')" />
    <template v-else>
    <p v-if="notice" role="status" class="text-sm text-green-800">{{ notice }}</p>
    <div v-if="!data && error" role="alert" class="space-y-3">
      <p class="text-destructive">{{ error }}</p>
      <Button hierarchy="secondary" @click="load">Coba lagi</Button>
    </div>
    <p v-else-if="!data">Memuat pengaturan…</p>
    <div v-else class="divide-y rounded-xl border bg-card">
      <section v-for="(title, section) in sections" :key="section" :class="desktop ? 'grid grid-cols-[1fr_auto] gap-6 p-6' : 'space-y-4 p-4'">
        <div class="min-w-0 space-y-2 text-sm">
          <h2 class="text-base font-semibold">{{ title }}</h2>
          <p class="font-medium">
            {{ section === 'penerbit' ? (data.penerbit.aktif ? 'Aktif' : data.penerbit.database ? 'Kunci tidak dapat dibaca' : 'Belum aktif') : data.skema.min + ' – ' + data.skema.maks }}
            <span class="font-normal text-muted-foreground"> · {{ data[section].database ? 'Database' : 'Bawaan server' }}</span>
          </p>
          <template v-if="section === 'penerbit'">
            <p class="text-muted-foreground">Gunakan kunci privat dari alat buat-serial UsahaKu. Kunci disimpan terenkripsi dan tidak ditampilkan kembali.</p>
            <p v-if="!data.penerbit.enkripsi" class="break-words text-amber-900">Untuk menyimpan kunci di database, atur KUNCI_ENKRIPSI_SINKRON di .env lalu mulai ulang server.</p>
          </template>
          <p v-else class="text-muted-foreground">Kantor dengan versi di luar rentang ini tidak dapat mengirim data. Bawaan server {{ data.skema.bawaan.join(' – ') }}.</p>
        </div>
        <div class="flex flex-wrap items-start gap-2" :class="desktop && 'w-44 flex-col items-stretch'">
          <Button v-if="section === 'skema' || data.penerbit.enkripsi" hierarchy="secondary" :disabled="busy" @click="edit(section)">{{ section === 'skema' ? 'Ubah rentang' : data.penerbit.database ? 'Ganti kunci' : 'Atur kunci' }}</Button>
          <Button v-if="data[section].database" hierarchy="secondary" :disabled="busy" :aria-label="'Gunakan bawaan untuk ' + title" @click="edit(section, true)">Gunakan bawaan</Button>
        </div>
      </section>
    </div>
    <Lembar v-if="current && data" :judul="resetting ? 'Gunakan bawaan server?' : sections[current]" @tutup="close">
      <form id="system-form" class="space-y-4 text-sm" @submit.prevent="save">
        <p v-if="resetting">Pengaturan {{ sections[current].toLowerCase() }} di database akan dihapus. {{ current === 'skema' ? 'Rentang akan kembali ke ' + data.skema.bawaan.join(' – ') + '.' : data.penerbit.bawaan ? 'Server akan memakai kunci dari .env.' : 'Penerbitan serial baru akan dinonaktifkan karena .env belum berisi kunci.' }}</p>
        <Bidang v-else-if="current === 'penerbit'" label="Kunci privat penerbit" hint="Masukkan 64 karakter heksadesimal dari berkas ~/.usahaku/serial-signing.key milik penerbit.">
          <input ref="field" v-model="key" type="password" required autocomplete="new-password" class="isian" pattern="[0-9a-fA-F]{64}" title="Isi 64 karakter heksadesimal (0–9, a–f)." :aria-invalid="error ? 'true' : undefined" @input="error = ''" />
        </Bidang>
        <div v-else class="grid gap-4" :class="desktop && 'grid-cols-2'">
          <Bidang label="Versi minimum"><input v-model.number="lower" type="number" class="isian" required min="1" max="9007199254740991" /></Bidang>
          <Bidang label="Versi maksimum"><input v-model.number="upper" type="number" class="isian" required :min="lower || 1" max="9007199254740991" /></Bidang>
        </div>
        <p v-if="error" role="alert" class="text-destructive">{{ error }}</p>
        <div class="flex justify-end gap-2 border-t pt-4">
          <Button type="button" hierarchy="secondary" :disabled="busy" @click="close">Batal</Button>
          <Button type="submit" :disabled="busy">{{ busy ? 'Menyimpan…' : resetting ? 'Gunakan bawaan' : 'Simpan' }}</Button>
        </div>
      </form>
    </Lembar>
    </template>
  </HalamanPanel>
</template>
