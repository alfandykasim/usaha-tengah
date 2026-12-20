<script setup lang="ts">
import { Ban, Power, PowerOff, Unlink } from '@lucide/vue'
import TombolAksi from './components/TombolAksi.vue'
import { pesanInline } from '@/lib/toast'
import TabelRekaman from './components/TabelRekaman.vue'
import { nextTick, onMounted, ref } from 'vue'
import { Badge, Button, SelectDropdown } from '@idds/vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'
import { konfirmasi } from '@/lib/konfirmasi'

interface Ikatan { mesin: string; terhubung_pada: string; terakhir_pada: string }
interface Kantor { id: string; nama: string; aktif?: boolean; ikatan: Ikatan | null }
interface Token { id: string; nama: string; kantor: string; berakhir: string | null }

const props = defineProps<{ tenant: { id: string; nama: string } }>()
const base = () => `/admin/tenant/${props.tenant.id}/sinkron`
const waktu = (iso: string) => new Date(iso).toLocaleString('id-ID')
const daftar = ref<{ kantor: Kantor[]; token: Token[] } | null>(null)
const sibuk = ref(false)
const galat = ref('')
const secret = ref('')
const token = ref('')
const kantorId = ref('')
const kantorBaru = ref('')
const label = ref('')
const berlakuHari = ref(365)
const MASA = [[30, '30 hari'], [90, '3 bulan'], [180, '6 bulan'], [365, '1 tahun'], [730, '2 tahun']] as const
function masaToken(iso: string | null) {
  if (!iso) return { teks: 'Tanpa batas waktu', variant: 'neutral' as const }
  const sisa = Math.ceil((Date.parse(iso) - Date.now()) / 86_400_000)
  if (sisa < 0) return { teks: 'Kedaluwarsa', variant: 'error' as const }
  if (sisa <= 14) return { teks: `Berakhir ${sisa} hari lagi`, variant: 'warning' as const }
  return { teks: `Berlaku sampai ${new Date(iso).toLocaleDateString('id-ID', { dateStyle: 'long' })}`, variant: 'success' as const }
}
const origin = window.location.origin
const cetak = ref<{ tenant: string; kantor: string; secret: string; token: string } | null>(null)

async function jalankan(aksi: () => Promise<void>) {
  if (sibuk.value) return
  sibuk.value = true
  galat.value = ''
  try {
    await aksi()
  } catch (error) {
    galat.value = pesanInline(error)
  } finally {
    sibuk.value = false
  }
}

async function muat() {
  daftar.value = await api<{ kantor: Kantor[]; token: Token[] }>(base())
  if (!daftar.value.kantor.some(k => k.id === kantorId.value)) {
    kantorId.value = daftar.value.kantor[0]?.id ?? ''
  }
}

function tampilkanKunci() {
  if (secret.value) {
    secret.value = ''
    return
  }
  void jalankan(async () => {
    secret.value = (await api<{ secret_key: string }>(`${base()}/secret-key`, { cache: 'no-store' })).secret_key
  })
}

function buatKantor() {
  void jalankan(async () => {
    const kantor = await api<Kantor>(`${base()}/kantor`, {
      method: 'POST', body: JSON.stringify({ nama: kantorBaru.value }), sukses: `Kantor ${kantorBaru.value} ditambahkan.`,
    })
    kantorBaru.value = ''
    kantorId.value = kantor.id
    await muat()
  })
}

function buatToken() {
  void jalankan(async () => {
    token.value = (await api<{ personal_token: string }>(`${base()}/token`, {
      method: 'POST', body: JSON.stringify({ nama: label.value, kantor_id: kantorId.value, berlaku_hari: berlakuHari.value }), sukses: `Personal Token ${label.value} dibuat. Salin sekarang; nilainya hanya tampil sekali.`,
    })).personal_token
    label.value = ''
    await muat()
  })
}

async function cabut(t: Token) {
  if (!(await konfirmasi({ judul: 'Cabut token?', pesan: `Semua perangkat yang memakai token "${t.nama}" berhenti mengirim data ke pusat.`, ok: 'Cabut token', bahaya: true }))) return
  void jalankan(async () => {
    await api(`${base()}/token/${t.id}`, { method: 'DELETE', sukses: `Token ${t.nama} dicabut.` })
    token.value = ''
    await muat()
  })
}

async function setAktif(k: Kantor, aktif: boolean) {
  if (!aktif && !(await konfirmasi({ judul: 'Nonaktifkan kantor?', pesan: `Kantor "${k.nama}" tidak akan menerima sinkron dari desktop. Kasir di desktop tetap berjalan; data lama tetap tersimpan dan bisa diaktifkan lagi.`, ok: 'Nonaktifkan' }))) return
  void jalankan(async () => {
    await api(`${base()}/kantor/${k.id}`, { method: 'PUT', body: JSON.stringify({ aktif }), sukses: `Kantor ${k.nama} ${aktif ? 'diaktifkan' : 'dinonaktifkan'}.` })
    await muat()
  })
}

async function lepas(k: Kantor) {
  if (!(await konfirmasi({ judul: 'Lepas ikatan?', pesan: `Database yang terikat ke kantor "${k.nama}" berhenti mengirim dan database lain bisa menyambung. Lakukan bila komputer diganti atau rusak.`, ok: 'Lepas ikatan', bahaya: true }))) return
  void jalankan(async () => {
    await api(`${base()}/kantor/${k.id}/ikatan`, { method: 'DELETE', sukses: `Ikatan kantor ${k.nama} dilepas.` })
    await muat()
  })
}

function siapkanCetak() {
  const kantor = daftar.value?.kantor.find(k => k.id === kantorId.value)?.nama ?? ''
  const usaha = props.tenant.nama
  void jalankan(async () => {
    if (!secret.value) secret.value = (await api<{ secret_key: string }>(`${base()}/secret-key`, { cache: 'no-store' })).secret_key
    cetak.value = { tenant: usaha, kantor, secret: secret.value, token: token.value }
    await nextTick()
    window.print()
  })
}

function salin(value: string) {
  void jalankan(() => navigator.clipboard.writeText(value))
}
onMounted(() => void jalankan(muat))

async function buatUlangKunci() {
  if (!(await konfirmasi({ judul: 'Buat ulang Secret Key?', pesan: 'Semua desktop yang memakai Secret Key lama berhenti mengirim sampai diisi kunci baru.', ok: 'Buat ulang', bahaya: true }))) return
  await jalankan(async () => {
    secret.value = (await api<{ secret_key: string }>(`${base()}/secret-key`, { method: 'POST', sukses: 'Secret Key dibuat ulang.' })).secret_key
  })
}
</script>

<template>
  <div class="flex flex-col gap-5">
    <p v-if="galat" role="alert" class="rounded-lg border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">{{ galat }}</p>
    <p v-if="sibuk" role="status" class="text-sm text-muted-foreground">Memproses…</p>
    <template v-if="daftar">
      <section class="kartu grid gap-3 p-5" aria-labelledby="h-secret">
        <div>
          <h3 id="h-secret" class="text-lg font-semibold">Secret Key usaha</h3>
          <p class="text-sm text-muted-foreground">Kunci tetap milik usaha ini. Berikan bersama Personal Token ke aplikasi UsahaKu desktop.</p>
        </div>
        <div v-if="secret" class="flex flex-wrap items-end gap-2">
          <Bidang label="Secret Key" class="min-w-0 flex-1"><input class="isian" readonly :value="secret" autocomplete="off" spellcheck="false" /></Bidang>
          <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="salin(secret)">Salin</Button>
        </div>
        <div class="action-group lg:justify-start">
          <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="tampilkanKunci">{{ secret ? 'Sembunyikan' : 'Tampilkan Secret Key' }}</Button>
          <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="buatUlangKunci">Buat ulang</Button>
        </div>
      </section>

      <section class="kartu grid gap-3 p-5" aria-labelledby="h-kantor-sinkron">
        <div>
          <h3 id="h-kantor-sinkron" class="text-lg font-semibold">Kantor dan database terhubung</h3>
          <p class="text-sm text-muted-foreground">Satu kantor hanya menerima satu database. Lepas ikatan bila komputer diganti atau rusak. Kantor nonaktif tidak menerima sinkron; datanya tetap tersimpan.</p>
        </div>
        <TabelRekaman resource="ikatan-kantor" label="ikatan database per kantor" :rows="daftar.kantor" :row-key="(k) => k.id" :columns="[{ label: 'Kantor', value: (k) => k.nama }, { label: 'Status', value: (k) => (k.aktif === false ? 'Nonaktif' : 'Aktif') }, { label: 'Database terhubung', value: (k) => (k.ikatan ? `${k.ikatan.mesin}, sinkron terakhir ${waktu(k.ikatan.terakhir_pada)}` : 'Belum ada database terhubung') }]">
          <template #aksi="{ row: k }">
            <TombolAksi :ikon="k.aktif === false ? Power : PowerOff" :label="k.aktif === false ? 'Aktifkan' : 'Nonaktifkan'" :disabled="sibuk" :data-testid="`aktif-${k.id}`" @click="setAktif(k, k.aktif === false)"/>
            <template v-if="k.ikatan">
              <TombolAksi :ikon="Unlink" label="Lepas ikatan" :disabled="sibuk" @click="lepas(k)"/>
            </template>
          </template>
        </TabelRekaman>
        <p v-if="!daftar.kantor.length" class="text-sm text-muted-foreground">Belum ada kantor. Tambahkan kantor pertama di bawah.</p>
        <form class="grid gap-2 border-t pt-4 lg:flex lg:items-end" @submit.prevent="buatKantor">
          <Bidang label="Nama kantor baru" class="min-w-0 flex-1"><input v-model="kantorBaru" class="isian" required maxlength="120" /></Bidang>
          <Button type="submit" hierarchy="secondary" :disabled="sibuk">Tambah kantor</Button>
        </form>
      </section>

      <section class="kartu grid gap-3 p-5" aria-labelledby="h-token">
        <div>
          <h3 id="h-token" class="text-lg font-semibold">Personal Token</h3>
          <p class="text-sm text-muted-foreground">Satu token untuk satu kantor dan punya masa berlaku. Nilainya hanya tampil sekali saat dibuat.</p>
        </div>
        <form v-if="daftar.kantor.length" class="grid gap-3 sm:grid-cols-3" @submit.prevent="buatToken">
          <Bidang label="Kantor"><SelectDropdown v-model="kantorId" :options="daftar.kantor.map((k) => ({ value: k.id, label: k.nama }))" searchable mandatory-selected placeholder="Pilih kantor" /></Bidang>
          <Bidang label="Label token" hint="Contoh: Perangkat kasir utama."><input v-model="label" class="isian" required maxlength="120" /></Bidang>
          <Bidang label="Masa berlaku"><select v-model.number="berlakuHari" class="isian"><option v-for="[hari, nama] in MASA" :key="hari" :value="hari">{{ nama }}</option></select></Bidang>
          <div class="sm:col-span-3"><Button class="max-lg:w-full" type="submit" :disabled="sibuk">Buat Personal Token</Button></div>
        </form>
        <p v-else class="text-sm text-muted-foreground">Tambahkan kantor dulu agar token bisa dibuat.</p>

        <div v-if="token" class="grid gap-2 rounded-xl border border-primary/40 bg-accent/50 p-4" role="status">
          <Bidang label="Personal Token baru" hint="Salin sekarang. Nilai token tidak bisa dilihat lagi."><input class="isian" readonly :value="token" autocomplete="off" spellcheck="false" /></Bidang>
          <div class="action-group lg:justify-start">
            <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="salin(token)">Salin Personal Token</Button>
            <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="siapkanCetak">Unduh panduan PDF</Button>
          </div>
        </div>

        <TabelRekaman v-if="daftar.token.length" resource="token-sinkron" label="token sinkron" judul="Token sinkron" :rows="daftar.token" :row-key="(t) => t.id" :columns="[{ label: 'Nama', value: (t) => t.nama }, { label: 'Kantor', value: (t) => t.kantor }, { label: 'Masa berlaku', value: (t) => masaToken(t.berakhir).teks }]">
          <template #field="{ row: t, column, value }">
            <Badge v-if="column === 'Masa berlaku'" :variant="masaToken(t.berakhir).variant" size="sm">{{ value }}</Badge>
            <template v-else>{{ value }}</template>
          </template>
          <template #aksi="{ row: t }">
            <TombolAksi :ikon="Ban" label="Cabut" :disabled="sibuk" @click="cabut(t)"/>
          </template>
        </TabelRekaman>
        <p v-else class="text-sm text-muted-foreground">Belum ada Personal Token aktif.</p>
      </section>
    </template>
  </div>

  <section v-if="cetak" class="lembar-cetak" aria-label="Lembar serah terima">
    <h2>Sambungan UsahaKu ke UsahaCentrall</h2>
    <p>Usaha: {{ cetak.tenant }}<br />Kantor: {{ cetak.kantor }}</p>
    <p>Alamat server: {{ origin }}</p>
    <p>Secret Key: <code>{{ cetak.secret }}</code></p>
    <p>Personal Token: <code>{{ cetak.token || '(tempel token yang baru dibuat)' }}</code></p>
    <h3>Cara menyambungkan UsahaKu desktop</h3>
    <ol>
      <li>Masuk ke UsahaKu sebagai pemilik, buka Pengaturan → Backup &amp; sinkron → Server pusat.</li>
      <li>Isi Alamat server, Secret Key, dan Personal Token di atas, lalu tekan Hubungkan.</li>
      <li>Setelah nama usaha dan kantor tampil, data terkirim otomatis saat ada internet. Kasir tetap berjalan tanpa internet.</li>
      <li>Satu kantor hanya bisa terhubung ke satu database. Komputer diganti atau rusak: minta admin menekan Lepas ikatan, lalu sambungkan ulang.</li>
      <li>Token hilang: minta admin mencabut dan menerbitkan token baru.</li>
    </ol>
    <p>Simpan lembar ini di tempat aman dan jangan dibagikan. Di jendela cetak pilih “Simpan sebagai PDF”.</p>
  </section>
</template>

<style>
.lembar-cetak { display: none; }
@media print {
  body * { visibility: hidden; }
  .lembar-cetak, .lembar-cetak * { visibility: visible; }
  .lembar-cetak { display: block !important; position: absolute; left: 0; top: 0; }
}
</style>
