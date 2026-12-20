<script setup lang="ts">
import { KeyRound, Power, PowerOff, ShieldOff } from '@lucide/vue'
import TombolAksi from './components/TombolAksi.vue'
import { pesanInline } from '@/lib/toast'
import BilahAlat from './components/BilahAlat.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useParam } from '@/lib/rute'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import { Button } from '@idds/vue'
import { api } from '@/lib/api'
import { konfirmasi } from '@/lib/konfirmasi'

interface Akun {
  id: string
  email: string
  role: 'owner' | 'manajer'
  aktif: boolean
  dua_langkah: boolean
  tenants: { id: string; nama: string }[]
}

const emit = defineEmits<{ keluar: [] }>()
const akun = ref<Akun[]>([])
const pencarian = useParam('cari')
const peran = useParam('peran')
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
  galat.value = pesanInline(error)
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

async function setAktif(a: Akun) {
  if (a.aktif && !(await konfirmasi({ judul: 'Nonaktifkan akun?', pesan: `${a.email} tidak bisa masuk lagi dan semua sesinya diakhiri. Akunnya tidak dihapus dan bisa diaktifkan kembali.`, ok: 'Nonaktifkan', bahaya: true }))) return
  menyimpan.value = true
  try {
    await api(`/admin/pengguna/${a.id}/aktif`, { method: 'PUT', body: JSON.stringify({ aktif: !a.aktif }), sukses: a.aktif ? `${a.email} dinonaktifkan.` : `${a.email} diaktifkan.` })
    await muat()
  } catch (e) {
    galat.value = pesanInline(e)
  } finally {
    menyimpan.value = false
  }
}

async function resetDuaLangkah(a: Akun) {
  if (!(await konfirmasi({ judul: 'Reset verifikasi dua langkah?', pesan: `${a.email} bisa masuk hanya dengan kata sandi sampai menyalakan verifikasi dua langkah lagi. Lakukan hanya bila pemilik akun kehilangan aplikasi autentikatornya dan identitasnya sudah dipastikan.`, ok: 'Reset 2FA', bahaya: true }))) return
  menyimpan.value = true
  try {
    await api(`/admin/pengguna/${a.id}/2fa`, { method: 'DELETE', sukses: `Verifikasi dua langkah ${a.email} direset.` })
    await muat()
  } catch (e) {
    tangani(e)
  } finally {
    menyimpan.value = false
  }
}

const kolom = [
  { label: 'Email', value: (a: Akun) => a.email },
  { label: 'Peran', value: (a: Akun) => namaPeran[a.role] },
  { label: 'Status', value: (a: Akun) => (a.aktif ? 'Aktif' : 'Nonaktif') },
  { label: '2FA', value: (a: Akun) => (a.dua_langkah ? 'Aktif' : 'Tidak') },
  { label: 'Tenant', value: (a: Akun) => a.tenants.map((t) => t.nama).join(', ') || 'Tanpa tenant' },
]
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
      sukses: `Kata sandi ${item.email} direset.`,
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
onMounted(muat)
</script>

<template>
  <HalamanPanel judul="Pengguna tenant" deskripsi="Cari pemilik atau manajer lintas tenant dan bantu pengguna yang lupa kata sandi.">

    <p v-if="info" role="status" class="rounded-lg border border-emerald-300 bg-emerald-50 px-3 py-2 text-sm text-emerald-900">{{ info }}</p>
    <p v-if="memuat" role="status" class="text-sm text-muted-foreground">Memuat pengguna…</p>
    <div v-if="galat && !sasaran" class="flex flex-wrap items-center gap-2">
      <p role="alert" class="text-sm text-destructive">{{ galat }}</p>
      <Button v-if="!siap" hierarchy="secondary" @click="muat">Coba lagi</Button>
    </div>

    <BilahAlat v-if="siap" :muat="muat" :chip="peran ? [{ kunci: 'peran', label: `Peran: ${peran === 'owner' ? 'Pemilik' : 'Manajer'}` }] : []" @hapus="peran = ''" @bersihkan="peran = ''">
      <template #cari><Bidang label="Cari email atau nama usaha" class="min-w-0 flex-1"><input v-model="pencarian" :disabled="menyimpan" type="search" class="isian" /></Bidang></template>
      <Bidang label="Peran">
        <select v-model="peran" :disabled="menyimpan" class="isian">
          <option value="">Semua peran</option>
          <option value="owner">Pemilik</option>
          <option value="manajer">Manajer</option>
        </select>
      </Bidang>
    </BilahAlat>
    <template v-if="siap">
      <KartuData :kosong="!hasil.length" :pesan-kosong="akun.length ? 'Tidak ada pengguna yang cocok dengan filter.' : 'Belum ada pengguna tenant.'">
      <TabelRekaman data-testid="akun-tenant" resource="admin-pengguna" label="pengguna tenant" judul="Daftar pengguna" :rows="hasil" :row-key="(a) => a.id" :columns="kolom">
        <template #field="{ column, value }">
          <span v-if="column === 'Email'" class="break-all font-medium">{{ value }}</span>
          <template v-else>{{ value }}</template>
        </template>
        <template #aksi="{ row: item }">
          <TombolAksi :ikon="item.aktif ? PowerOff : Power" :label="item.aktif ? 'Nonaktifkan' : 'Aktifkan'" :disabled="menyimpan" :data-testid="`aktif-${item.id}`" @click="setAktif(item)"/>
          <TombolAksi :ikon="KeyRound" label="Reset kata sandi" :disabled="menyimpan" @click="buka(item)"/>
          <TombolAksi :ikon="ShieldOff" label="Reset 2FA" v-if="item.dua_langkah" :disabled="menyimpan" :data-testid="`reset-2fa-${item.id}`" @click="resetDuaLangkah(item)"/>
        </template>
      </TabelRekaman>
      </KartuData>
    </template>

    <Lembar v-if="sasaran" judul="Reset kata sandi" @tutup="tutup">
      <form class="flex flex-col gap-3" @submit.prevent="simpan">
        <p class="break-all text-sm font-medium">{{ sasaran.email }}</p>
        <p class="text-sm">Sesi aktif pengguna ini akan diakhiri. Sampaikan kata sandi sementara secara pribadi.</p>
        <p v-if="galat" role="alert" class="text-sm text-destructive">{{ galat }}</p>
        <Bidang label="Kata sandi sementara" hint="Minimal 8 karakter.">
          <input :ref="(el) => { inputSandi = el as HTMLInputElement | null }" v-model="sandi" :disabled="menyimpan" required minlength="8" maxlength="1024" type="password" autocomplete="new-password" class="isian min-h-11" />
        </Bidang>
        <div class="action-group pt-2">
          <Button :disabled="menyimpan" type="button" hierarchy="secondary" @click="tutup">Batal</Button>
          <Button :disabled="menyimpan" type="submit">{{ menyimpan ? 'Mereset…' : 'Reset dan akhiri sesi' }}</Button>
        </div>
      </form>
    </Lembar>
  </HalamanPanel>
</template>
