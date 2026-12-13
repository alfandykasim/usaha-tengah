<script setup lang="ts">
import { Button } from '@idds/vue'
import { SlidersHorizontal } from '@lucide/vue'
import { computed, onMounted, ref, useId, watch } from 'vue'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import { api } from '@/lib/api'
import { useLayout } from '@/lib/layout'
import type { Filter } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string; tenant_id?: string; tenant?: string }
defineProps<{ tanpaTanggal?: boolean }>()
const emit = defineEmits<{ kantor: [Kantor[]] }>()
const f = defineModel<Filter>({ required: true })
const kantor = ref<Kantor[]>([])
const { desktop } = useLayout()
const idDesktop = useId()
const iso = (d: Date) => new Date(d.getTime() - d.getTimezoneOffset() * 60000).toISOString().slice(0, 10)
// Pintasan periode: pemilik usaha kecil berpikir "hari ini / minggu ini / bulan ini", bukan tanggal.
const PERIODE = [
  { label: 'Hari ini', dari: () => new Date() },
  { label: '7 hari', dari: () => new Date(Date.now() - 6 * 864e5) },
  { label: 'Bulan ini', dari: () => new Date(new Date().getFullYear(), new Date().getMonth(), 1) },
]
const pilih = (target: Filter, p: (typeof PERIODE)[number]) => ({ ...target, dari: iso(p.dari()), sampai: iso(new Date()) })
const aktif = (target: Filter, p: (typeof PERIODE)[number]) => target.dari === iso(p.dari()) && target.sampai === iso(new Date())

// Mobile: filter dibuka di panel terpisah dan baru berlaku setelah Terapkan.
// Draf dibuang bila panel ditutup (Batal, Escape) atau layout beralih ke desktop; filter yang sudah diterapkan tetap.
const bukaFilter = ref(false)
const draf = ref<Filter>({ ...f.value })
function buka() {
  draf.value = { ...f.value }
  bukaFilter.value = true
}
function terapkan() {
  f.value = { ...draf.value }
  bukaFilter.value = false
}
watch(desktop, (d) => {
  if (d) bukaFilter.value = false
})

const tanggal = (s: string) => new Date(`${s}T00:00`).toLocaleDateString('id-ID', { day: 'numeric', month: 'short', year: 'numeric' })
const labelPeriode = computed(() => {
  const cepat = PERIODE.find((p) => aktif(f.value, p))
  if (cepat) return cepat.label
  return f.value.dari === f.value.sampai ? tanggal(f.value.dari) : `${tanggal(f.value.dari)} – ${tanggal(f.value.sampai)}`
})
// Satu akun bisa memegang beberapa usaha: pilihan Usaha hanya muncul bila ada lebih dari satu.
const usaha = computed(() => [...new Map(kantor.value.filter((k) => k.tenant_id).map((k) => [k.tenant_id, k.tenant ?? ''])).entries()])
const kantorDari = (tenantId: string) => kantor.value.filter((k) => !tenantId || k.tenant_id === tenantId)
const namaKantor = (k: Kantor) => (usaha.value.length > 1 && k.tenant ? `${k.nama} (${k.tenant})` : k.nama)
// Ganti usaha: kantor yang bukan milik usaha itu dilepas supaya laporan tidak kosong secara tak terduga.
const ubahUsaha = (target: Filter) => {
  if (target.kantorId && !kantorDari(target.tenantId).some((k) => k.kantor_id === target.kantorId)) target.kantorId = ''
}
const labelKantor = computed(() => {
  const k = kantor.value.find((x) => x.kantor_id === f.value.kantorId)
  const u = usaha.value.find(([id]) => id === f.value.tenantId)?.[1]
  return k ? namaKantor(k) : u ? `Semua kantor (${u})` : usaha.value.length > 1 ? 'Semua usaha' : 'Semua kantor'
})

onMounted(async () => {
  const daftar = await api<Kantor[]>('/kantor').catch(() => [])
  kantor.value = Array.isArray(daftar) ? daftar : []
  emit('kantor', kantor.value)
})
</script>

<template>
  <div v-if="desktop" :id="idDesktop" class="kartu flex flex-wrap items-end gap-4 p-4">
    <template v-if="!tanpaTanggal">
      <div class="flex flex-wrap gap-1 self-end rounded-lg bg-muted p-1" role="group" aria-label="Periode cepat">
        <Button
          v-for="p in PERIODE"
          :key="p.label"
          size="sm"
          :hierarchy="aktif(f, p) ? 'primary' : 'tertiary'"
          :aria-pressed="aktif(f, p)"
          @click="f = pilih(f, p)"
        >{{ p.label }}</Button>
      </div>
      <Bidang label="Dari"><input v-model="f.dari" type="date" aria-label="Dari" class="isian !w-auto" /></Bidang>
      <Bidang label="Sampai"><input v-model="f.sampai" type="date" aria-label="Sampai" class="isian !w-auto" /></Bidang>
    </template>
    <Bidang v-if="usaha.length > 1" label="Usaha">
      <select v-model="f.tenantId" aria-label="Usaha" class="isian !w-auto" @change="ubahUsaha(f)">
        <option value="">Semua usaha (gabungan)</option>
        <option v-for="[id, nama] in usaha" :key="id" :value="id">{{ nama }}</option>
      </select>
    </Bidang>
    <Bidang label="Kantor">
      <select v-model="f.kantorId" aria-label="Kantor" class="isian !w-auto">
        <option value="">Semua kantor (gabungan)</option>
        <option v-for="k in kantorDari(f.tenantId)" :key="k.kantor_id" :value="k.kantor_id">{{ namaKantor(k) }}</option>
      </select>
    </Bidang>
  </div>

  <div v-else class="kartu flex w-full items-center gap-3 p-3" data-testid="filter-ringkas">
    <dl class="min-w-0 flex-1 text-sm">
      <div v-if="!tanpaTanggal" class="flex gap-1"><dt class="text-muted-foreground">Periode:</dt><dd class="truncate font-medium">{{ labelPeriode }}</dd></div>
      <div class="flex gap-1"><dt class="text-muted-foreground">Kantor:</dt><dd class="truncate font-medium">{{ labelKantor }}</dd></div>
    </dl>
    <Button hierarchy="secondary" class="shrink-0" :prefix-icon="SlidersHorizontal" :aria-expanded="bukaFilter" data-testid="buka-filter" @click="buka">Filter</Button>
  </div>

  <Lembar v-if="!desktop && bukaFilter" judul="Filter laporan" :cadangan="`#${idDesktop} button, #${idDesktop} select, [data-testid=buka-filter]`" @tutup="bukaFilter = false">
    <form class="flex flex-col gap-4" @submit.prevent="terapkan">
      <template v-if="!tanpaTanggal">
        <div class="grid grid-cols-3 gap-1 rounded-lg bg-muted p-1" role="group" aria-label="Periode cepat">
          <Button
            v-for="p in PERIODE"
            :key="p.label"
            type="button"
            :hierarchy="aktif(draf, p) ? 'primary' : 'tertiary'"
            :aria-pressed="aktif(draf, p)"
            class="min-h-11"
            @click="draf = pilih(draf, p)"
          >{{ p.label }}</Button>
        </div>
        <div class="grid grid-cols-2 gap-3">
          <Bidang label="Dari"><input v-model="draf.dari" type="date" aria-label="Dari" class="isian min-h-11" /></Bidang>
          <Bidang label="Sampai"><input v-model="draf.sampai" type="date" aria-label="Sampai" class="isian min-h-11" /></Bidang>
        </div>
      </template>
      <Bidang v-if="usaha.length > 1" label="Usaha">
        <select v-model="draf.tenantId" aria-label="Usaha" class="isian min-h-11" @change="ubahUsaha(draf)">
          <option value="">Semua usaha (gabungan)</option>
          <option v-for="[id, nama] in usaha" :key="id" :value="id">{{ nama }}</option>
        </select>
      </Bidang>
      <Bidang label="Kantor">
        <select v-model="draf.kantorId" aria-label="Kantor" class="isian min-h-11">
          <option value="">Semua kantor (gabungan)</option>
          <option v-for="k in kantorDari(draf.tenantId)" :key="k.kantor_id" :value="k.kantor_id">{{ namaKantor(k) }}</option>
        </select>
      </Bidang>
    </form>
    <template #aksi>
      <Button type="button" hierarchy="secondary" @click="bukaFilter = false">Batal</Button>
      <Button type="button" data-testid="terapkan-filter" @click="terapkan">Terapkan</Button>
    </template>
  </Lembar>
</template>
