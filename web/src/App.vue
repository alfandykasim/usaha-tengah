<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import Admin from './Admin.vue'
import GantiSandi from './GantiSandi.vue'
import Landing from './Landing.vue'
import Laporan from './Laporan.vue'
import Login from './Login.vue'
import Panduan from './Panduan.vue'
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
const gantiSandi = ref(false)
const bukaLogin = ref(false) // landing → form login
const panduan = ref(false)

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
  if (!s) gantiSandi.value = panduan.value = false
})

onMounted(muatSaya)
</script>

<template>
  <template v-if="saya">
    <div
      v-if="saya.impersonated_by"
      role="status"
      data-testid="spanduk"
      class="flex items-center justify-between gap-3 bg-amber-100 px-4 py-2 text-sm text-amber-900"
    >
      <span>Anda melihat sebagai {{ saya.email }}<template v-if="saya.tenant"> ({{ saya.tenant.nama }})</template></span>
      <Button size="sm" variant="outline" @click="berhenti">Berhenti</Button>
    </div>
    <div class="flex justify-end gap-2 px-4 pt-2">
      <Button size="sm" variant="outline" data-testid="buka-panduan" @click="panduan = !panduan">Panduan</Button>
      <Button v-if="!saya.impersonated_by" size="sm" variant="outline" data-testid="buka-ganti-sandi" @click="gantiSandi = !gantiSandi">Ganti kata sandi</Button>
    </div>
    <GantiSandi v-if="gantiSandi && !saya.impersonated_by" @tutup="gantiSandi = false" @keluar="saya = false" />
    <Panduan v-if="panduan" :role="saya.role" :impersonasi="!!saya.impersonated_by" @tutup="panduan = false" />
    <Laporan v-else-if="saya.role === 'owner'" @keluar="saya = false" />
    <Admin v-else @keluar="saya = false" @lihat="muatSaya" />
  </template>
  <template v-else-if="saya === false">
    <Login v-if="bukaLogin" @masuk="muatSaya" />
    <Landing v-else @masuk="bukaLogin = true" />
  </template>
</template>
