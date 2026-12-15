<script setup lang="ts">
import { pesanInline } from '@/lib/toast'
import TabelRekaman from './components/TabelRekaman.vue'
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
const kolom = [
  { label: 'Tenant', value: (p: Perangkat) => p.tenant },
  { label: 'Kantor', value: (p: Perangkat) => p.kantor },
  { label: 'Mesin', value: (p: Perangkat) => p.mesin },
  { label: 'Terhubung', value: (p: Perangkat) => waktu(p.terhubung_pada) },
  { label: 'Sinkron terakhir', value: (p: Perangkat) => waktu(p.terakhir_pada) },
]
const waktu = (iso: string) => new Date(iso).toLocaleString('id-ID')

async function lepas(p: Perangkat) {
  pesan.value = ''
  try {
    await api(`/admin/tenant/${p.tenant_id}/sinkron/kantor/${p.kantor_id}/ikatan`, { method: 'DELETE' })
    lepasId.value = ''
    await muat()
  } catch (e) {
    pesan.value = pesanInline(e)
  }
}
</script>

<template>
  <HalamanPanel judul="Perangkat sinkron" deskripsi="Database desktop yang terikat ke tiap kantor. Lepas ikatan bila komputer diganti atau rusak.">
    <Alert v-if="galat || pesan" role="alert" variant="critical" :message="galat || pesan" />
    <KartuData :memuat="!data && !galat" :kosong="!!data && !data.length" pesan-kosong="Belum ada desktop yang tersambung.">
      <TabelRekaman data-testid="perangkat" resource="perangkat-sinkron" label="perangkat sinkron" judul="Daftar perangkat" :rows="data ?? []" :row-key="(p) => p.kantor_id" :columns="kolom">
        <template #aksi="{ row: p }">
          <Button v-if="lepasId !== p.kantor_id" hierarchy="secondary" size="sm" @click="lepasId = p.kantor_id">Lepas ikatan</Button>
          <template v-else>
            <p class="text-sm">Desktop ini berhenti mengirim; database lain bisa menyambung.</p>
            <Button hierarchy="secondary" size="sm" @click="lepasId = ''">Batal</Button>
            <Button size="sm" @click="lepas(p)">Lepas ikatan</Button>
          </template>
        </template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
