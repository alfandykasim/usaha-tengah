<script setup lang="ts">
import { Button, SelectDropdown } from '@idds/vue'
import { computed, onMounted, ref } from 'vue'
import Bidang from './Bidang.vue'
import BilahAlat, { type ChipFilter } from './components/BilahAlat.vue'
import { api } from '@/lib/api'
import { filterAwal, type Filter } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string; tenant_id?: string; tenant?: string; aktif?: boolean }
const props = defineProps<{ tanpaTanggal?: boolean; chip?: ChipFilter[]; muat?: () => unknown }>()
const emit = defineEmits<{ kantor: [Kantor[]]; hapus: [kunci: string]; bersihkan: [] }>()
const f = defineModel<Filter>({ required: true })
const kantor = ref<Kantor[]>([])
const iso = (d: Date) => new Date(d.getTime() - d.getTimezoneOffset() * 60000).toISOString().slice(0, 10)
// Pintasan periode: pemilik usaha kecil berpikir "hari ini / minggu ini / bulan ini", bukan tanggal.
const PERIODE = [
  { label: 'Hari ini', dari: () => new Date() },
  { label: '7 hari', dari: () => new Date(Date.now() - 6 * 864e5) },
  { label: 'Bulan ini', dari: () => new Date(new Date().getFullYear(), new Date().getMonth(), 1) },
]
const pilih = (target: Filter, p: (typeof PERIODE)[number]) => ({ ...target, dari: iso(p.dari()), sampai: iso(new Date()) })
const aktif = (target: Filter, p: (typeof PERIODE)[number]) => target.dari === iso(p.dari()) && target.sampai === iso(new Date())

// Filter dibuka di drawer dan baru berlaku setelah Terapkan; draf dibuang bila drawer ditutup tanpa Terapkan.
const draf = ref<Filter>({ ...f.value })
const buka = () => (draf.value = { ...f.value })
const terapkan = () => (f.value = { ...f.value, ...draf.value })
function bersihkan() {
  f.value = filterAwal()
  emit('bersihkan')
}
function hapus(kunci: string) {
  if (kunci === 'periode') f.value = { ...f.value, dari: filterAwal().dari, sampai: filterAwal().sampai }
  else if (kunci === 'kantor') f.value = { ...f.value, kantorId: '' }
  else if (kunci === 'usaha') f.value = { ...f.value, tenantId: '', kantorId: '' }
  else emit('hapus', kunci)
}

const tanggal = (s: string) => new Date(`${s}T00:00`).toLocaleDateString('id-ID', { day: 'numeric', month: 'short', year: 'numeric' })
const labelPeriode = computed(() => {
  const cepat = PERIODE.find((p) => aktif(f.value, p))
  if (cepat) return cepat.label
  return f.value.dari === f.value.sampai ? tanggal(f.value.dari) : `${tanggal(f.value.dari)} – ${tanggal(f.value.sampai)}`
})
// Satu akun bisa memegang beberapa usaha: pilihan Usaha hanya muncul bila ada lebih dari satu.
// Daftar usaha dari `/usaha` (termasuk usaha yang belum punya kantor); bila gagal, diturunkan dari daftar kantor.
const usahaServer = ref<{ id: string; nama: string; kantor?: number }[]>([])
const usaha = computed<[string, string][]>(() =>
  usahaServer.value.length
    ? usahaServer.value.map((u) => [u.id, u.kantor === 0 ? `${u.nama} (belum ada kantor)` : u.nama])
    : [...new Map(kantor.value.filter((k) => k.tenant_id).map((k) => [k.tenant_id as string, k.tenant ?? ''])).entries()],
)
// Kantor nonaktif (tidak lagi disinkron) tetap bisa dipilih karena datanya masih ada, tapi ditandai.
const nonaktif = (k: Kantor) => (k.aktif === false ? ' (nonaktif)' : '')
const namaKantor = (k: Kantor) => `${usaha.value.length > 1 && k.tenant ? `${k.nama} (${k.tenant})` : k.nama}${nonaktif(k)}`
// Satu dropdown untuk semua tingkat: gabungan, semua kantor satu usaha (`t:<id>`), atau satu kantor (`k:<id>`).
const pilihanLingkup = computed(() => {
  const opsi: { value: string; label: string }[] = []
  const banyakUsaha = usaha.value.length > 1
  opsi.push({ value: '', label: banyakUsaha ? 'Semua usaha dan kantor (gabungan)' : 'Semua kantor (gabungan)' })
  if (!usaha.value.length) return [...opsi, ...kantor.value.map((k) => ({ value: `k:${k.kantor_id}`, label: `${k.nama}${nonaktif(k)}` }))]
  for (const [id, nama] of usaha.value) {
    const milik = kantor.value.filter((k) => k.tenant_id === id)
    if (banyakUsaha) opsi.push({ value: `t:${id}`, label: milik.length ? `${nama} (semua kantor)` : nama })
    opsi.push(...milik.map((k) => ({ value: `k:${k.kantor_id}`, label: `${banyakUsaha ? `${nama} › ${k.nama}` : k.nama}${nonaktif(k)}` })))
  }
  return opsi
})
const lingkup = (t: Filter) => (t.kantorId ? `k:${t.kantorId}` : t.tenantId ? `t:${t.tenantId}` : '')
const ubahLingkup = (nilai: string | null) => {
  const v = nilai ?? ''
  draf.value = { ...draf.value, tenantId: v.startsWith('t:') ? v.slice(2) : '', kantorId: v.startsWith('k:') ? v.slice(2) : '' }
}
const labelKantor = computed(() => {
  const k = kantor.value.find((x) => x.kantor_id === f.value.kantorId)
  const u = usaha.value.find(([id]) => id === f.value.tenantId)?.[1]
  return k ? namaKantor(k) : u ? `Semua kantor (${u})` : usaha.value.length > 1 ? 'Semua usaha' : 'Semua kantor'
})

const chipLaporan = computed<ChipFilter[]>(() => {
  const awal = filterAwal()
  const daftar: ChipFilter[] = []
  if (!props.tanpaTanggal) daftar.push({ kunci: 'periode', label: `Periode: ${labelPeriode.value}`, tetap: f.value.dari === awal.dari && f.value.sampai === awal.sampai })
  if (f.value.tenantId) daftar.push({ kunci: 'usaha', label: `Usaha: ${usaha.value.find(([id]) => id === f.value.tenantId)?.[1] ?? '—'}` })
  if (f.value.kantorId) daftar.push({ kunci: 'kantor', label: `Kantor: ${labelKantor.value}` })
  return [...daftar, ...(props.chip ?? [])]
})

onMounted(async () => {
  const daftar = await api<Kantor[]>('/kantor').catch(() => [])
  kantor.value = Array.isArray(daftar) ? daftar : []
  const u = await api<{ id: string; nama: string; kantor?: number }[]>('/usaha').catch(() => [])
  usahaServer.value = Array.isArray(u) ? u.filter((x) => x?.id && x?.nama) : []
  emit('kantor', kantor.value)
})
</script>

<template>
  <BilahAlat :chip="chipLaporan" :muat="muat" @buka="buka" @terapkan="terapkan" @bersihkan="bersihkan" @hapus="hapus">
    <template v-if="$slots.cari" #cari><slot name="cari" /></template>
    <template v-if="!tanpaTanggal">
      <div class="grid grid-cols-3 gap-1 rounded-lg bg-muted p-1" role="group" aria-label="Periode cepat">
        <Button
          v-for="p in PERIODE"
          :key="p.label"
          type="button"
          :hierarchy="aktif(draf, p) ? 'primary' : 'tertiary'"
          :aria-pressed="aktif(draf, p)"
          @click="draf = pilih(draf, p)"
        >{{ p.label }}</Button>
      </div>
      <div class="grid grid-cols-2 gap-3">
        <Bidang label="Dari"><input v-model="draf.dari" type="date" aria-label="Dari" class="isian" /></Bidang>
        <Bidang label="Sampai"><input v-model="draf.sampai" type="date" aria-label="Sampai" class="isian" /></Bidang>
      </div>
    </template>
    <Bidang v-if="pilihanLingkup.length > 2" label="Usaha dan kantor">
      <SelectDropdown :model-value="lingkup(draf)" :options="pilihanLingkup" searchable mandatory-selected placeholder="Pilih usaha atau kantor" aria-label="Kantor" @update:model-value="ubahLingkup" />
    </Bidang>
    <slot />
  </BilahAlat>
</template>
