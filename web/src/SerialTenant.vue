<script setup lang="ts">
import { Alert, Badge, Button } from '@idds/vue'
import { Plus } from '@lucide/vue'
import { computed, ref } from 'vue'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import DaftarRekaman from './components/DaftarRekaman.vue'
import { api } from '@/lib/api'

export interface SerialTenant { id: string; nama: string; berakhir: string | null; status: string; maks_perangkat: number; perangkat_terpakai: number }

const props = defineProps<{ tenant: { id: string; nama: string }; serial: SerialTenant[] }>()
const emit = defineEmits<{ berubah: []; keluar: [] }>()

const formulir = ref<'' | 'buat' | 'daftar'>('')
const akanDicabut = ref<SerialTenant | null>(null)
const galat = ref('')
const info = ref('')
const sibuk = ref(false)
const hasil = ref('') // teks serial baru, tampil sekali
const buat = ref({ nama_di_serial: '', berakhir: '', maks_perangkat: 1, catatan: '' })
const daftar = ref({ serial: '', maks_perangkat: 1, catatan: '' })

const hariIni = () => new Date().toISOString().slice(0, 10)
/** Sisa hari sampai serial berakhir (negatif = sudah lewat). */
function sisaHari(berakhir: string | null) {
  if (!berakhir) return null
  return Math.ceil((Date.parse(`${berakhir}T00:00:00Z`) - Date.parse(`${hariIni()}T00:00:00Z`)) / 86_400_000)
}
function status(s: SerialTenant): { teks: string; variant: 'success' | 'neutral' | 'error' | 'warning' } {
  if (s.status !== 'aktif') return { teks: 'Dicabut', variant: 'neutral' }
  const sisa = sisaHari(s.berakhir)
  if (sisa !== null && sisa < 0) return { teks: 'Kedaluwarsa', variant: 'error' }
  if (sisa !== null && sisa <= 30) return { teks: sisa === 0 ? 'Berakhir hari ini' : `Berakhir ${sisa} hari lagi`, variant: 'warning' }
  return { teks: 'Aktif', variant: 'success' }
}
const tanggal = (s: string | null) => (s ? new Date(`${s}T00:00:00`).toLocaleDateString('id-ID', { dateStyle: 'long' }) : 'Tanpa batas')
const aktifCount = computed(() => props.serial.filter((s) => s.status === 'aktif').length)

async function jalankan(aksi: () => Promise<void>) {
  if (sibuk.value) return false
  sibuk.value = true
  galat.value = ''
  try {
    await aksi()
    return true
  } catch (e) {
    if ((e as { status?: number }).status === 401) emit('keluar')
    else galat.value = (e as Error).message
    return false
  } finally {
    sibuk.value = false
  }
}

function buka(jenis: 'buat' | 'daftar') {
  galat.value = ''
  formulir.value = jenis
}

const kirimBuat = async () => {
  const ok = await jalankan(async () => {
    const r = await api<{ serial: string }>('/admin/serial/buat', {
      method: 'POST',
      body: JSON.stringify({ tenant_id: props.tenant.id, ...buat.value, catatan: buat.value.catatan || undefined }),
      cache: 'no-store',
    })
    hasil.value = r.serial
    buat.value = { nama_di_serial: '', berakhir: '', maks_perangkat: 1, catatan: '' }
    emit('berubah')
  })
  if (ok) formulir.value = ''
}

const kirimDaftar = async () => {
  const ok = await jalankan(async () => {
    await api('/admin/serial', {
      method: 'POST',
      body: JSON.stringify({ tenant_id: props.tenant.id, ...daftar.value, catatan: daftar.value.catatan || undefined }),
    })
    daftar.value = { serial: '', maks_perangkat: 1, catatan: '' }
    info.value = 'Serial didaftarkan.'
    emit('berubah')
  })
  if (ok) formulir.value = ''
}

const salin = () => void navigator.clipboard?.writeText(hasil.value)

const cabut = async () => {
  const s = akanDicabut.value
  if (!s) return
  const ok = await jalankan(async () => {
    await api(`/admin/serial/${s.id}/cabut`, { method: 'POST' })
    info.value = 'Serial dicabut.'
    emit('berubah')
  })
  if (ok) akanDicabut.value = null
}
</script>

<template>
  <section class="flex flex-col gap-4" aria-labelledby="h-serial-tenant">
    <div class="flex flex-wrap items-start justify-between gap-3">
      <div>
        <h2 id="h-serial-tenant" class="text-lg font-semibold">Serial</h2>
        <p class="text-sm text-muted-foreground">Serial mengaktifkan aplikasi kasir. {{ serial.length ? `${aktifCount} dari ${serial.length} serial aktif.` : 'Belum ada serial.' }}</p>
      </div>
      <div class="flex flex-wrap gap-2">
        <Button class="min-h-11" :prefix-icon="Plus" data-testid="buka-buat-serial" @click="buka('buat')">Buat serial</Button>
        <Button hierarchy="secondary" class="min-h-11" data-testid="buka-daftar-serial" @click="buka('daftar')">Daftarkan serial</Button>
      </div>
    </div>

    <Alert v-if="info" role="status" variant="success" :message="info" />
    <Alert v-if="galat && !formulir && !akanDicabut" role="alert" variant="critical" :message="galat" />

    <div v-if="hasil" class="grid gap-2 rounded-xl border border-primary/40 bg-accent/50 p-4" role="status" data-testid="serial-baru">
      <Bidang label="Serial baru" hint="Salin sekarang; teks serial tidak bisa dilihat lagi."><textarea class="isian" readonly rows="3" :value="hasil"></textarea></Bidang>
      <div class="flex flex-wrap gap-2">
        <Button type="button" hierarchy="secondary" @click="salin">Salin serial</Button>
        <Button type="button" hierarchy="tertiary" @click="hasil = ''">Tutup</Button>
      </div>
    </div>

    <p v-if="!serial.length" class="rounded-xl border border-dashed p-6 text-center text-sm text-muted-foreground">Tenant ini belum punya serial. Tekan <strong>Buat serial</strong> untuk menerbitkan serial baru.</p>
    <DaftarRekaman data-testid="serial" resource="tenant-serial" label="serial">
      <li v-for="s in serial" :key="s.id" class="flex flex-wrap items-center justify-between gap-3 rounded-xl border px-4 py-3">
        <span class="flex min-w-0 flex-col gap-0.5">
          <span class="font-medium wrap-anywhere">{{ s.nama }}</span>
          <span class="text-sm text-muted-foreground">Berlaku sampai {{ tanggal(s.berakhir) }}</span>
          <span class="text-sm text-muted-foreground">Perangkat {{ s.perangkat_terpakai }} dari {{ s.maks_perangkat }}</span>
        </span>
        <span class="flex items-center gap-3">
          <Badge :variant="status(s).variant" size="sm">{{ status(s).teks }}</Badge>
          <Button v-if="s.status === 'aktif'" size="sm" hierarchy="secondary" :aria-label="`Cabut serial ${s.nama}`" @click="akanDicabut = s">Cabut</Button>
        </span>
      </li>
    </DaftarRekaman>

    <Lembar v-if="formulir === 'buat'" judul="Buat serial baru" @tutup="formulir = ''">
      <form class="flex flex-col gap-4" @submit.prevent="kirimBuat">
        <p class="text-sm text-muted-foreground">Serial langsung didaftarkan ke {{ tenant.nama }}. Teks serial hanya tampil sekali setelah dibuat.</p>
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <Bidang label="Nama di serial" hint="Nama usaha yang tampil di aplikasi."><input v-model="buat.nama_di_serial" required maxlength="80" class="isian min-h-11" /></Bidang>
        <Bidang label="Berlaku sampai" hint="Setelah tanggal ini aplikasi tidak bisa diaktifkan."><input v-model="buat.berakhir" type="date" required :min="hariIni()" class="isian min-h-11" /></Bidang>
        <Bidang label="Maksimum perangkat" hint="Jumlah perangkat kasir yang boleh memakai serial ini."><input v-model.number="buat.maks_perangkat" type="number" min="1" max="1000" required class="isian min-h-11" /></Bidang>
        <Bidang label="Catatan (opsional)"><input v-model="buat.catatan" maxlength="200" class="isian min-h-11" /></Bidang>
        <div class="flex flex-wrap justify-end gap-2 pt-1">
          <Button type="button" hierarchy="secondary" class="min-h-11" @click="formulir = ''">Batal</Button>
          <Button type="submit" class="min-h-11" :disabled="sibuk">{{ sibuk ? 'Membuat…' : 'Buat serial' }}</Button>
        </div>
      </form>
    </Lembar>

    <Lembar v-if="formulir === 'daftar'" judul="Daftarkan serial" @tutup="formulir = ''">
      <form class="flex flex-col gap-4" @submit.prevent="kirimDaftar">
        <p class="text-sm text-muted-foreground">Untuk serial yang sudah diterbitkan di luar web (UK1).</p>
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <Bidang label="Serial" hint="Tempel serial yang diterbitkan, diawali UK1."><textarea v-model="daftar.serial" required rows="3" class="isian"></textarea></Bidang>
        <Bidang label="Maksimum perangkat" hint="Jumlah perangkat kasir yang boleh memakai serial ini."><input v-model.number="daftar.maks_perangkat" type="number" min="1" max="1000" required class="isian min-h-11" /></Bidang>
        <Bidang label="Catatan (opsional)"><input v-model="daftar.catatan" maxlength="200" class="isian min-h-11" /></Bidang>
        <div class="flex flex-wrap justify-end gap-2 pt-1">
          <Button type="button" hierarchy="secondary" class="min-h-11" @click="formulir = ''">Batal</Button>
          <Button type="submit" class="min-h-11" :disabled="sibuk">{{ sibuk ? 'Mendaftarkan…' : 'Daftarkan serial' }}</Button>
        </div>
      </form>
    </Lembar>

    <Lembar v-if="akanDicabut" judul="Cabut serial" @tutup="akanDicabut = null">
      <div class="flex flex-col gap-3 text-sm">
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <p>Cabut serial <strong>{{ akanDicabut.nama }}</strong>? Perangkat yang sudah terikat tidak bisa aktivasi ulang.</p>
      </div>
      <template #aksi>
        <Button type="button" hierarchy="secondary" class="min-h-11" @click="akanDicabut = null">Batal</Button>
        <Button type="button" class="min-h-11" data-testid="konfirmasi-cabut" :disabled="sibuk" @click="cabut">Cabut serial</Button>
      </template>
    </Lembar>
  </section>
</template>
