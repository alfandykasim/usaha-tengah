<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import Admin from './Admin.vue'
import SystemSettings from './SystemSettings.vue'
import AdminPengguna from './AdminPengguna.vue'
import GantiSandi from './GantiSandi.vue'
import Landing from './Landing.vue'
import Dasbor from './Dasbor.vue'
import LaporanKeuangan from './LaporanKeuangan.vue'
import Kantor from './Kantor.vue'
import Kas from './Kas.vue'
import Penjualan from './Penjualan.vue'
import Stok from './Stok.vue'
import Login from './Login.vue'
import DasborAdmin from './DasborAdmin.vue'
import PerangkatSinkron from './PerangkatSinkron.vue'
import RiwayatSinkron from './RiwayatSinkron.vue'
import MonitorSinkron from './MonitorSinkron.vue'
import PengaturanUsaha from './PengaturanUsaha.vue'
import PengaturanAplikasi from './PengaturanAplikasi.vue'
import Pengguna from './Pengguna.vue'
import Panduan from './Panduan.vue'
import Panel, { type Halaman } from './Panel.vue'
import { Button } from '@idds/vue'
import { api } from '@/lib/api'
import { useLayout } from '@/lib/layout'

interface Saya {
  email: string
  role: 'owner' | 'manajer' | 'superadmin'
  tenant: { nama: string } | null
  impersonated_by: string | null
}

// null = belum tahu; tanpa sesi → tampilkan login.
const saya = ref<Saya | null | false>(null)
const halaman = ref<Halaman>('utama')
const bukaLogin = ref(false) // landing → form login
const { desktop } = useLayout()

const muatSaya = () =>
  api<Saya>('/auth/saya').then(
    (s) => (saya.value = s),
    () => (saya.value = false),
  )

async function berhenti() {
  saya.value = await api<Saya>('/admin/impersonate/berhenti', { method: 'POST' }).catch(() => false)
}


// Panel ditutup saat sesi berakhir; kalau tidak, ia terbawa ke akun berikutnya yang masuk di peramban yang sama.
watch(saya, (s) => {
  if (!s) halaman.value = 'utama'
})

onMounted(muatSaya)
</script>

<template>
  <template v-if="saya">
    <Panel
      :role="saya.role"
      :email="saya.email"
      :tenant="saya.tenant?.nama ?? null"
      :impersonasi="!!saya.impersonated_by"
      :halaman="halaman"
      @pilih="halaman = $event"
      @keluar="saya = false"
    >
      <template v-if="saya.impersonated_by" #spanduk>
        <!-- Desktop: spanduk di atas konten. Mobile: identitas ringkas di bawah bilah atas. -->
        <div
          role="status"
          data-testid="spanduk"
          class="flex items-center justify-between gap-3 bg-amber-100 text-sm text-amber-900"
          :class="desktop ? 'px-6 py-2' : 'px-4 py-1'"
        >
          <span v-if="desktop">Anda melihat sebagai {{ saya.email }}<template v-if="saya.tenant"> ({{ saya.tenant.nama }})</template></span>
          <span v-else class="min-w-0 flex-1">
            <span class="block text-xs">Melihat sebagai</span>
            <span class="block truncate font-medium">{{ saya.email }}<template v-if="saya.tenant"> ({{ saya.tenant.nama }})</template></span>
          </span>
          <Button size="sm" hierarchy="secondary" :class="!desktop && 'shrink-0'" @click="berhenti">Berhenti</Button>
        </div>
      </template>
      <GantiSandi v-if="halaman === 'sandi' && !saya.impersonated_by" @tutup="halaman = 'utama'" @keluar="saya = false" />
      <Panduan v-else-if="halaman === 'panduan'" :role="saya.role === 'superadmin' ? 'superadmin' : 'owner'" :impersonasi="!!saya.impersonated_by" @tutup="halaman = 'utama'" />
      <template v-else-if="saya.role !== 'superadmin'">
        <Penjualan v-if="halaman === 'penjualan'" @keluar="saya = false" />
        <Kas v-else-if="halaman === 'kas'" @keluar="saya = false" />
        <Stok v-else-if="halaman === 'stok'" @keluar="saya = false" />
        <LaporanKeuangan v-else-if="halaman === 'keuangan'" @keluar="saya = false" />
        <Kantor v-else-if="halaman === 'kantor'" @keluar="saya = false" />
        <Pengguna v-else-if="halaman === 'pengguna' && saya.role === 'owner' && !saya.impersonated_by" :saya="saya.email" @keluar="saya = false" />
        <PengaturanUsaha
          v-else-if="halaman === 'pengaturan' && saya.role === 'owner' && !saya.impersonated_by"
          @keluar="saya = false"
          @tersimpan="saya.tenant && (saya.tenant.nama = $event)"
        />
        <PengaturanAplikasi v-else-if="halaman === 'aplikasi'" :email="saya.email" :role="saya.role" :tenant="saya.tenant?.nama ?? null" :impersonasi="!!saya.impersonated_by" @sandi="halaman = 'sandi'" />
        <Dasbor v-else @keluar="saya = false" />
      </template>
      <SystemSettings v-else-if="halaman === 'sistem'" @keluar="saya = false" />
      <AdminPengguna v-else-if="halaman === 'admin-pengguna'" @keluar="saya = false" />
      <DasborAdmin v-else-if="halaman === 'dasbor-admin'" @keluar="saya = false" />
      <PerangkatSinkron v-else-if="halaman === 'perangkat'" @keluar="saya = false" />
      <RiwayatSinkron v-else-if="halaman === 'riwayat-sinkron'" @keluar="saya = false" />
      <MonitorSinkron v-else-if="halaman === 'monitor-sinkron'" @keluar="saya = false" />
      <Admin v-else :bagian="halaman === 'audit' || halaman === 'landing' ? halaman : 'utama'" @keluar="saya = false" @lihat="muatSaya" />
    </Panel>
  </template>
  <template v-else-if="saya === false">
    <Login v-if="bukaLogin" @masuk="muatSaya" @kembali="bukaLogin = false" />
    <Landing v-else @masuk="bukaLogin = true" />
  </template>
</template>
