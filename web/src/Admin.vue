<script setup lang="ts">
import { ChevronRight, Plus } from '@lucide/vue'
import { onMounted, ref, watch } from 'vue'
import AdminLanding from './AdminLanding.vue'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import { Alert, Badge, Button } from '@idds/vue'
import { api } from '@/lib/api'
import { useLayout } from '@/lib/layout'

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
const { desktop } = useLayout()
const tenant = ref<Tenant[]>([])
const serial = ref<Serial[]>([])
const audit = ref<Catatan[]>([])
const filterAksi = ref('')
const galat = ref('')
const info = ref('') // konfirmasi aksi yang berhasil
const tenantBaru = ref({ nama: '', email: '', kata_sandi: '' })
const serialBaru = ref({ tenant_id: '', serial: '', maks_perangkat: 1, catatan: '' })

// Panel terpisah khusus mobile. Isian formulir tetap disimpan di atas, jadi tidak hilang bila layout beralih.
const formulir = ref<'' | 'tenant' | 'serial'>('')
const akanDicabut = ref<Serial | null>(null)
const rincian = ref<Catatan | null>(null)
watch(desktop, (d) => {
  if (!d) return
  formulir.value = ''
  akanDicabut.value = null
  rincian.value = null
})

const namaTenant = (id: string) => tenant.value.find((t) => t.id === id)?.nama ?? '?'
const waktu = (c: Catatan) => c.waktu.replace('T', ' ').replace('Z', ' UTC')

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
    return true
  } catch (e) {
    tangani(e)
    return false
  }
}

const kirim = (path: string, body?: unknown) =>
  api(path, { method: 'POST', body: body === undefined ? undefined : JSON.stringify(body) })

async function buatTenant() {
  const ok = await jalankan(async () => {
    await kirim('/admin/tenant', tenantBaru.value)
    tenantBaru.value = { nama: '', email: '', kata_sandi: '' }
  }, `Tenant ${tenantBaru.value.nama} dibuat. Beri tahu pemilik email dan kata sandi sementaranya.`)
  if (ok) formulir.value = ''
}

async function daftarkan() {
  const ok = await jalankan(async () => {
    await kirim('/admin/serial', { ...serialBaru.value, catatan: serialBaru.value.catatan || undefined })
    serialBaru.value = { ...serialBaru.value, serial: '', catatan: '' }
  }, 'Serial didaftarkan.')
  if (ok) formulir.value = ''
}

const pesanCabut = (s: Serial) => `Cabut serial ${s.nama_di_serial}? Perangkat yang sudah terikat tidak bisa aktivasi ulang.`
const cabutSerial = (s: Serial) => jalankan(() => kirim(`/admin/serial/${s.id}/cabut`), 'Serial dicabut.')

// Desktop memakai dialog konfirmasi peramban; mobile membuka panel konfirmasi sendiri.
function cabut(s: Serial) {
  if (!desktop.value) {
    galat.value = ''
    akanDicabut.value = s
    return
  }
  if (confirm(pesanCabut(s))) void cabutSerial(s)
}

async function konfirmasiCabut() {
  const s = akanDicabut.value
  if (!s) return
  if (await cabutSerial(s)) akanDicabut.value = null
}

function bukaFormulir(jenis: 'tenant' | 'serial') {
  galat.value = ''
  formulir.value = jenis
}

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
    <Alert v-if="galat && !(formulir || akanDicabut)" role="alert" variant="critical" :message="galat" />
    <Alert v-if="info" role="status" variant="success" :message="info" />

    <template v-if="bagian === 'utama'">
      <section class="kartu flex flex-col gap-3 p-4" aria-labelledby="h-tenant">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 id="h-tenant" class="text-lg font-semibold">Tenant</h2>
          <Button v-if="!desktop" hierarchy="secondary" class="min-h-11" :prefix-icon="Plus" data-testid="buka-tambah-tenant" @click="bukaFormulir('tenant')">Tambah tenant</Button>
        </div>
        <p class="text-sm text-muted-foreground">Satu tenant = satu usaha pelanggan. Tombol "Lihat sebagai" membuka laporan pemilik (1 jam, tercatat di audit log).</p>
        <p v-if="!tenant.length" class="text-sm text-muted-foreground">Belum ada tenant. {{ desktop ? 'Tambahkan usaha pertama di bawah.' : 'Tekan Tambah tenant untuk usaha pertama.' }}</p>
        <ul v-if="desktop" data-testid="tenant" class="flex flex-col gap-2">
          <li v-for="t in tenant" :key="t.id" class="flex flex-wrap items-center justify-between gap-2 rounded-lg border px-4 py-3">
            <span class="flex flex-col"><span class="font-medium">{{ t.nama }}</span><span class="text-sm text-muted-foreground">{{ t.pemilik.map((p) => p.email).join(', ') || 'Belum ada pemilik' }}</span></span>
            <Button v-for="p in t.pemilik" :key="p.id" size="sm" hierarchy="secondary" @click="lihatSebagai(p.id)">Lihat sebagai</Button>
          </li>
        </ul>
        <ul v-else data-testid="tenant" class="flex flex-col gap-2">
          <li v-for="t in tenant" :key="t.id" class="flex flex-col gap-2 rounded-lg border p-3">
            <p class="font-medium wrap-anywhere">{{ t.nama }}</p>
            <p class="text-sm text-muted-foreground wrap-anywhere">{{ t.pemilik.map((p) => p.email).join(', ') || 'Belum ada pemilik' }}</p>
            <Button v-for="p in t.pemilik" :key="p.id" hierarchy="secondary" class="min-h-11 self-start" :aria-label="`Lihat sebagai ${p.email}`" @click="lihatSebagai(p.id)">Lihat sebagai</Button>
          </li>
        </ul>
        <form v-if="desktop" class="grid gap-3 border-t pt-4 sm:grid-cols-3" @submit.prevent="buatTenant">
          <h3 class="font-medium sm:col-span-3">Tambah tenant baru</h3>
          <Bidang label="Nama usaha"><input v-model="tenantBaru.nama" required placeholder="mis. Warung Maju" aria-label="Nama usaha" class="isian" /></Bidang>
          <Bidang label="Email pemilik" hint="Dipakai untuk masuk."><input v-model="tenantBaru.email" type="email" required placeholder="pemilik@usaha.id" aria-label="Email pemilik" class="isian" /></Bidang>
          <Bidang label="Kata sandi sementara" hint="Minimal 8 karakter. Pemilik diminta menggantinya."><input v-model="tenantBaru.kata_sandi" type="password" required minlength="8" autocomplete="new-password" aria-label="Kata sandi sementara" class="isian" /></Bidang>
          <div class="sm:col-span-3"><Button type="submit">Buat tenant</Button></div>
        </form>
      </section>

      <section class="kartu flex flex-col gap-3 p-4" aria-labelledby="h-serial">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 id="h-serial" class="text-lg font-semibold">Serial</h2>
          <Button v-if="!desktop" hierarchy="secondary" class="min-h-11" :prefix-icon="Plus" data-testid="buka-daftar-serial" @click="bukaFormulir('serial')">Daftarkan serial</Button>
        </div>
        <p v-if="!serial.length" class="text-sm text-muted-foreground">Belum ada serial. {{ desktop ? 'Daftarkan serial yang sudah diterbitkan di bawah.' : 'Tekan Daftarkan serial untuk menambahkannya.' }}</p>
        <ul v-if="desktop" data-testid="serial" class="flex flex-col gap-2">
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
        </ul>
        <ul v-else data-testid="serial" class="flex flex-col gap-2">
          <li v-for="s in serial" :key="s.id" class="flex flex-col gap-2 rounded-lg border p-3">
            <div class="flex items-start justify-between gap-2">
              <div class="min-w-0">
                <p class="font-medium wrap-anywhere">{{ s.nama_di_serial }}</p>
                <p class="text-sm text-muted-foreground wrap-anywhere">{{ namaTenant(s.tenant_id) }}</p>
              </div>
              <Badge :variant="s.status === 'aktif' ? 'success' : 'neutral'" size="sm">{{ s.status === 'aktif' ? 'Aktif' : 'Dicabut' }}</Badge>
            </div>
            <dl class="grid grid-cols-2 gap-2 text-sm">
              <div><dt class="text-muted-foreground">Berlaku s/d</dt><dd>{{ s.berakhir }}</dd></div>
              <div><dt class="text-muted-foreground">Perangkat</dt><dd>perangkat {{ s.perangkat_terpakai }}/{{ s.maks_perangkat }}</dd></div>
            </dl>
            <Button v-if="s.status === 'aktif'" hierarchy="secondary" class="min-h-11 self-start" @click="cabut(s)">Cabut</Button>
          </li>
        </ul>
        <form v-if="desktop" class="grid gap-3 border-t pt-4 sm:grid-cols-2" @submit.prevent="daftarkan">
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
    </template>

    <AdminLanding v-if="bagian === 'landing'" @keluar="emit('keluar')" />

    <section v-if="bagian === 'audit'" class="kartu flex flex-col gap-3 p-4" aria-labelledby="h-audit">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h2 id="h-audit" class="text-lg font-semibold">Audit log</h2>
        <select v-model="filterAksi" aria-label="Filter aksi" class="isian" :class="desktop ? '!w-auto' : 'min-h-11'">
          <option value="">Semua aksi</option>
          <option v-for="a in AKSI" :key="a" :value="a">{{ a }}</option>
        </select>
      </div>
      <p v-if="!audit.length" class="text-sm text-muted-foreground">Belum ada catatan.</p>
      <ul v-if="desktop" data-testid="audit" class="flex flex-col gap-1 text-sm">
        <li v-for="c in audit" :key="c.id" class="flex flex-wrap gap-x-3 rounded-lg border px-3 py-1.5">
          <time :datetime="c.waktu">{{ waktu(c) }}</time>
          <strong>{{ c.aksi }}</strong>
          <span>{{ c.aktor?.email ?? '—' }}</span>
          <span v-if="c.target" class="text-gray-500">{{ c.target }}</span>
          <span v-if="c.ip" class="text-gray-500">{{ c.ip }}</span>
        </li>
      </ul>
      <!-- Mobile: daftar hanya waktu dan aksi; aktor, target, dan IP ada di rincian. -->
      <ul v-else data-testid="audit" class="flex flex-col gap-2 text-sm">
        <li v-for="c in audit" :key="c.id">
          <button type="button" class="flex min-h-11 w-full items-center justify-between gap-2 rounded-lg border px-3 py-2 text-left hover:bg-accent" :aria-label="`Rincian ${c.aksi} ${waktu(c)}`" @click="rincian = c">
            <span class="min-w-0">
              <strong class="block wrap-anywhere">{{ c.aksi }}</strong>
              <time :datetime="c.waktu" class="text-muted-foreground">{{ waktu(c) }}</time>
            </span>
            <ChevronRight :size="18" class="shrink-0 text-muted-foreground" aria-hidden="true" />
          </button>
        </li>
      </ul>
    </section>

    <Lembar v-if="!desktop && formulir === 'tenant'" judul="Tambah tenant baru" @tutup="formulir = ''">
      <form class="flex flex-col gap-3" @submit.prevent="buatTenant">
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <Bidang label="Nama usaha"><input v-model="tenantBaru.nama" required placeholder="mis. Warung Maju" aria-label="Nama usaha" class="isian min-h-11" /></Bidang>
        <Bidang label="Email pemilik" hint="Dipakai untuk masuk."><input v-model="tenantBaru.email" type="email" required placeholder="pemilik@usaha.id" aria-label="Email pemilik" class="isian min-h-11" /></Bidang>
        <Bidang label="Kata sandi sementara" hint="Minimal 8 karakter. Pemilik diminta menggantinya."><input v-model="tenantBaru.kata_sandi" type="password" required minlength="8" autocomplete="new-password" aria-label="Kata sandi sementara" class="isian min-h-11" /></Bidang>
        <div class="flex flex-wrap justify-end gap-2 pt-2">
          <Button type="button" hierarchy="secondary" class="min-h-11" @click="formulir = ''">Batal</Button>
          <Button type="submit" class="min-h-11">Buat tenant</Button>
        </div>
      </form>
    </Lembar>

    <Lembar v-if="!desktop && formulir === 'serial'" judul="Daftarkan serial" @tutup="formulir = ''">
      <form class="flex flex-col gap-3" @submit.prevent="daftarkan">
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <Bidang label="Tenant pemilik serial">
          <select v-model="serialBaru.tenant_id" required aria-label="Tenant" class="isian min-h-11">
            <option value="" disabled>Pilih tenant</option>
            <option v-for="t in tenant" :key="t.id" :value="t.id">{{ t.nama }}</option>
          </select>
        </Bidang>
        <Bidang label="Maksimum perangkat" hint="Berapa perangkat kasir yang boleh memakai serial ini."><input v-model.number="serialBaru.maks_perangkat" type="number" min="1" max="1000" required aria-label="Maksimum perangkat" class="isian min-h-11" /></Bidang>
        <Bidang label="Serial" hint="Tempel serial yang diterbitkan, diawali UK1."><textarea v-model="serialBaru.serial" required rows="3" aria-label="Serial" class="isian"></textarea></Bidang>
        <Bidang label="Catatan (opsional)"><input v-model="serialBaru.catatan" aria-label="Catatan" class="isian min-h-11" /></Bidang>
        <div class="flex flex-wrap justify-end gap-2 pt-2">
          <Button type="button" hierarchy="secondary" class="min-h-11" @click="formulir = ''">Batal</Button>
          <Button type="submit" class="min-h-11">Daftarkan serial</Button>
        </div>
      </form>
    </Lembar>

    <Lembar v-if="!desktop && akanDicabut" judul="Cabut serial" @tutup="akanDicabut = null">
      <div class="flex flex-col gap-3 text-sm">
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <p>{{ pesanCabut(akanDicabut) }}</p>
      </div>
      <template #aksi>
        <Button type="button" hierarchy="secondary" class="min-h-11" @click="akanDicabut = null">Batal</Button>
        <Button type="button" class="min-h-11" data-testid="konfirmasi-cabut" @click="konfirmasiCabut">Cabut serial</Button>
      </template>
    </Lembar>

    <Lembar v-if="!desktop && rincian" judul="Rincian audit" @tutup="rincian = null">
      <dl class="grid gap-3 text-sm" data-testid="rincian-audit">
        <div><dt class="text-muted-foreground">Waktu</dt><dd><time :datetime="rincian.waktu">{{ waktu(rincian) }}</time></dd></div>
        <div><dt class="text-muted-foreground">Aksi</dt><dd class="font-medium wrap-anywhere">{{ rincian.aksi }}</dd></div>
        <div><dt class="text-muted-foreground">Aktor</dt><dd class="wrap-anywhere">{{ rincian.aktor?.email ?? '—' }}</dd></div>
        <div><dt class="text-muted-foreground">Target</dt><dd class="wrap-anywhere">{{ rincian.target ?? '—' }}</dd></div>
        <div><dt class="text-muted-foreground">Alamat IP</dt><dd>{{ rincian.ip ?? '—' }}</dd></div>
      </dl>
    </Lembar>
  </main>
</template>
