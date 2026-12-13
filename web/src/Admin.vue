<script setup lang="ts">
import DaftarRekaman from './components/DaftarRekaman.vue'
import { onMounted, ref, watch } from 'vue'
import DetailTenant from './DetailTenant.vue'
import AdminLanding from './AdminLanding.vue'
import Bidang from './Bidang.vue'
import { Alert, Badge, Button } from '@idds/vue'
import { api } from '@/lib/api'

interface Tenant { id: string; nama: string; pemilik: { id: string; email: string }[] }
interface Serial {
  id: string
  tenant_id: string
  nama_di_serial: string
  berakhir: string
  maks_perangkat: number
  perangkat_terpakai: number
  status: string
}

interface Catatan {
  id: number
  waktu: string
  aktor: { email: string } | null
  aksi: string
  target: string | null
  ip: string | null
}

const AKSI = [
  'login.berhasil',
  'login.gagal',
  'logout',
  'tenant.buat',
  'tenant.profil_ubah',
  'serial.daftar',
  'serial.cabut',
  'impersonate.mulai',
  'impersonate.berhenti',
  'perangkat.aktivasi',
  'perangkat.lepas',
  'landing.ubah',
  'pengguna.buat',
  'pengguna.ubah',
  'pengguna.reset_admin',
  'login.dev',
]

const props = defineProps<{ bagian: 'utama' | 'audit' | 'landing' }>()
const JUDUL = { utama: 'Tenant & serial', audit: 'Audit log', landing: 'Landing page' }
const emit = defineEmits<{ keluar: []; lihat: [] }>()
const selectedTenant = ref<string | null>(null)
const tenant = ref<Tenant[]>([])
const serial = ref<Serial[]>([])
const audit = ref<Catatan[]>([])
const filterAksi = ref('')
const galat = ref('')
const info = ref('') // konfirmasi aksi yang berhasil
const tenantBaru = ref({ nama: '', email: '', kata_sandi: '' })
const serialBaru = ref({ tenant_id: '', serial: '', maks_perangkat: 1, catatan: '' })

const namaTenant = (id: string) => tenant.value.find((t) => t.id === id)?.nama ?? '?'

function tangani(e: unknown) {
  if ((e as { status?: number }).status === 401) return emit('keluar')
  galat.value = (e as Error).message
}

const urlAudit = () => `/admin/audit-log${filterAksi.value ? `?aksi=${encodeURIComponent(filterAksi.value)}` : ''}`

async function muat() {
  try {
    ;[tenant.value, serial.value, audit.value] = await Promise.all([
      api<Tenant[]>('/admin/tenant'),
      api<Serial[]>('/admin/serial'),
      api<Catatan[]>(urlAudit()),
    ])
  } catch (e) {
    tangani(e)
  }
}

// Menjalankan aksi lalu memuat ulang daftar; galat server ditampilkan apa adanya.
async function jalankan(aksi: () => Promise<unknown>, berhasil = '') {
  galat.value = info.value = ''
  try {
    await aksi()
    await muat()
    info.value = berhasil
  } catch (e) {
    tangani(e)
  }
}

const kirim = (path: string, body?: unknown) =>
  api(path, { method: 'POST', body: body === undefined ? undefined : JSON.stringify(body) })

const buatTenant = () =>
  jalankan(async () => {
    await kirim('/admin/tenant', tenantBaru.value)
    tenantBaru.value = { nama: '', email: '', kata_sandi: '' }
  }, `Tenant ${tenantBaru.value.nama} dibuat. Beri tahu pemilik email dan kata sandi sementaranya.`)

const daftarkan = () =>
  jalankan(async () => {
    await kirim('/admin/serial', { ...serialBaru.value, catatan: serialBaru.value.catatan || undefined })
    serialBaru.value = { ...serialBaru.value, serial: '', catatan: '' }
  }, 'Serial didaftarkan.')

const cabut = (s: Serial) =>
  confirm(`Cabut serial ${s.nama_di_serial}? Perangkat yang sudah terikat tidak bisa aktivasi ulang.`) &&
  jalankan(() => kirim(`/admin/serial/${s.id}/cabut`), 'Serial dicabut.')

async function lihatSebagai(userId: string) {
  galat.value = ''
  try {
    await kirim('/admin/impersonate', { user_id: userId })
    emit('lihat')
  } catch (e) {
    tangani(e)
  }
}

async function muatAudit() {
  try {
    audit.value = await api<Catatan[]>(urlAudit())
  } catch (e) {
    tangani(e)
  }
}

watch(filterAksi, muatAudit)
watch(() => props.bagian, () => { selectedTenant.value = null })
onMounted(muat)
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header v-if="!selectedTenant">
      <h1 class="text-2xl font-bold">{{ JUDUL[props.bagian] }}</h1>
      <p class="text-sm text-muted-foreground">Kelola tenant, serial, dan lihat jejak audit.</p>
    </header>
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <Alert v-if="info" role="status" variant="success" :message="info" />

    <DetailTenant v-if="selectedTenant" :key="selectedTenant" :tenant-id="selectedTenant" @kembali="selectedTenant = null" @keluar="emit('keluar')" @lihat="lihatSebagai" />

    <section v-if="bagian === 'utama'" v-show="!selectedTenant" class="kartu flex flex-col gap-3 p-4" aria-labelledby="h-tenant">
      <h2 id="h-tenant" class="text-lg font-semibold">Tenant</h2>
      <p class="text-sm text-muted-foreground">Satu tenant = satu usaha pelanggan. Tombol "Lihat sebagai" membuka laporan pemilik (1 jam, tercatat di audit log).</p>
      <p v-if="!tenant.length" class="text-sm text-muted-foreground">Belum ada tenant. Tambahkan usaha pertama di bawah.</p>
      <DaftarRekaman data-testid="tenant" resource="admin-tenant" label="tenant">
        <li v-for="t in tenant" :key="t.id" class="flex flex-wrap items-center justify-between gap-2 rounded-lg border px-4 py-3">
          <span class="flex flex-col"><span class="font-medium">{{ t.nama }}</span><span class="text-sm text-muted-foreground">{{ t.pemilik.map((p) => p.email).join(', ') || 'Belum ada pemilik' }}</span></span>
          <Button size="sm" hierarchy="secondary" :aria-label="`Detail ${t.nama}`" @click="selectedTenant = t.id">Detail</Button>
          <Button v-for="p in t.pemilik" :key="p.id" size="sm" hierarchy="secondary" @click="lihatSebagai(p.id)">Lihat sebagai</Button>
        </li>
      </DaftarRekaman>
      <form class="grid gap-3 border-t pt-4 sm:grid-cols-3" @submit.prevent="buatTenant">
        <h3 class="font-medium sm:col-span-3">Tambah tenant baru</h3>
        <Bidang label="Nama usaha"><input v-model="tenantBaru.nama" required placeholder="mis. Warung Maju" aria-label="Nama usaha" class="isian" /></Bidang>
        <Bidang label="Email pemilik" hint="Dipakai untuk masuk."><input v-model="tenantBaru.email" type="email" required placeholder="pemilik@usaha.id" aria-label="Email pemilik" class="isian" /></Bidang>
        <Bidang label="Kata sandi sementara" hint="Minimal 8 karakter. Pemilik diminta menggantinya."><input v-model="tenantBaru.kata_sandi" type="password" required minlength="8" autocomplete="new-password" aria-label="Kata sandi sementara" class="isian" /></Bidang>
        <div class="sm:col-span-3"><Button type="submit">Buat tenant</Button></div>
      </form>
    </section>

    <section v-if="bagian === 'utama'" v-show="!selectedTenant" class="kartu flex flex-col gap-3 p-4" aria-labelledby="h-serial">
      <h2 id="h-serial" class="text-lg font-semibold">Serial</h2>
      <p v-if="!serial.length" class="text-sm text-muted-foreground">Belum ada serial. Daftarkan serial yang sudah diterbitkan di bawah.</p>
      <DaftarRekaman data-testid="serial" resource="admin-serial" label="serial">
        <li v-for="s in serial" :key="s.id" class="flex flex-wrap items-center justify-between gap-2 rounded-lg border px-4 py-3">
          <span class="flex flex-col gap-0.5">
            <span class="font-medium">{{ s.nama_di_serial }} <span class="font-normal text-muted-foreground">· {{ namaTenant(s.tenant_id) }}</span></span>
            <span class="text-sm text-muted-foreground">Berlaku s/d {{ s.berakhir }} · perangkat {{ s.perangkat_terpakai }}/{{ s.maks_perangkat }}</span>
          </span>
          <span class="flex items-center gap-3">
            <Badge :variant="s.status === 'aktif' ? 'success' : 'neutral'" size="sm">{{ s.status === 'aktif' ? 'Aktif' : 'Dicabut' }}</Badge>
            <Button v-if="s.status === 'aktif'" size="sm" hierarchy="secondary" @click="cabut(s)">Cabut</Button>
          </span>
        </li>
      </DaftarRekaman>
      <form class="grid gap-3 border-t pt-4 sm:grid-cols-2" @submit.prevent="daftarkan">
        <h3 class="font-medium sm:col-span-2">Daftarkan serial</h3>
        <Bidang label="Tenant pemilik serial">
          <select v-model="serialBaru.tenant_id" required aria-label="Tenant" class="isian">
            <option value="" disabled>Pilih tenant</option>
            <option v-for="t in tenant" :key="t.id" :value="t.id">{{ t.nama }}</option>
          </select>
        </Bidang>
        <Bidang label="Maksimum perangkat" hint="Berapa perangkat kasir yang boleh memakai serial ini."><input v-model.number="serialBaru.maks_perangkat" type="number" min="1" max="1000" required aria-label="Maksimum perangkat" class="isian" /></Bidang>
        <Bidang label="Serial" hint="Tempel serial yang diterbitkan, diawali UK1." class="sm:col-span-2"><textarea v-model="serialBaru.serial" required rows="2" aria-label="Serial" class="isian"></textarea></Bidang>
        <Bidang label="Catatan (opsional)"><input v-model="serialBaru.catatan" aria-label="Catatan" class="isian" /></Bidang>
        <div class="flex items-end"><Button type="submit">Daftarkan serial</Button></div>
      </form>
    </section>

    <AdminLanding v-if="bagian === 'landing'" @keluar="emit('keluar')" />

    <section v-if="bagian === 'audit'" class="kartu flex flex-col gap-3 p-4" aria-labelledby="h-audit">
      <div class="flex items-center justify-between gap-2">
        <h2 id="h-audit" class="text-lg font-semibold">Audit log</h2>
        <select v-model="filterAksi" aria-label="Filter aksi" class="isian !w-auto">
          <option value="">Semua aksi</option>
          <option v-for="a in AKSI" :key="a" :value="a">{{ a }}</option>
        </select>
      </div>
      <p v-if="!audit.length" class="text-sm text-muted-foreground">Belum ada catatan.</p>
      <DaftarRekaman data-testid="audit" resource="admin-audit" label="audit">
        <li v-for="c in audit" :key="c.id" class="flex flex-wrap gap-x-3 rounded-lg border px-3 py-1.5">
          <time :datetime="c.waktu">{{ c.waktu.replace('T', ' ').replace('Z', ' UTC') }}</time>
          <strong>{{ c.aksi }}</strong>
          <span>{{ c.aktor?.email ?? '—' }}</span>
          <span v-if="c.target" class="text-gray-500">{{ c.target }}</span>
          <span v-if="c.ip" class="text-gray-500">{{ c.ip }}</span>
        </li>
      </DaftarRekaman>
    </section>
  </main>
</template>
