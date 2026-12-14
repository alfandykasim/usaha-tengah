<script setup lang="ts">
import { ChevronRight, Plus } from '@lucide/vue'
import DaftarRekaman from './components/DaftarRekaman.vue'
import BilahAlat from './components/BilahAlat.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import Paginasi from './components/Paginasi.vue'
import { computed, onMounted, ref, watch } from 'vue'
import DetailTenant from './DetailTenant.vue'
import AdminLanding from './AdminLanding.vue'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import { Alert, Button } from '@idds/vue'
import { api } from '@/lib/api'
import { useLayout } from '@/lib/layout'
import { usePaginasi } from '@/lib/paginasi'
import { useParam } from '@/lib/rute'

interface Tenant { id: string; nama: string; pemilik: { id: string; email: string }[] }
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
  'sinkron.kantor_buat',
  'sinkron.token_buat',
  'sinkron.token_cabut',
  'sinkron.ikatan_lepas',
  'sinkron.secret_ulang',
]

const props = defineProps<{ bagian: 'utama' | 'audit' | 'landing' }>()
const JUDUL = { utama: 'Tenant', audit: 'Audit log', landing: 'Landing page' }
const emit = defineEmits<{ keluar: []; lihat: [] }>()
const { desktop } = useLayout()
// Tenant yang dibuka dan filter audit ada di URL (?tenant=, ?aksi=) agar bisa dibagikan dan tahan dimuat ulang.
const selectedTenant = useParam('tenant', '', true)
const tenant = ref<Tenant[]>([])
const audit = ref<Catatan[]>([])
const filterAksi = useParam('aksi')
const galat = ref('')
const info = ref('') // konfirmasi aksi yang berhasil
const tenantBaru = ref({ nama: '', email: '', kata_sandi: '', akun_ada: false })
const cari = ref('')

// Panel terpisah khusus mobile. Isian formulir tetap disimpan di atas, jadi tidak hilang bila layout beralih.
const formulir = ref<'' | 'tenant'>('')
const rincian = ref<Catatan | null>(null)
watch(desktop, (d) => {
  if (d) rincian.value = null
})

const tenantTampil = computed(() => {
  const q = cari.value.trim().toLowerCase()
  return q ? tenant.value.filter((t) => t.nama.toLowerCase().includes(q) || t.pemilik.some((p) => p.email.toLowerCase().includes(q))) : tenant.value
})
const waktu = (c: Catatan) => c.waktu.replace('T', ' ').replace('Z', ' UTC')

function tangani(e: unknown) {
  if ((e as { status?: number }).status === 401) return emit('keluar')
  galat.value = (e as Error).message
}

const urlAudit = () => `/admin/audit-log${filterAksi.value ? `?aksi=${encodeURIComponent(filterAksi.value)}` : ''}`

async function muat() {
  try {
    ;[tenant.value, audit.value] = await Promise.all([api<Tenant[]>('/admin/tenant'), api<Catatan[]>(urlAudit())])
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
    tenantBaru.value = { nama: '', email: '', kata_sandi: '', akun_ada: false }
  }, `Tenant ${tenantBaru.value.nama} dibuat. ${tenantBaru.value.akun_ada ? 'Pemilik masuk dengan akunnya yang sudah ada.' : 'Beri tahu pemilik email dan kata sandi sementaranya.'}`)
  if (ok) formulir.value = ''
}

function bukaFormulir() {
  galat.value = ''
  formulir.value = 'tenant'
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
const { tampil: tenantHal, halaman: halTenant, total: totalTenant } = usePaginasi(tenantTampil, 10)
const { tampil: auditHal, halaman: halAudit, total: totalAudit } = usePaginasi(audit, 25)
onMounted(muat)
</script>

<template>
  <template v-if="bagian === 'utama' && selectedTenant">
    <Alert v-if="galat && !formulir" role="alert" variant="critical" :message="galat" class="mx-auto max-w-6xl" />
    <DetailTenant :key="selectedTenant" :tenant-id="selectedTenant" @kembali="selectedTenant = ''" @keluar="emit('keluar')" @lihat="lihatSebagai" />
  </template>
  <HalamanPanel
    v-else
    :judul="JUDUL[props.bagian]"
    :deskripsi="bagian === 'utama' ? 'Satu tenant = satu usaha pelanggan. Buka tenant untuk mengelola pengguna, kantor, serial, dan sinkron.' : bagian === 'landing' ? 'Atur isi halaman depan: judul, fitur, harga, FAQ, dan kontak.' : 'Jejak tindakan penting di sistem: masuk, perubahan data, dan akses lintas tenant.'"
    :galat="formulir ? '' : galat"
    :info="info"
  >
    <template v-if="bagian === 'utama'" #aksi>
      <Button class="max-lg:w-full" :prefix-icon="Plus" data-testid="buka-tambah-tenant" @click="bukaFormulir">Tambah tenant</Button>
    </template>

    <template v-if="bagian === 'utama'">
      <BilahAlat v-if="tenant.length > 5">
        <Bidang label="Cari tenant" class="min-w-0 flex-1"><input v-model="cari" type="search" placeholder="Nama usaha atau email pemilik" class="isian" /></Bidang>
      </BilahAlat>
      <KartuData :kosong="!tenant.length || !tenantTampil.length" :pesan-kosong="tenant.length ? `Tidak ada tenant yang cocok dengan &quot;${cari}&quot;.` : 'Belum ada tenant. Tekan Tambah tenant untuk usaha pertama.'">
        <DaftarRekaman data-testid="tenant" resource="admin-tenant" label="tenant" judul="Daftar tenant" :jumlah="tenant.length">
          <li v-for="t in tenantHal" :key="t.id" class="flex flex-wrap items-center justify-between gap-3">
            <span class="flex min-w-0 flex-col"><span class="font-semibold wrap-anywhere">{{ t.nama }}</span><span class="text-sm text-muted-foreground wrap-anywhere">{{ t.pemilik.map((p) => p.email).join(', ') || 'Belum ada pemilik' }}</span></span>
            <span class="action-group">
              <Button size="sm" :suffix-icon="ChevronRight" :aria-label="`Kelola ${t.nama}`" @click="selectedTenant = t.id">Kelola</Button>
              <Button v-for="p in t.pemilik.slice(0, 1)" :key="p.id" size="sm" hierarchy="secondary" :aria-label="`Lihat sebagai ${p.email}`" @click="lihatSebagai(p.id)">Lihat sebagai</Button>
            </span>
          </li>
        </DaftarRekaman>
        <Paginasi v-model="halTenant" :total="totalTenant" :per-halaman="10" />
      </KartuData>
    </template>

    <AdminLanding v-if="bagian === 'landing'" @keluar="emit('keluar')" />

    <template v-if="bagian === 'audit'">
      <BilahAlat>
        <Bidang label="Jenis aksi">
          <select v-model="filterAksi" aria-label="Filter aksi" class="isian !w-auto">
            <option value="">Semua aksi</option>
            <option v-for="a in AKSI" :key="a" :value="a">{{ a }}</option>
          </select>
        </Bidang>
      </BilahAlat>
      <KartuData :kosong="!audit.length" pesan-kosong="Belum ada catatan.">
        <DaftarRekaman data-testid="audit" resource="admin-audit" label="audit log" judul="Catatan audit" :jumlah="totalAudit">
          <!-- Desktop: satu baris lengkap. Mobile: waktu dan aksi saja; aktor, target, dan IP ada di rincian. -->
          <li v-for="c in auditHal" :key="c.id" class="text-sm">
            <div v-if="desktop" class="flex flex-wrap items-baseline gap-x-3 gap-y-1">
              <time :datetime="c.waktu" class="text-muted-foreground">{{ waktu(c) }}</time>
              <strong>{{ c.aksi }}</strong>
              <span>{{ c.aktor?.email ?? '—' }}</span>
              <span v-if="c.target" class="text-muted-foreground">{{ c.target }}</span>
              <span v-if="c.ip" class="text-muted-foreground">{{ c.ip }}</span>
            </div>
            <button v-else type="button" class="flex min-h-11 w-full items-center justify-between gap-2 text-left" :aria-label="`Rincian ${c.aksi} ${waktu(c)}`" @click="rincian = c">
              <span class="min-w-0">
                <strong class="block wrap-anywhere">{{ c.aksi }}</strong>
                <time :datetime="c.waktu" class="text-muted-foreground">{{ waktu(c) }}</time>
              </span>
              <ChevronRight :size="18" class="shrink-0 text-muted-foreground" aria-hidden="true" />
            </button>
          </li>
        </DaftarRekaman>
        <Paginasi v-model="halAudit" :total="totalAudit" :per-halaman="25" />
      </KartuData>
    </template>

    <Lembar v-if="formulir === 'tenant'" judul="Tambah tenant baru" @tutup="formulir = ''">
      <form class="flex flex-col gap-3" @submit.prevent="buatTenant">
        <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
        <Bidang label="Nama usaha"><input v-model="tenantBaru.nama" required placeholder="mis. Warung Maju" aria-label="Nama usaha" class="isian min-h-11" /></Bidang>
        <Bidang label="Email pemilik" hint="Dipakai untuk masuk."><input v-model="tenantBaru.email" type="email" required placeholder="pemilik@usaha.id" aria-label="Email pemilik" class="isian min-h-11" /></Bidang>
        <label class="flex items-center gap-2 text-sm sm:col-span-3"><input v-model="tenantBaru.akun_ada" type="checkbox" /> Pemilik sudah punya akun (satu akun, banyak usaha; laporan bisa digabung)</label>
        <Bidang v-if="!tenantBaru.akun_ada" label="Kata sandi sementara" hint="Minimal 8 karakter. Pemilik diminta menggantinya."><input v-model="tenantBaru.kata_sandi" type="password" required minlength="8" autocomplete="new-password" aria-label="Kata sandi sementara" class="isian min-h-11" /></Bidang>
        <div class="action-group pt-2">
          <Button type="button" hierarchy="secondary" @click="formulir = ''">Batal</Button>
          <Button type="submit">Buat tenant</Button>
        </div>
      </form>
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
  </HalamanPanel>
</template>
