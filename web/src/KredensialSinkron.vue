<script setup lang="ts">
import DaftarRekaman from './components/DaftarRekaman.vue'
import { ref } from 'vue'
import { Button } from '@idds/vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'

interface Kantor { id: string; nama: string }
interface Token { id: string; nama: string; kantor: string }

const daftar = ref<{ kantor: Kantor[]; token: Token[] } | null>(null)
const terbuka = ref(false)
const sibuk = ref(false)
const galat = ref('')
const secret = ref('')
const token = ref('')
const kantorId = ref('')
const kantorBaru = ref('')
const label = ref('')
const cabutId = ref('')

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
  daftar.value = await api<{ kantor: Kantor[]; token: Token[] }>('/tenant/sinkron')
  if (!daftar.value.kantor.some(k => k.id === kantorId.value)) {
    kantorId.value = daftar.value.kantor[0]?.id ?? ''
  }
}

function buka() {
  terbuka.value = !terbuka.value
  secret.value = ''
  token.value = ''
  cabutId.value = ''
  if (terbuka.value) void jalankan(muat)
}

function tampilkanKunci() {
  if (secret.value) {
    secret.value = ''
    return
  }
  void jalankan(async () => {
    secret.value = (await api<{ secret_key: string }>('/tenant/sinkron/secret-key', { cache: 'no-store' })).secret_key
  })
}

function buatKantor() {
  void jalankan(async () => {
    const kantor = await api<Kantor>('/tenant/sinkron/kantor', {
      method: 'POST', body: JSON.stringify({ nama: kantorBaru.value }),
    })
    kantorBaru.value = ''
    kantorId.value = kantor.id
    await muat()
  })
}

function buatToken() {
  void jalankan(async () => {
    token.value = (await api<{ personal_token: string }>('/tenant/sinkron/token', {
      method: 'POST', body: JSON.stringify({ nama: label.value, kantor_id: kantorId.value }),
    })).personal_token
    label.value = ''
    await muat()
  })
}

function cabut(id: string) {
  void jalankan(async () => {
    await api(`/tenant/sinkron/token/${id}`, { method: 'DELETE' })
    cabutId.value = ''
    token.value = ''
    await muat()
  })
}

function salin(value: string) {
  void jalankan(() => navigator.clipboard.writeText(value))
}
</script>

<template>
  <section class="kartu grid gap-4 p-4 sm:p-6">
    <h2 class="text-lg font-semibold">Sinkron laporan UsahaKu</h2>
    <p class="text-sm text-muted-foreground">Sambungkan desktop UsahaKu agar laporan dari kantor bisa dibuka secara online.</p>
    <Button type="button" hierarchy="secondary" class="justify-self-start" :disabled="sibuk" :aria-expanded="terbuka" @click="buka">
      {{ terbuka ? 'Tutup pengaturan sinkron' : 'Kelola sambungan' }}
    </Button>
    <template v-if="terbuka">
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
          <Button type="button" hierarchy="secondary" class="justify-self-start" :disabled="sibuk" @click="salin(token)">Salin Personal Token</Button>
        </div>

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
    </template>
  </section>
</template>
