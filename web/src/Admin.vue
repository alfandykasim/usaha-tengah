<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import AdminLanding from './AdminLanding.vue'
import { Button } from '@/components/ui/button'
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
  'serial.daftar',
  'serial.cabut',
  'impersonate.mulai',
  'impersonate.berhenti',
  'perangkat.aktivasi',
  'perangkat.lepas',
  'landing.ubah',
  'login.dev',
]

const props = defineProps<{ bagian: 'utama' | 'audit' | 'landing' }>()
const JUDUL = { utama: 'Tenant & serial', audit: 'Audit log', landing: 'Landing page' }
const emit = defineEmits<{ keluar: []; lihat: [] }>()
const tenant = ref<Tenant[]>([])
const serial = ref<Serial[]>([])
const audit = ref<Catatan[]>([])
const filterAksi = ref('')
const galat = ref('')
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
async function jalankan(aksi: () => Promise<unknown>) {
  galat.value = ''
  try {
    await aksi()
    await muat()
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
  })

const daftarkan = () =>
  jalankan(async () => {
    await kirim('/admin/serial', { ...serialBaru.value, catatan: serialBaru.value.catatan || undefined })
    serialBaru.value = { ...serialBaru.value, serial: '', catatan: '' }
  })

const cabut = (s: Serial) =>
  confirm(`Cabut serial ${s.nama_di_serial}? Perangkat yang sudah terikat tidak bisa aktivasi ulang.`) &&
  jalankan(() => kirim(`/admin/serial/${s.id}/cabut`))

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
onMounted(muat)
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header>
      <h1 class="text-2xl font-bold">{{ JUDUL[props.bagian] }}</h1>
      <p class="text-sm text-muted-foreground">Kelola tenant, serial, dan lihat jejak audit.</p>
    </header>
    <p v-if="galat" role="alert" class="text-sm text-red-600">{{ galat }}</p>

    <section v-if="bagian === 'utama'" class="kartu flex flex-col gap-3 p-4" aria-labelledby="h-tenant">
      <h2 id="h-tenant" class="text-lg font-semibold">Tenant</h2>
      <ul data-testid="tenant" class="flex flex-col gap-2">
        <li v-for="t in tenant" :key="t.id" class="flex flex-wrap items-center justify-between gap-2 rounded-lg border px-4 py-3">
          <span>{{ t.nama }} <span class="text-sm text-gray-500">{{ t.pemilik.map((p) => p.email).join(', ') }}</span></span>
          <Button v-for="p in t.pemilik" :key="p.id" size="sm" variant="outline" @click="lihatSebagai(p.id)">Lihat sebagai</Button>
        </li>
      </ul>
      <form class="grid gap-2 sm:grid-cols-4" @submit.prevent="buatTenant">
        <input v-model="tenantBaru.nama" required placeholder="Nama usaha" aria-label="Nama usaha" class="isian" />
        <input v-model="tenantBaru.email" type="email" required placeholder="Email pemilik" aria-label="Email pemilik" class="isian" />
        <input v-model="tenantBaru.kata_sandi" type="password" required minlength="8" placeholder="Kata sandi sementara" aria-label="Kata sandi sementara" class="isian" />
        <Button type="submit">Buat tenant</Button>
      </form>
    </section>

    <section v-if="bagian === 'utama'" class="kartu flex flex-col gap-3 p-4" aria-labelledby="h-serial">
      <h2 id="h-serial" class="text-lg font-semibold">Serial</h2>
      <ul data-testid="serial" class="flex flex-col gap-2">
        <li v-for="s in serial" :key="s.id" class="flex flex-wrap items-center justify-between gap-2 rounded-lg border px-4 py-3">
          <span>
            {{ s.nama_di_serial }} · {{ namaTenant(s.tenant_id) }} · s/d {{ s.berakhir }} · perangkat {{ s.perangkat_terpakai }}/{{ s.maks_perangkat }} ·
            <strong>{{ s.status }}</strong>
          </span>
          <Button v-if="s.status === 'aktif'" size="sm" variant="outline" @click="cabut(s)">Cabut</Button>
        </li>
      </ul>
      <form class="grid gap-2 sm:grid-cols-2" @submit.prevent="daftarkan">
        <select v-model="serialBaru.tenant_id" required aria-label="Tenant" class="isian">
          <option value="" disabled>Pilih tenant</option>
          <option v-for="t in tenant" :key="t.id" :value="t.id">{{ t.nama }}</option>
        </select>
        <input v-model.number="serialBaru.maks_perangkat" type="number" min="1" max="1000" required aria-label="Maksimum perangkat" class="isian" />
        <textarea v-model="serialBaru.serial" required rows="2" placeholder="Serial (UK1.…)" aria-label="Serial" class="isian sm:col-span-2"></textarea>
        <input v-model="serialBaru.catatan" placeholder="Catatan (opsional)" aria-label="Catatan" class="isian" />
        <Button type="submit">Daftarkan serial</Button>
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
      <p v-if="!audit.length" class="text-sm text-gray-500">Belum ada catatan.</p>
      <ul data-testid="audit" class="flex flex-col gap-1 text-sm">
        <li v-for="c in audit" :key="c.id" class="flex flex-wrap gap-x-3 rounded-lg border px-3 py-1.5">
          <time :datetime="c.waktu">{{ c.waktu.replace('T', ' ').replace('Z', ' UTC') }}</time>
          <strong>{{ c.aksi }}</strong>
          <span>{{ c.aktor?.email ?? '—' }}</span>
          <span v-if="c.target" class="text-gray-500">{{ c.target }}</span>
          <span v-if="c.ip" class="text-gray-500">{{ c.ip }}</span>
        </li>
      </ul>
    </section>
  </main>
</template>
