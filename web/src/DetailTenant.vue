<script setup lang="ts">
import { Alert, Badge, Button } from '@idds/vue'
import { ArrowLeft, Building2 } from '@lucide/vue'
import { ref, watch } from 'vue'
import DaftarRekaman from './components/DaftarRekaman.vue'
import KredensialSinkron from './KredensialSinkron.vue'
import { api } from '@/lib/api'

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
  } catch (failure) {
    if ((failure as { status?: number }).status === 401) emit('keluar')
    else error.value = (failure as Error).message
  } finally {
    loading.value = false
  }
}

watch(() => props.tenantId, load, { immediate: true })
</script>

<template>
  <section class="flex min-w-0 flex-col gap-5" aria-labelledby="detail-tenant-judul">
    <header class="flex flex-wrap items-start justify-between gap-3">
      <div>
        <h1 id="detail-tenant-judul" class="flex items-center gap-2 text-2xl font-bold wrap-anywhere">
          <Building2 :size="24" class="shrink-0 text-primary" aria-hidden="true" />
          {{ data?.nama ?? 'Detail tenant' }}
        </h1>
        <p class="text-sm text-muted-foreground">Profil usaha, pengguna, kantor, sinkron laporan, dan serial. Tekan Lihat sebagai pada pemilik untuk membuka laporannya.</p>
      </div>
      <Button hierarchy="secondary" :prefix-icon="ArrowLeft" @click="emit('kembali')">Kembali ke tenant</Button>
    </header>

    <p v-if="loading" role="status" class="text-sm text-muted-foreground">Memuat detail tenant…</p>
    <div v-if="error" class="flex flex-wrap items-center gap-2">
      <Alert role="alert" variant="critical" :message="error" />
      <Button hierarchy="secondary" @click="load">Coba lagi</Button>
    </div>

    <template v-if="data">
      <section class="kartu p-4 sm:p-6" aria-labelledby="profil-tenant-judul">
        <h2 id="profil-tenant-judul" class="mb-3 text-lg font-semibold">Profil usaha</h2>
        <dl class="grid gap-3 text-sm wrap-anywhere sm:grid-cols-3">
          <div><dt class="text-muted-foreground">Status</dt><dd><Badge :variant="data.aktif ? 'success' : 'neutral'" size="sm">{{ data.aktif ? 'Aktif' : 'Nonaktif' }}</Badge></dd></div>
          <div><dt class="text-muted-foreground">Email kontak</dt><dd>{{ data.email_kontak ?? '—' }}</dd></div>
          <div><dt class="text-muted-foreground">Telepon</dt><dd>{{ data.telepon ?? '—' }}</dd></div>
        </dl>
      </section>

      <section class="kartu flex flex-col gap-3 p-4" aria-labelledby="detail-pengguna">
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
      </section>

      <section class="kartu flex flex-col gap-3 p-4" aria-labelledby="detail-kantor">
        <h2 id="detail-kantor" class="text-lg font-semibold">Kantor</h2>
        <p v-if="!data.kantor.length" class="text-sm text-muted-foreground">Belum ada kantor.</p>
        <DaftarRekaman v-else resource="detail-tenant-kantor" label="kantor tenant">
          <li v-for="office in data.kantor" :key="office.id" class="flex flex-wrap justify-between gap-2 rounded-lg border p-3">
            <p class="font-medium">{{ office.nama }}</p>
            <p class="text-sm text-muted-foreground">{{ office.terakhir_sinkron ? dateTime.format(new Date(office.terakhir_sinkron)) : 'Belum pernah sinkron' }}</p>
          </li>
        </DaftarRekaman>
      </section>

      <KredensialSinkron :tenant="{ id: data.id, nama: data.nama }" />

      <section class="kartu flex flex-col gap-3 p-4" aria-labelledby="detail-serial">
        <h2 id="detail-serial" class="text-lg font-semibold">Serial</h2>
        <p v-if="!data.serial.length" class="text-sm text-muted-foreground">Belum ada serial terdaftar.</p>
        <DaftarRekaman v-else resource="detail-tenant-serial" label="serial tenant">
          <li v-for="license in data.serial" :key="license.id" class="flex flex-wrap items-center justify-between gap-2 rounded-lg border p-3">
            <div>
              <p class="font-medium">{{ license.nama }}</p>
              <p class="text-sm text-muted-foreground">Berakhir {{ license.berakhir ?? '—' }} · perangkat {{ license.perangkat_terpakai }}/{{ license.maks_perangkat }}</p>
            </div>
            <Badge :variant="license.status === 'aktif' ? 'success' : 'neutral'" size="sm">{{ license.status === 'aktif' ? 'Aktif' : 'Dicabut' }}</Badge>
          </li>
        </DaftarRekaman>
      </section>
    </template>
  </section>
</template>
