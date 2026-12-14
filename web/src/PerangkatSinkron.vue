<script setup lang="ts">
import DaftarRekaman from './components/DaftarRekaman.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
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
  <HalamanPanel judul="Perangkat sinkron" deskripsi="Database desktop yang terikat ke tiap kantor. Lepas ikatan bila komputer diganti atau rusak.">
    <Alert v-if="galat || pesan" role="alert" variant="critical" :message="galat || pesan" />
    <KartuData :memuat="!data && !galat" :kosong="!!data && !data.length" pesan-kosong="Belum ada desktop yang tersambung.">
      <DaftarRekaman data-testid="perangkat" resource="perangkat-sinkron" label="perangkat sinkron" judul="Daftar perangkat" :jumlah="data?.length ?? 0">
        <li v-for="p in data" :key="p.kantor_id" class="flex flex-wrap items-center justify-between gap-3">
          <div class="min-w-0 wrap-anywhere">
            <p class="font-semibold">{{ p.tenant }} · {{ p.kantor }}</p>
            <p class="text-sm text-muted-foreground">{{ p.mesin }} · terhubung {{ waktu(p.terhubung_pada) }} · sinkron terakhir {{ waktu(p.terakhir_pada) }}</p>
          </div>
          <div class="action-group">
            <Button v-if="lepasId !== p.kantor_id" hierarchy="secondary" @click="lepasId = p.kantor_id">Lepas ikatan</Button>
            <template v-else>
              <p class="text-sm">Desktop ini berhenti mengirim; database lain bisa menyambung.</p>
              <Button hierarchy="secondary" @click="lepasId = ''">Batal</Button>
              <Button @click="lepas(p)">Lepas ikatan</Button>
            </template>
          </div>
        </li>
      </DaftarRekaman>
    </KartuData>
  </HalamanPanel>
</template>
