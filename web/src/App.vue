<script setup lang="ts">
import { onMounted, ref } from 'vue'
import Laporan from './Laporan.vue'
import Login from './Login.vue'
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

const muatSaya = () =>
  api<Saya>('/auth/saya').then(
    (s) => (saya.value = s),
    () => (saya.value = false),
  )

async function berhenti() {
  saya.value = await api<Saya>('/admin/impersonate/berhenti', { method: 'POST' }).catch(() => false)
}

async function keluar() {
  await api('/auth/logout', { method: 'POST' }).catch(() => {})
  saya.value = false
}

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
    <Laporan v-if="saya.role === 'owner'" @keluar="saya = false" />
    <main v-else class="mx-auto flex max-w-md flex-col gap-3 px-4 py-10">
      <h1 class="text-2xl font-semibold">Superadmin</h1>
      <p>Laporan tenant dibuka lewat impersonate (<code>POST /admin/impersonate</code>); antarmuka pemilihan tenant belum ada.</p>
      <Button variant="outline" @click="keluar">Keluar</Button>
    </main>
  </template>
  <Login v-else-if="saya === false" @masuk="muatSaya" />
</template>
