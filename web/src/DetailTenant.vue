<script setup lang="ts">
import { Alert, Badge, Button } from '@idds/vue'
import { ArrowLeft, Building2, KeyRound, LayoutDashboard, RefreshCw, Users } from '@lucide/vue'
import { ref, watch } from 'vue'
import DaftarRekaman from './components/DaftarRekaman.vue'
import KredensialSinkron from './KredensialSinkron.vue'
import SerialTenant from './SerialTenant.vue'
import { api, rupiah } from '@/lib/api'

interface Detail {
  id: string
  nama: string
  aktif: boolean
  email_kontak: string | null
  telepon: string | null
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
const tab = ref<(typeof TAB)[number]['id']>('ringkasan')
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
    else error.value = (failure as Error).message
  } finally {
    loading.value = false
  }
}

async function tambahPemilik() {
  pesanPemilik.value = ''
  try {
    await api(`/admin/tenant/${encodeURIComponent(props.tenantId)}/pemilik`, { method: 'POST', body: JSON.stringify({ email: emailPemilik.value }) })
    emailPemilik.value = ''
    loading.value = false
    await load()
  } catch (failure) {
    pesanPemilik.value = (failure as Error).message
  }
}

watch(() => props.tenantId, load, { immediate: true })
</script>

<template>
  <section class="flex min-w-0 flex-col gap-5" aria-labelledby="detail-tenant-judul">
    <header class="flex flex-col gap-3">
      <Button hierarchy="tertiary" size="sm" class="self-start" :prefix-icon="ArrowLeft" @click="emit('kembali')">Semua tenant</Button>
      <div class="flex flex-wrap items-start justify-between gap-3">
        <div class="min-w-0">
          <h1 id="detail-tenant-judul" class="flex items-center gap-2 text-2xl font-bold wrap-anywhere">
            <Building2 :size="24" class="shrink-0 text-primary" aria-hidden="true" />
            {{ data?.nama ?? 'Detail tenant' }}
          </h1>
          <p v-if="data" class="mt-1 flex items-center gap-2 text-sm text-muted-foreground"><Badge :variant="data.aktif ? 'success' : 'neutral'" size="sm">{{ data.aktif ? 'Aktif' : 'Nonaktif' }}</Badge>{{ data.email_kontak ?? 'Email kontak belum diisi' }}</p>
        </div>
      </div>
    </header>

    <p v-if="loading" role="status" class="text-sm text-muted-foreground">Memuat detail tenant…</p>
    <div v-if="error" class="flex flex-wrap items-center gap-2">
      <Alert role="alert" variant="critical" :message="error" />
      <Button hierarchy="secondary" @click="load">Coba lagi</Button>
    </div>

    <template v-if="data">
      <div role="tablist" aria-label="Bagian tenant" class="-mx-4 flex gap-1 overflow-x-auto border-b px-4 lg:mx-0 lg:px-0">
        <button
          v-for="t in TAB"
          :id="`tab-${t.id}`"
          :key="t.id"
          type="button"
          role="tab"
          :aria-selected="tab === t.id"
          :aria-controls="`panel-${t.id}`"
          :tabindex="tab === t.id ? 0 : -1"
          :data-testid="`tab-detail-${t.id}`"
          class="-mb-px flex min-h-11 shrink-0 items-center gap-2 border-b-2 px-4 text-sm font-medium"
          :class="tab === t.id ? 'border-primary text-primary' : 'border-transparent text-muted-foreground hover:text-foreground'"
          @click="tab = t.id"
        >
          <component :is="t.ikon" :size="16" aria-hidden="true" />{{ t.label }}
        </button>
      </div>

      <div :id="`panel-${tab}`" role="tabpanel" :aria-labelledby="`tab-${tab}`" tabindex="0" class="outline-none">
        <div v-if="tab === 'ringkasan'" class="grid gap-4 lg:grid-cols-2">
          <section class="kartu p-4 sm:p-6" aria-labelledby="profil-tenant-judul">
            <h2 id="profil-tenant-judul" class="mb-3 text-lg font-semibold">Profil usaha</h2>
            <dl class="grid gap-3 text-sm wrap-anywhere">
              <div><dt class="text-muted-foreground">Email kontak</dt><dd>{{ data.email_kontak ?? '—' }}</dd></div>
              <div><dt class="text-muted-foreground">Telepon</dt><dd>{{ data.telepon ?? '—' }}</dd></div>
            </dl>
          </section>
          <section v-if="pratinjau?.total" class="kartu p-4 sm:p-6 lg:col-span-2" aria-labelledby="pratinjau-judul" data-testid="pratinjau">
            <h2 id="pratinjau-judul" class="mb-1 text-lg font-semibold">Laporan bulan ini</h2>
            <p class="mb-3 text-sm text-muted-foreground">{{ pratinjau.dari }} s.d. {{ pratinjau.sampai }}, dari data yang sudah dikirim desktop. Tekan Lihat sebagai untuk laporan lengkap.</p>
            <ul class="grid grid-cols-2 gap-3 text-center text-sm lg:grid-cols-4">
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-xl font-bold tabular-nums">{{ rupiah(pratinjau.total.omzet) }}</p><p class="text-muted-foreground">Omzet</p></li>
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-xl font-bold tabular-nums">{{ pratinjau.total.jumlah_transaksi }}</p><p class="text-muted-foreground">Transaksi</p></li>
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-xl font-bold tabular-nums">{{ rupiah(pratinjau.total.kas_masuk) }}</p><p class="text-muted-foreground">Kas masuk</p></li>
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-xl font-bold tabular-nums">{{ rupiah(pratinjau.total.kas_keluar) }}</p><p class="text-muted-foreground">Kas keluar</p></li>
            </ul>
          </section>
          <section class="kartu p-4 sm:p-6" aria-labelledby="ringkas-judul">
            <h2 id="ringkas-judul" class="mb-3 text-lg font-semibold">Ringkasan</h2>
            <ul class="grid grid-cols-3 gap-3 text-center text-sm">
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-2xl font-bold">{{ data.pengguna.length }}</p><p class="text-muted-foreground">Pengguna</p></li>
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-2xl font-bold">{{ data.kantor.length }}</p><p class="text-muted-foreground">Kantor</p></li>
              <li class="rounded-lg bg-muted/60 p-3"><p class="text-2xl font-bold">{{ data.serial.filter((x) => x.status === 'aktif').length }}</p><p class="text-muted-foreground">Serial aktif</p></li>
            </ul>
            <div class="mt-4 flex flex-wrap gap-2">
              <Button v-for="user in data.pengguna.filter((u) => u.role === 'owner' && u.aktif)" v-show="data.aktif" :key="user.id" hierarchy="secondary" size="sm" @click="emit('lihat', user.id)">Lihat sebagai {{ user.email }}</Button>
            </div>
          </section>
        </div>

        <section v-else-if="tab === 'pengguna'" class="kartu flex flex-col gap-3 p-4" aria-labelledby="detail-pengguna">
          <h2 id="detail-pengguna" class="text-lg font-semibold">Pengguna</h2>
          <p v-if="!data.pengguna.length" class="text-sm text-muted-foreground">Belum ada pengguna tenant.</p>
          <DaftarRekaman v-else resource="detail-tenant-pengguna" label="pengguna tenant">
            <li v-for="user in data.pengguna" :key="user.id" class="flex flex-wrap items-center justify-between gap-3 rounded-lg border p-3">
              <div>
                <p class="font-medium">{{ user.email }}</p>
                <p class="text-sm text-muted-foreground">{{ user.role === 'owner' ? 'Pemilik' : 'Manajer' }} · {{ user.aktif ? 'Aktif' : 'Nonaktif' }}</p>
              </div>
              <Button v-if="data.aktif && user.aktif && user.role === 'owner'" hierarchy="secondary" size="sm" @click="emit('lihat', user.id)">Lihat sebagai</Button>
            </li>
          </DaftarRekaman>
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

        <section v-else-if="tab === 'kantor'" class="kartu flex flex-col gap-3 p-4" aria-labelledby="detail-kantor">
          <h2 id="detail-kantor" class="text-lg font-semibold">Kantor</h2>
          <p v-if="!data.kantor.length" class="text-sm text-muted-foreground">Belum ada kantor. Tambahkan di tab Sinkron.</p>
          <DaftarRekaman v-else resource="detail-tenant-kantor" label="kantor tenant">
            <li v-for="office in data.kantor" :key="office.id" class="flex flex-wrap justify-between gap-2 rounded-lg border p-3">
              <p class="font-medium">{{ office.nama }}</p>
              <p class="text-sm text-muted-foreground">{{ office.terakhir_sinkron ? dateTime.format(new Date(office.terakhir_sinkron)) : 'Belum pernah sinkron' }}</p>
            </li>
          </DaftarRekaman>
        </section>

        <SerialTenant v-else-if="tab === 'serial'" :tenant="{ id: data.id, nama: data.nama }" :serial="data.serial" @berubah="load" @keluar="emit('keluar')" />

        <KredensialSinkron v-else :tenant="{ id: data.id, nama: data.nama }" />
      </div>
    </template>
  </section>
</template>
