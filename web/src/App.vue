<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import Admin from './Admin.vue'
import GantiSandi from './GantiSandi.vue'
import Landing from './Landing.vue'
import Laporan from './Laporan.vue'
import Login from './Login.vue'
import Panduan from './Panduan.vue'
import Panel, { type Halaman } from './Panel.vue'
import { Button } from '@/components/ui/button'
import { api } from '@/lib/api'

interface Saya {
  email: string
  role: 'owner' | 'superadmin'
  tenant: { nama: string } | null
  impersonated_by: string | null
}

// null = belum tahu; tanpa sesi → tampilkan login.
const saya = ref<Saya | null | false>(null)
const halaman = ref<Halaman>('utama')
const bukaLogin = ref(false) // landing → form login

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
      <div
        v-if="saya.impersonated_by"
        role="status"
        data-testid="spanduk"
        class="flex items-center justify-between gap-3 bg-amber-100 px-4 py-2 text-sm text-amber-900"
      >
        <span>Anda melihat sebagai {{ saya.email }}<template v-if="saya.tenant"> ({{ saya.tenant.nama }})</template></span>
        <Button size="sm" variant="outline" @click="berhenti">Berhenti</Button>
      </div>
      <GantiSandi v-if="halaman === 'sandi' && !saya.impersonated_by" @tutup="halaman = 'utama'" @keluar="saya = false" />
      <Panduan v-else-if="halaman === 'panduan'" :role="saya.role" :impersonasi="!!saya.impersonated_by" @tutup="halaman = 'utama'" />
      <Laporan v-else-if="saya.role === 'owner'" @keluar="saya = false" />
      <Admin v-else @keluar="saya = false" @lihat="muatSaya" />
    </Panel>
  </template>
  <template v-else-if="saya === false">
    <Login v-if="bukaLogin" @masuk="muatSaya" />
    <Landing v-else @masuk="bukaLogin = true" />
  </template>
</template>
