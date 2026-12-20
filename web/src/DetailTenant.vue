<script setup lang="ts">
import { UserCheck } from '@lucide/vue'
import TombolAksi from './components/TombolAksi.vue'
import { pesanInline } from '@/lib/toast'
import { Badge, Button } from '@idds/vue'
import { ArrowLeft, Building2, KeyRound, LayoutDashboard, RefreshCw, Users } from '@lucide/vue'
import { ref, watch } from 'vue'
import TabelRekaman from './components/TabelRekaman.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuStat from './components/KartuStat.vue'
import TabHalaman from './components/TabHalaman.vue'
import Bidang from './Bidang.vue'
import KredensialSinkron from './KredensialSinkron.vue'
import SerialTenant from './SerialTenant.vue'
import { api, rupiah } from '@/lib/api'
import { useParam } from '@/lib/rute'

interface Detail {
  id: string
  nama: string
  aktif: boolean
  email_kontak: string | null
  telepon: string | null
  paket: string
  maks_kantor: number | null
  aktif_sampai: string | null
  pengguna: { id: string; email: string; role: 'owner' | 'manajer'; aktif: boolean }[]
  kantor: { id: string; nama: string; terakhir_sinkron: string | null }[]
  serial: { id: string; nama: string; berakhir: string | null; status: string; maks_perangkat: number; perangkat_terpakai: number }[]
}

const props = defineProps<{ tenantId: string }>()
const emit = defineEmits<{ kembali: []; keluar: []; lihat: [userId: string] }>()
const TAB = [
  { id: 'ringkasan', label: 'Ringkasan', ikon: LayoutDashboard },
  { id: 'pengguna', label: 'Pengguna', ikon: Users },
  { id: 'kantor', label: 'Kantor', ikon: Building2 },
  { id: 'serial', label: 'Serial', ikon: KeyRound },
  { id: 'sinkron', label: 'Sinkron', ikon: RefreshCw },
] as const
const tab = useParam('tab', 'ringkasan', true)
interface Pratinjau { dari: string; sampai: string; total: { omzet: number; jumlah_transaksi: number; kas_masuk: number; kas_keluar: number } }
const pratinjau = ref<Pratinjau | null>(null)
const emailPemilik = ref('')
const pesanPemilik = ref('')
const data = ref<Detail | null>(null)
const loading = ref(false)
const error = ref('')
const dateTime = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeStyle: 'short' })

async function load() {
  if (loading.value) return
  loading.value = true
  error.value = ''
  try {
    data.value = await api<Detail>(`/admin/tenant/${encodeURIComponent(props.tenantId)}`)
    pratinjau.value = await api<Pratinjau>(`/admin/tenant/${encodeURIComponent(props.tenantId)}/pratinjau`).catch(() => null)
  } catch (failure) {
    if ((failure as { status?: number }).status === 401) emit('keluar')
    else error.value = pesanInline(failure)
  } finally {
    loading.value = false
  }
}

// Paket langganan: isian disalin dari data saat dimuat; kosong = tanpa batas.
const paket = ref({ nama: '', maks: '', sampai: '' })
watch(data, (d) => d && (paket.value = { nama: d.paket, maks: d.maks_kantor ? String(d.maks_kantor) : '', sampai: d.aktif_sampai ?? '' }))
const menyimpanPaket = ref(false)
async function simpanPaket() {
  if (menyimpanPaket.value) return
  menyimpanPaket.value = true
  try {
    await api(`/admin/tenant/${encodeURIComponent(props.tenantId)}/paket`, {
      method: 'PUT',
      body: JSON.stringify({ paket: paket.value.nama, maks_kantor: paket.value.maks ? Number(paket.value.maks) : null, aktif_sampai: paket.value.sampai || null }),
      sukses: 'Paket langganan disimpan.',
    })
    await load()
  } catch (e) {
    if ((e as { status?: number }).status === 401) emit('keluar')
  } finally {
    menyimpanPaket.value = false
  }
}

async function tambahPemilik() {
  pesanPemilik.value = ''
  try {
    await api(`/admin/tenant/${encodeURIComponent(props.tenantId)}/pemilik`, { method: 'POST', body: JSON.stringify({ email: emailPemilik.value }), sukses: `${emailPemilik.value} dihubungkan sebagai pemilik.` })
    emailPemilik.value = ''
    loading.value = false
    await load()
  } catch (failure) {
    pesanPemilik.value = pesanInline(failure)
  }
}

watch(() => props.tenantId, load, { immediate: true })
</script>

<template>
  <HalamanPanel :judul="data?.nama ?? 'Detail tenant'" :deskripsi="data ? (data.email_kontak ?? 'Email kontak belum diisi') : undefined" :galat="error">
    <template #aksi>
      <Badge v-if="data" :variant="data.aktif ? 'success' : 'neutral'" size="sm">{{ data.aktif ? 'Aktif' : 'Nonaktif' }}</Badge>
      <Button hierarchy="secondary" :prefix-icon="ArrowLeft" @click="emit('kembali')">Semua tenant</Button>
    </template>
    <template v-if="data" #tab><TabHalaman v-model="tab" :tabs="TAB" label="Bagian tenant" /></template>

    <p v-if="loading" role="status" class="text-sm text-muted-foreground">Memuat detail tenant…</p>
    <Button v-if="error" hierarchy="secondary" class="self-start" @click="load">Coba lagi</Button>

    <template v-if="data">
      <div :id="`panel-${tab}`" role="tabpanel" :aria-labelledby="`tab-${tab}`" tabindex="0" class="outline-none">
        <div v-if="tab === 'ringkasan'" class="grid gap-4 lg:grid-cols-2">
          <section class="kartu p-5" aria-labelledby="profil-tenant-judul">
            <h2 id="profil-tenant-judul" class="mb-3 text-lg font-semibold">Profil usaha</h2>
            <dl class="grid gap-3 text-sm wrap-anywhere">
              <div><dt class="text-muted-foreground">Email kontak</dt><dd>{{ data.email_kontak ?? '—' }}</dd></div>
              <div><dt class="text-muted-foreground">Telepon</dt><dd>{{ data.telepon ?? '—' }}</dd></div>
            </dl>
            <form class="mt-4 grid gap-3 border-t pt-4 sm:grid-cols-3" data-testid="form-paket" @submit.prevent="simpanPaket">
              <h3 class="font-semibold sm:col-span-3">Paket langganan</h3>
              <Bidang label="Nama paket"><input v-model="paket.nama" required maxlength="60" class="isian" /></Bidang>
              <Bidang label="Batas kantor" hint="Kosong = tanpa batas."><input v-model="paket.maks" type="number" min="1" inputmode="numeric" class="isian" data-testid="paket-maks" /></Bidang>
              <Bidang label="Berlaku sampai" hint="Kosong = tanpa batas waktu."><input v-model="paket.sampai" type="date" class="isian" /></Bidang>
              <p class="text-sm text-muted-foreground sm:col-span-3">Kantor baru (aktivasi perangkat) ditolak bila batas tercapai atau paket berakhir. Kantor yang sudah ada tetap sinkron. Pemilik diberi tahu 14 hari sebelum berakhir.</p>
              <div class="sm:col-span-3"><Button type="submit" :disabled="menyimpanPaket">Simpan paket</Button></div>
            </form>
            <a :href="`/api/v1/admin/tenant/${encodeURIComponent(tenantId)}/ekspor`" download data-testid="ekspor-tenant" class="mt-4 inline-flex min-h-11 items-center rounded-lg border px-4 text-sm font-semibold hover:bg-accent">Unduh semua data usaha (.json)</a>
          </section>
          <section v-if="pratinjau?.total" class="kartu p-5 lg:col-span-2" aria-labelledby="pratinjau-judul" data-testid="pratinjau">
            <h2 id="pratinjau-judul" class="mb-1 text-lg font-semibold">Laporan bulan ini</h2>
            <p class="mb-3 text-sm text-muted-foreground">{{ pratinjau.dari }} s.d. {{ pratinjau.sampai }}, dari data yang sudah dikirim desktop. Tekan Lihat sebagai untuk laporan lengkap.</p>
            <ul class="grid grid-cols-2 gap-3 text-center text-sm lg:grid-cols-4">
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-xl font-bold tabular-nums">{{ rupiah(pratinjau.total.omzet) }}</p><p class="text-muted-foreground">Omzet</p></li>
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-xl font-bold tabular-nums">{{ pratinjau.total.jumlah_transaksi }}</p><p class="text-muted-foreground">Transaksi</p></li>
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-xl font-bold tabular-nums">{{ rupiah(pratinjau.total.kas_masuk) }}</p><p class="text-muted-foreground">Kas masuk</p></li>
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-xl font-bold tabular-nums">{{ rupiah(pratinjau.total.kas_keluar) }}</p><p class="text-muted-foreground">Kas keluar</p></li>
            </ul>
          </section>
          <section class="kartu p-5" aria-labelledby="ringkas-judul">
            <h2 id="ringkas-judul" class="mb-3 text-lg font-semibold">Ringkasan</h2>
            <div class="grid grid-cols-3 gap-3"><KartuStat label="Pengguna" :nilai="data.pengguna.length" /><KartuStat label="Kantor" :nilai="data.kantor.length" /><KartuStat label="Serial aktif" :nilai="data.serial.filter((x) => x.status === 'aktif').length" /></div>
            <div class="mt-4 flex flex-wrap gap-2">
              <Button v-for="user in data.pengguna.filter((u) => u.role === 'owner' && u.aktif)" v-show="data.aktif" :key="user.id" hierarchy="secondary" size="sm" @click="emit('lihat', user.id)">Lihat sebagai {{ user.email }}</Button>
            </div>
          </section>
        </div>

        <section v-else-if="tab === 'pengguna'" class="kartu flex flex-col gap-3 p-5" aria-labelledby="detail-pengguna">
          <h2 id="detail-pengguna" class="text-lg font-semibold">Pengguna</h2>
          <p v-if="!data.pengguna.length" class="text-sm text-muted-foreground">Belum ada pengguna tenant.</p>
          <TabelRekaman v-else resource="detail-tenant-pengguna" label="pengguna tenant" :rows="data.pengguna" :row-key="(u) => u.id" :columns="[{ label: 'Email', value: (u) => u.email }, { label: 'Peran', value: (u) => (u.role === 'owner' ? 'Pemilik' : 'Manajer') }, { label: 'Status', value: (u) => (u.aktif ? 'Aktif' : 'Nonaktif') }]">
            <template #aksi="{ row: user }">
              <TombolAksi :ikon="UserCheck" label="Lihat sebagai" v-if="data.aktif && user.aktif && user.role === 'owner'" @click="emit('lihat', user.id)"/>
            </template>
          </TabelRekaman>
          <form class="grid gap-2 border-t pt-3 sm:grid-cols-[1fr_auto] sm:items-end" @submit.prevent="tambahPemilik">
            <div class="grid gap-1">
              <label for="email-pemilik-ada" class="text-sm font-medium">Hubungkan akun pemilik yang sudah ada</label>
              <input id="email-pemilik-ada" v-model="emailPemilik" type="email" required class="isian min-h-11" placeholder="pemilik@usaha.id" />
              <p class="text-xs text-muted-foreground">Satu akun bisa memegang beberapa usaha dan melihat laporannya digabung atau per usaha. Serial dan sambungan sinkron tetap terpisah per usaha.</p>
            </div>
            <Button type="submit" hierarchy="secondary" class="min-h-11">Hubungkan</Button>
            <p v-if="pesanPemilik" role="alert" class="text-sm text-destructive sm:col-span-2">{{ pesanPemilik }}</p>
          </form>
        </section>

        <section v-else-if="tab === 'kantor'" class="kartu flex flex-col gap-3 p-5" aria-labelledby="detail-kantor">
          <h2 id="detail-kantor" class="text-lg font-semibold">Kantor</h2>
          <p v-if="!data.kantor.length" class="text-sm text-muted-foreground">Belum ada kantor. Tambahkan di tab Sinkron.</p>
          <TabelRekaman v-else resource="detail-tenant-kantor" label="kantor tenant" :rows="data.kantor" :row-key="(o) => o.id" :columns="[{ label: 'Kantor', value: (o) => o.nama }, { label: 'Sinkron terakhir', value: (o) => (o.terakhir_sinkron ? dateTime.format(new Date(o.terakhir_sinkron)) : 'Belum pernah sinkron') }]" />
        </section>

        <SerialTenant v-else-if="tab === 'serial'" :tenant="{ id: data.id, nama: data.nama }" :serial="data.serial" @berubah="load" @keluar="emit('keluar')" />

        <KredensialSinkron v-else :tenant="{ id: data.id, nama: data.nama }" />
      </div>
    </template>
  </HalamanPanel>
</template>
