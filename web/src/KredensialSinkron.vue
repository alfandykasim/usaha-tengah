<script setup lang="ts">
import DaftarRekaman from './components/DaftarRekaman.vue'
import { nextTick, onMounted, ref } from 'vue'
import { Button } from '@idds/vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'

interface Ikatan { mesin: string; terhubung_pada: string; terakhir_pada: string }
interface Kantor { id: string; nama: string; ikatan: Ikatan | null }
interface Token { id: string; nama: string; kantor: string }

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
const cabutId = ref('')
const lepasId = ref('')
const ulangKonfirmasi = ref(false)
const origin = window.location.origin
const cetak = ref<{ tenant: string; kantor: string; secret: string; token: string } | null>(null)

async function jalankan(aksi: () => Promise<void>) {
  if (sibuk.value) return
  sibuk.value = true
  galat.value = ''
  try {
    await aksi()
  } catch (error) {
    galat.value = (error as Error).message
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
      method: 'POST', body: JSON.stringify({ nama: kantorBaru.value }),
    })
    kantorBaru.value = ''
    kantorId.value = kantor.id
    await muat()
  })
}

function buatToken() {
  void jalankan(async () => {
    token.value = (await api<{ personal_token: string }>(`${base()}/token`, {
      method: 'POST', body: JSON.stringify({ nama: label.value, kantor_id: kantorId.value }),
    })).personal_token
    label.value = ''
    await muat()
  })
}

function cabut(id: string) {
  void jalankan(async () => {
    await api(`${base()}/token/${id}`, { method: 'DELETE' })
    cabutId.value = ''
    token.value = ''
    await muat()
  })
}

function lepas(id: string) {
  void jalankan(async () => {
    await api(`${base()}/kantor/${id}/ikatan`, { method: 'DELETE' })
    lepasId.value = ''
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
  await jalankan(async () => {
    secret.value = (await api<{ secret_key: string }>(`${base()}/secret-key`, { method: 'POST' })).secret_key
    ulangKonfirmasi.value = false
  })
}
</script>

<template>
  <section class="kartu grid gap-4 p-4 sm:p-6">
    <h2 class="text-lg font-semibold">Sinkron laporan UsahaKu</h2>
    <p class="text-sm text-muted-foreground">Sambungkan desktop UsahaKu agar laporan dari kantor bisa dibuka secara online.</p>
      <p v-if="galat" role="alert" class="text-sm text-destructive">{{ galat }}</p>
      <p v-if="sibuk" role="status" class="text-sm text-muted-foreground">Memproses…</p>
      <template v-if="daftar">
        <div class="grid gap-2">
          <Button type="button" hierarchy="secondary" class="justify-self-start" :disabled="sibuk" @click="tampilkanKunci">
            {{ secret ? 'Sembunyikan Secret Key' : 'Tampilkan Secret Key' }}
          </Button>
          <div v-if="secret" class="flex flex-wrap items-end gap-2">
            <Bidang label="Secret Key usaha" class="min-w-0 flex-1">
              <input class="isian" readonly :value="secret" autocomplete="off" spellcheck="false" />
            </Bidang>
            <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="salin(secret)">Salin Secret Key</Button>
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <Button v-if="!ulangKonfirmasi" type="button" hierarchy="secondary" :disabled="sibuk" @click="ulangKonfirmasi = true">Buat ulang Secret Key</Button>
            <template v-else>
              <p class="text-sm">Semua desktop yang memakai Secret Key lama berhenti mengirim sampai diisi kunci baru. Lanjutkan?</p>
              <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="ulangKonfirmasi = false">Batal</Button>
              <Button type="button" :disabled="sibuk" @click="buatUlangKunci">Buat ulang</Button>
            </template>
          </div>
        </div>

        <form class="flex flex-wrap items-end gap-2" @submit.prevent="buatKantor">
          <Bidang label="Nama kantor baru" class="min-w-0 flex-1">
            <input v-model="kantorBaru" class="isian" required maxlength="120" />
          </Bidang>
          <Button type="submit" hierarchy="secondary" :disabled="sibuk || !kantorBaru.trim()">Tambah kantor</Button>
        </form>

        <form v-if="daftar.kantor.length" class="grid gap-2 sm:grid-cols-2" @submit.prevent="buatToken">
          <Bidang label="Kantor">
            <select v-model="kantorId" class="isian" required>
              <option v-for="k in daftar.kantor" :key="k.id" :value="k.id">{{ k.nama }}</option>
            </select>
          </Bidang>
          <Bidang label="Label token" hint="Contoh Perangkat kasir utama">
            <input v-model="label" class="isian" required maxlength="120" />
          </Bidang>
          <Button type="submit" class="justify-self-start" :disabled="sibuk || !label.trim()">Buat Personal Token</Button>
        </form>

        <div v-if="token" class="grid gap-2 rounded-lg border p-3">
          <Bidang label="Personal Token baru" hint="Salin sekarang. Nilai token hanya ditampilkan saat dibuat.">
            <input class="isian" readonly :value="token" autocomplete="off" spellcheck="false" />
          </Bidang>
          <div class="flex flex-wrap gap-2">
            <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="salin(token)">Salin Personal Token</Button>
            <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="siapkanCetak">Unduh panduan PDF</Button>
          </div>
        </div>

        <ul class="grid gap-2" aria-label="Ikatan database per kantor">
          <li v-for="k in daftar.kantor" :key="k.id" class="flex flex-wrap items-center justify-between gap-2 border-t pt-2">
            <span>{{ k.nama }}
              <span v-if="k.ikatan" class="text-sm text-muted-foreground">— terikat ke {{ k.ikatan.mesin }}, sinkron terakhir {{ waktu(k.ikatan.terakhir_pada) }}</span>
              <span v-else class="text-sm text-muted-foreground">— belum ada database terhubung</span>
            </span>
            <template v-if="k.ikatan">
              <Button v-if="lepasId !== k.id" type="button" hierarchy="secondary" :disabled="sibuk" @click="lepasId = k.id">Lepas ikatan</Button>
              <template v-else>
                <p class="text-sm">Database yang terikat berhenti dan database lain bisa menyambung.</p>
                <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="lepasId = ''">Batal</Button>
                <Button type="button" :disabled="sibuk" @click="lepas(k.id)">Lepas ikatan</Button>
              </template>
            </template>
          </li>
        </ul>

        <DaftarRekaman v-if="daftar.token.length" resource="token-sinkron" label="token sinkron">
          <li v-for="t in daftar.token" :key="t.id" class="flex flex-wrap items-center justify-between gap-2 border-t pt-2">
            <span>{{ t.nama }} <span class="text-sm text-muted-foreground">({{ t.kantor }})</span></span>
            <Button v-if="cabutId !== t.id" type="button" hierarchy="secondary" :disabled="sibuk" @click="cabutId = t.id">Cabut</Button>
            <template v-else>
              <p class="text-sm">Semua perangkat yang memakai token ini akan berhenti mengirim.</p>
              <Button type="button" hierarchy="secondary" :disabled="sibuk" @click="cabutId = ''">Batal</Button>
              <Button type="button" :disabled="sibuk" @click="cabut(t.id)">Cabut token</Button>
            </template>
          </li>
        </DaftarRekaman>
      </template>
  </section>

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
