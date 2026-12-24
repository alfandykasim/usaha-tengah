<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import Admin from './Admin.vue'
import SystemSettings from './SystemSettings.vue'
import AdminPengguna from './AdminPengguna.vue'
import AdminPembaruan from './AdminPembaruan.vue'
import GantiSandi from './GantiSandi.vue'
import Landing from './Landing.vue'
import Dasbor from './Dasbor.vue'
import LaporanKeuangan from './LaporanKeuangan.vue'
import Akuntansi from './Akuntansi.vue'
import Kantor from './Kantor.vue'
import Kas from './Kas.vue'
import Penjualan from './Penjualan.vue'
import Data from './Data.vue'
import Perhatian from './Perhatian.vue'
import PerhatianUsaha from './PerhatianUsaha.vue'
import Analisis from './Analisis.vue'
import SistemLog from './SistemLog.vue'
import AbsensiGaji from './AbsensiGaji.vue'
import LaporanDaftar from './LaporanDaftar.vue'
import JadwalKerja from './JadwalKerja.vue'
import Pelanggan from './Pelanggan.vue'
import Produk from './Produk.vue'
import Stok from './Stok.vue'
import Login from './Login.vue'
import PulihSandi from './PulihSandi.vue'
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
import { TEMA } from '@/lib/tabelData'
import { halamanDariSlug, lokasi, pindah, slugDariPath, urlPanel } from '@/lib/rute'

interface Saya {
  email: string
  role: 'owner' | 'manajer' | 'superadmin'
  tenant: { nama: string } | null
  usaha?: { id: string; nama: string }[]
  impersonated_by: string | null
}

// null = belum tahu; tanpa sesi → tampilkan login.
const saya = ref<Saya | null | false>(null)
// Halaman dan layar masuk ada di URL (`/panel/<halaman>`, `/masuk`) sehingga tautan, muat ulang, dan tombol Kembali berfungsi.
const peran = computed(() => (saya.value ? saya.value.role : 'owner'))
const halaman = computed<Halaman>(() => halamanDariSlug(slugDariPath(lokasi().path), peran.value) as Halaman)
const bukaLogin = computed(() => lokasi().path === '/masuk')
const ke = (h: Halaman, ganti = false) => pindah(urlPanel(h, peran.value), {}, ganti)
const { desktop } = useLayout()

const muatSaya = () =>
  api<Saya>('/auth/saya').then(
    (s) => {
      saya.value = s
      // Setelah masuk (atau membuka alamat awal) arahkan ke halaman panel; alamat panel yang valid dibiarkan.
      if (!lokasi().path.startsWith('/panel/')) pindah(urlPanel('utama', s.role), {}, true)
    },
    () => (saya.value = false),
  )

async function berhenti() {
  saya.value = await api<Saya>('/admin/impersonate/berhenti', { method: 'POST' }).catch(() => false)
}


// Panel ditutup saat sesi berakhir; kalau tidak, ia terbawa ke akun berikutnya yang masuk di peramban yang sama.
watch(saya, (s) => {
  if (s === false && lokasi().path.startsWith('/panel/')) pindah('/', {}, true)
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
      @pilih="ke($event)"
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
      <GantiSandi v-if="halaman === 'sandi' && !saya.impersonated_by" @tutup="ke('utama')" @keluar="saya = false" />
      <Panduan v-else-if="halaman === 'panduan'" :role="saya.role === 'superadmin' ? 'superadmin' : 'owner'" :impersonasi="!!saya.impersonated_by" @tutup="ke('utama')" />
      <template v-else-if="saya.role !== 'superadmin'">
        <Penjualan v-if="halaman === 'penjualan'" @keluar="saya = false" />
        <Kas v-else-if="halaman === 'kas'" @keluar="saya = false" />
        <Stok v-else-if="halaman === 'stok'" @keluar="saya = false" />
        <Produk v-else-if="halaman === 'produk'" @keluar="saya = false" />
        <Data v-else-if="halaman === 'data'" @keluar="saya = false" />
        <Data v-else-if="TEMA[halaman]" :key="halaman" :judul="TEMA[halaman]?.judul" :deskripsi="TEMA[halaman]?.deskripsi" :tabel-pilihan="TEMA[halaman]?.tabel" @keluar="saya = false" />
        <LaporanDaftar v-else-if="['pesanan-pembelian', 'promo', 'member', 'pinjaman-aset'].includes(halaman)" :key="halaman" :jenis="halaman" @keluar="saya = false" />
        <AbsensiGaji v-else-if="halaman === 'absensi'" @keluar="saya = false" />
        <JadwalKerja v-else-if="halaman === 'jadwal-kerja'" @keluar="saya = false" />
        <Pelanggan v-else-if="halaman === 'pelanggan'" @keluar="saya = false" />
        <LaporanKeuangan v-else-if="halaman === 'parkir'" key="parkir" tab-awal="parkir" @keluar="saya = false" />
        <LaporanKeuangan v-else-if="halaman === 'rental'" key="rental" tab-awal="rental" @keluar="saya = false" />
        <LaporanKeuangan v-else-if="halaman === 'loker'" key="loker" tab-awal="loker" @keluar="saya = false" />
        <LaporanKeuangan v-else-if="halaman === 'fnb'" key="fnb" tab-awal="fnb" @keluar="saya = false" />
        <Akuntansi v-else-if="halaman === 'akuntansi'" @keluar="saya = false" />
        <LaporanKeuangan v-else-if="halaman === 'keuangan'" @keluar="saya = false" />
        <PerhatianUsaha v-else-if="halaman === 'perhatian-usaha'" @keluar="saya = false" />
        <Analisis v-else-if="halaman === 'analisis'" @keluar="saya = false" />
        <Kantor v-else-if="halaman === 'kantor'" @keluar="saya = false" />
        <Pengguna v-else-if="halaman === 'pengguna' && saya.role === 'owner' && !saya.impersonated_by" :saya="saya.email" :usaha="saya.usaha ?? []" @keluar="saya = false" />
        <PengaturanUsaha
          v-else-if="halaman === 'pengaturan' && saya.role === 'owner' && !saya.impersonated_by"
          :usaha="saya.usaha ?? []"
          @keluar="saya = false"
          @tersimpan="saya.tenant && (saya.tenant.nama = $event)"
        />
        <PengaturanAplikasi v-else-if="halaman === 'aplikasi'" :email="saya.email" :role="saya.role" :tenant="saya.tenant?.nama ?? null" :impersonasi="!!saya.impersonated_by" @sandi="ke('sandi')" />
        <Dasbor v-else @keluar="saya = false" />
      </template>
      <SystemSettings v-else-if="halaman === 'sistem'" @keluar="saya = false" />
      <SistemLog v-else-if="halaman === 'sistem-log'" @keluar="saya = false" />
      <AdminPengguna v-else-if="halaman === 'admin-pengguna'" @keluar="saya = false" />
      <DasborAdmin v-else-if="halaman === 'dasbor-admin'" @keluar="saya = false" />
      <PerangkatSinkron v-else-if="halaman === 'perangkat'" @keluar="saya = false" />
      <RiwayatSinkron v-else-if="halaman === 'riwayat-sinkron'" @keluar="saya = false" />
      <MonitorSinkron v-else-if="halaman === 'monitor-sinkron'" @keluar="saya = false" />
      <Perhatian v-else-if="halaman === 'perhatian'" @keluar="saya = false" />
      <AdminPembaruan v-else-if="halaman === 'pembaruan'" @keluar="saya = false" />
      <Admin v-else :bagian="halaman === 'audit' || halaman === 'landing' ? halaman : 'utama'" @keluar="saya = false" @lihat="muatSaya" />
    </Panel>
  </template>
  <template v-else-if="saya === false">
    <PulihSandi v-if="lokasi().path === '/lupa-sandi'" mode="lupa" @kembali="pindah('/masuk')" />
    <PulihSandi v-else-if="lokasi().path === '/atur-ulang'" mode="atur" @kembali="pindah('/masuk')" />
    <Login v-else-if="bukaLogin" @masuk="muatSaya" @kembali="pindah('/')" @lupa="pindah('/lupa-sandi')" />
    <Landing v-else @masuk="pindah('/masuk')" />
  </template>
</template>
