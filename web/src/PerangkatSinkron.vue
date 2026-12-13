<script setup lang="ts">
import { Alert, Button } from '@idds/vue'
import { ref } from 'vue'
import { api } from '@/lib/api'
import { useMuat } from '@/lib/muat'

interface Perangkat { tenant_id: string; tenant: string; kantor_id: string; kantor: string; mesin: string; terhubung_pada: string; terakhir_pada: string }
const emit = defineEmits<{ keluar: [] }>()
const { data, galat, muat } = useMuat<Perangkat[]>(() => '/admin/perangkat', [], () => emit('keluar'))
const lepasId = ref('')
const pesan = ref('')
const waktu = (iso: string) => new Date(iso).toLocaleString('id-ID')

async function lepas(p: Perangkat) {
  pesan.value = ''
  try {
    await api(`/admin/tenant/${p.tenant_id}/sinkron/kantor/${p.kantor_id}/ikatan`, { method: 'DELETE' })
    lepasId.value = ''
    await muat()
  } catch (e) {
    pesan.value = (e as Error).message
  }
}
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-5 px-4 py-6 lg:px-8">
    <header><h1 class="text-2xl font-bold">Perangkat sinkron</h1><p class="text-sm text-muted-foreground">Database desktop yang terikat ke tiap kantor. Lepas ikatan bila komputer diganti atau rusak.</p></header>
    <Alert v-if="galat || pesan" role="alert" variant="critical" :message="galat || pesan" />
    <p v-if="data && !data.length" class="kartu p-4 text-sm text-muted-foreground">Belum ada desktop yang tersambung.</p>
    <ul class="grid gap-3" data-testid="perangkat">
      <li v-for="p in data" :key="p.kantor_id" class="kartu flex flex-wrap items-center justify-between gap-3 p-4">
        <div class="min-w-0 wrap-anywhere">
          <p class="font-semibold">{{ p.tenant }} · {{ p.kantor }}</p>
          <p class="text-sm text-muted-foreground">{{ p.mesin }} · terhubung {{ waktu(p.terhubung_pada) }} · sinkron terakhir {{ waktu(p.terakhir_pada) }}</p>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <Button v-if="lepasId !== p.kantor_id" hierarchy="secondary" class="min-h-11" @click="lepasId = p.kantor_id">Lepas ikatan</Button>
          <template v-else>
            <p class="text-sm">Desktop ini berhenti mengirim; database lain bisa menyambung.</p>
            <Button hierarchy="secondary" class="min-h-11" @click="lepasId = ''">Batal</Button>
            <Button class="min-h-11" @click="lepas(p)">Lepas ikatan</Button>
          </template>
        </div>
      </li>
    </ul>
  </main>
</template>
