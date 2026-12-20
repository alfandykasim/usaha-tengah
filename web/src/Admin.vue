<script setup lang="ts">
import { Power, PowerOff, Settings2, Trash2, UserCheck } from '@lucide/vue'
import TombolAksi from './components/TombolAksi.vue'
import { pesanInline } from '@/lib/toast'
import { Plus } from '@lucide/vue'
import TabelRekaman from './components/TabelRekaman.vue'
import BilahAlat from './components/BilahAlat.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import { computed, onMounted, ref, watch } from 'vue'
import DetailTenant from './DetailTenant.vue'
import AdminLanding from './AdminLanding.vue'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import { Alert, Badge, Button, SelectDropdown } from '@idds/vue'
import { api } from '@/lib/api'
import { konfirmasi } from '@/lib/konfirmasi'
import { useParam } from '@/lib/rute'
import GrafikBatang from './components/GrafikBatang.vue'
import TabHalaman from './components/TabHalaman.vue'
import TombolEkspor from './TombolEkspor.vue'

interface Tenant { id: string; nama: string; aktif: boolean; kantor: number; serial: number; bisa_dihapus: boolean; pemilik: { id: string; email: string }[] }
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
  'aplikasi.ubah',
  'aplikasi.logo_ubah',
  'aplikasi.logo_hapus',
  'pengguna.aktif',
  'pengguna.nonaktif',
  'tenant.aktif',
  'tenant.nonaktif',
  'tenant.hapus',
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
// Tenant yang dibuka dan filter audit ada di URL (?tenant=, ?aksi=) agar bisa dibagikan dan tahan dimuat ulang.
const selectedTenant = useParam('tenant', '', true)
const tenant = ref<Tenant[]>([])
const audit = ref<Catatan[]>([])
const filterAksi = useParam('aksi')
const tabAudit = useParam('tab', 'data', true)
const TAB_AUDIT = [{ id: 'data', label: 'Data' }, { id: 'grafik', label: 'Grafik' }] as const
const perAksi = computed(() => {
  const hitung = new Map<string, number>()
  for (const c of audit.value) hitung.set(c.aksi, (hitung.get(c.aksi) ?? 0) + 1)
  return [...hitung].map(([label, nilai]) => ({ label, nilai }))
})
const galat = ref('')
const info = ref('') // konfirmasi aksi yang berhasil
const tenantBaru = ref({ nama: '', email: '', kata_sandi: '', akun_ada: false })
const cari = useParam('cari')

// Panel terpisah khusus mobile. Isian formulir tetap disimpan di atas, jadi tidak hilang bila layout beralih.
const formulir = ref<'' | 'tenant'>('')

const tenantTampil = computed(() => {
  const q = cari.value.trim().toLowerCase()
  return q ? tenant.value.filter((t) => t.nama.toLowerCase().includes(q) || t.pemilik.some((p) => p.email.toLowerCase().includes(q))) : tenant.value
})
const kolomTenant = [
  { label: 'Tenant', value: (t: Tenant) => t.nama },
  { label: 'Pemilik', value: (t: Tenant) => t.pemilik.map((p) => p.email).join(', ') || 'Belum ada pemilik' },
  { label: 'Status', value: (t: Tenant) => (t.aktif ? 'Aktif' : 'Nonaktif') },
]
const kolomAudit = [
  { label: 'Waktu', value: (c: Catatan) => waktu(c) },
  { label: 'Aksi', value: (c: Catatan) => c.aksi },
  { label: 'Aktor', value: (c: Catatan) => c.aktor?.email ?? '—' },
  { label: 'Target', value: (c: Catatan) => c.target },
  { label: 'Alamat IP', value: (c: Catatan) => c.ip },
]
const waktu = (c: Catatan) => c.waktu.replace('T', ' ').replace('Z', ' UTC')

function tangani(e: unknown) {
  if ((e as { status?: number }).status === 401) return emit('keluar')
  galat.value = pesanInline(e)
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

const kirim = (path: string, body?: unknown, sukses?: string) =>
  api(path, { method: 'POST', body: body === undefined ? undefined : JSON.stringify(body), sukses })

async function buatTenant() {
  const ok = await jalankan(async () => {
    await kirim('/admin/tenant', tenantBaru.value, `Tenant ${tenantBaru.value.nama} dibuat.`)
    tenantBaru.value = { nama: '', email: '', kata_sandi: '', akun_ada: false }
  }, `Tenant ${tenantBaru.value.nama} dibuat. ${tenantBaru.value.akun_ada ? 'Pemilik masuk dengan akunnya yang sudah ada.' : 'Beri tahu pemilik email dan kata sandi sementaranya.'}`)
  if (ok) formulir.value = ''
}

function bukaFormulir() {
  galat.value = ''
  formulir.value = 'tenant'
}

// Nonaktifkan/aktifkan langsung; hapus (hanya tenant yang belum berdata) meminta konfirmasi dulu di baris yang sama.
async function setAktif(t: Tenant, aktif: boolean) {
  if (!aktif && !(await konfirmasi({ judul: 'Nonaktifkan tenant?', pesan: `${t.nama} tidak tampil bagi pemilik, tidak menerima sinkron, dan tidak ikut laporan. Datanya tetap tersimpan dan bisa diaktifkan lagi.`, ok: 'Nonaktifkan' }))) return
  await jalankan(() => api(`/admin/tenant/${t.id}/aktif`, { method: 'PUT', body: JSON.stringify({ aktif }), sukses: aktif ? `${t.nama} diaktifkan.` : `${t.nama} dinonaktifkan.` }))
}
async function hapusTenant(t: Tenant) {
  if (!(await konfirmasi({ judul: 'Hapus tenant?', pesan: `Hapus ${t.nama}? Tidak bisa dibatalkan. Akun pemiliknya hanya dinonaktifkan, tidak dihapus.`, ok: 'Hapus', bahaya: true }))) return
  await jalankan(() => api(`/admin/tenant/${t.id}`, { method: 'DELETE', sukses: `${t.nama} dihapus.` }))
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
    <template v-if="bagian === 'audit'" #tab><TabHalaman v-model="tabAudit" :tabs="TAB_AUDIT" label="Tampilan audit log" /></template>
    <template v-if="bagian === 'utama'" #aksi>
      <Button class="max-lg:w-full" :prefix-icon="Plus" data-testid="buka-tambah-tenant" @click="bukaFormulir">Tambah tenant</Button>
    </template>

    <template v-if="bagian === 'utama'">
      <BilahAlat v-if="tenant.length > 5" :muat="muat">
        <template #cari><Bidang label="Cari tenant" class="min-w-0 flex-1"><input v-model="cari" type="search" placeholder="Nama usaha atau email pemilik" class="isian" /></Bidang></template>
      </BilahAlat>
      <KartuData :kosong="!tenant.length || !tenantTampil.length" :pesan-kosong="tenant.length ? `Tidak ada tenant yang cocok dengan &quot;${cari}&quot;.` : 'Belum ada tenant. Tekan Tambah tenant untuk usaha pertama.'">
        <TabelRekaman data-testid="tenant" resource="admin-tenant" label="tenant" judul="Daftar tenant" :rows="tenantTampil" :row-key="(t) => t.id" :columns="kolomTenant">
          <template #field="{ column, value }">
            <span v-if="column === 'Tenant'" class="font-semibold wrap-anywhere">{{ value }}</span>
            <Badge v-else-if="column === 'Status'" :variant="value === 'Aktif' ? 'success' : 'neutral'" size="sm">{{ value }}</Badge>
            <template v-else>{{ value }}</template>
          </template>
          <template #aksi="{ row: t }">
            <TombolAksi :ikon="Settings2" label="Kelola" hierarchy="primary" :aria-label="`Kelola ${t.nama}`" @click="selectedTenant = t.id"/>
            <TombolAksi :ikon="UserCheck" label="Lihat sebagai" v-for="p in t.pemilik.slice(0, 1)" :key="p.id" :aria-label="`Lihat sebagai ${p.email}`" @click="lihatSebagai(p.id)"/>
            <TombolAksi :ikon="t.aktif ? PowerOff : Power" :label="t.aktif ? 'Nonaktifkan' : 'Aktifkan'" :aria-label="`${t.aktif ? 'Nonaktifkan' : 'Aktifkan'} ${t.nama}`" :data-testid="`aktif-${t.id}`" @click="setAktif(t, !t.aktif)"/>
            <TombolAksi :ikon="Trash2" label="Hapus" v-if="t.bisa_dihapus" :aria-label="`Hapus ${t.nama}`" :data-testid="`hapus-${t.id}`" @click="hapusTenant(t)"/>
            <span v-else class="sr-only">Hanya bisa dinonaktifkan (sudah ada kantor, serial, atau data)</span>
          </template>
        </TabelRekaman>
      </KartuData>
    </template>

    <AdminLanding v-if="bagian === 'landing'" @keluar="emit('keluar')" />

    <template v-if="bagian === 'audit'">
      <BilahAlat :muat="muatAudit" :chip="filterAksi ? [{ kunci: 'aksi', label: `Aksi: ${filterAksi}` }] : []" @hapus="filterAksi = ''" @bersihkan="filterAksi = ''">
        <Bidang label="Jenis aksi">
          <SelectDropdown v-model="filterAksi" :options="[{ value: '', label: 'Semua aksi' }, ...AKSI.map((a) => ({ value: a, label: a }))]" searchable mandatory-selected placeholder="Pilih aksi" aria-label="Filter aksi" />
        </Bidang>
      </BilahAlat>
      <TombolEkspor nama="audit-log" :kolom="kolomAudit" :baris="audit" />
      <GrafikBatang v-if="tabAudit === 'grafik'" judul="Catatan audit per jenis aksi" :data="perAksi" />
      <KartuData v-else :kosong="!audit.length" pesan-kosong="Belum ada catatan.">
        <TabelRekaman data-testid="audit" resource="admin-audit" label="audit log" judul="Catatan audit" :rows="audit" :row-key="(c) => String(c.id)" :columns="kolomAudit" />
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

  </HalamanPanel>
</template>
