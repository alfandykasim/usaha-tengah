<script setup lang="ts" generic="Row">
import { computed, ref, watch } from 'vue'
import { PER_HALAMAN } from '@/lib/paginasi'
import { Columns3, Eye } from '@lucide/vue'
import TombolAksi from './TombolAksi.vue'
import { Button } from '@idds/vue'
import Lembar from '../Lembar.vue'
import Paginasi from './Paginasi.vue'
import TampilanData from './TampilanData.vue'

const props = withDefaults(
  defineProps<{
    resource: string
    label: string
    rows: Row[]
    columns: { label: string; value: (row: Row) => string | number | null | undefined }[]
    rowKey?: (row: Row) => string
    perHalaman?: number
    judul?: string
    /** Jumlah seluruh data bila `rows` hanya satu halaman dari server. */
    total?: number
    aksiLabel?: string
  }>(),
  { perHalaman: PER_HALAMAN, aksiLabel: 'Aksi' },
)
// Paginasi seragam: daftar lebih dari `perHalaman` baris dipecah; kembali ke halaman 1 bila data berganti.
// Pemilih kolom (hanya bila kolom > 5): pilihan disimpan per resource di peramban; bawaan semua kolom tampil.
const UTAMA = 5
const kunciKolom = () => `usahaku.kolom.${props.resource}`
const dipilih = ref<string[] | null>(null)
try {
  const simpan = JSON.parse(localStorage.getItem(kunciKolom()) ?? 'null')
  if (Array.isArray(simpan)) dipilih.value = simpan.filter((x) => typeof x === 'string')
} catch {
  // Tanpa penyimpanan, semua kolom tampil.
}
const bisaPilih = computed(() => props.columns.length > UTAMA)
const tampilKolom = computed(() => (bisaPilih.value && dipilih.value ? props.columns.filter((c) => dipilih.value?.includes(c.label)) : props.columns))
function atur(labels: string[]) {
  dipilih.value = labels
  try {
    localStorage.setItem(kunciKolom(), JSON.stringify(labels))
  } catch {
    // Pilihan tetap berlaku selama halaman terbuka.
  }
}
const adaKolom = (label: string) => !dipilih.value || dipilih.value.includes(label)
const ganti = (label: string) => atur(props.columns.map((c) => c.label).filter((l) => (l === label ? !adaKolom(label) : adaKolom(l))))
const panelKolom = ref(false)
const detail = ref<Row | null>(null)
const halaman = ref(1)
watch(() => props.rows, () => (halaman.value = 1))
const tampil = computed(() => props.rows.slice((halaman.value - 1) * props.perHalaman, halaman.value * props.perHalaman))
</script>

<template>
  <div class="min-w-0">
  <TampilanData :resource="resource" :label="label" :judul="judul" :jumlah="judul ? (total ?? rows.length) : undefined">
    <template v-if="bisaPilih" #alat>
      <Button size="sm" hierarchy="secondary" :prefix-icon="Columns3" data-testid="pilih-kolom" @click="panelKolom = true">Kolom</Button>
    </template>
    <template #default="{ mode, desktop }">
    <div v-if="mode === 'daftar'" class="kartu overflow-x-auto" tabindex="0" role="region" :aria-label="label">
      <table class="tabel">
        <thead><tr><th v-for="column in tampilKolom" :key="column.label" scope="col">{{ column.label }}</th><th scope="col" class="aksi-timpa"><span class="sr-only">{{ aksiLabel }}</span></th></tr></thead>
        <tbody>
          <tr v-for="(row, index) in tampil" :key="rowKey?.(row) ?? index">
            <td v-for="column in tampilKolom" :key="column.label">
              <slot name="field" :row="row" :column="column.label" :value="column.value(row)">{{ column.value(row) ?? '—' }}</slot>
            </td>
            <td class="aksi-timpa"><div class="action-group"><TombolAksi :ikon="Eye" label="Detail" data-testid="detail-baris" @click="detail = row" /><slot name="aksi" :row="row" /></div></td>
          </tr>
        </tbody>
      </table>
    </div>
    <ul v-else class="grid gap-3" :class="desktop ? 'grid-cols-[repeat(auto-fit,minmax(min(100%,19rem),1fr))]' : 'grid-cols-1'">
      <li v-for="(row, index) in tampil" :key="rowKey?.(row) ?? index" class="kartu min-w-0 p-5">
        <dl class="grid gap-2 text-sm wrap-anywhere">
          <div v-for="column in tampilKolom" :key="column.label" class="flex flex-wrap justify-between gap-x-2">
            <dt class="text-muted-foreground">{{ column.label }}</dt>
            <dd><slot name="field" :row="row" :column="column.label" :value="column.value(row)">{{ column.value(row) ?? '—' }}</slot></dd>
          </div>
        </dl>
        <div class="action-group border-t pt-3"><TombolAksi :ikon="Eye" label="Detail" data-testid="detail-baris" @click="detail = row" /><slot name="aksi" :row="row" /></div>
      </li>
    </ul>
    <p v-if="!tampilKolom.length" class="text-sm text-muted-foreground">Tidak ada kolom yang dipilih. Tekan Kolom untuk memilih.</p>
    <Paginasi v-model="halaman" :total="rows.length" :per-halaman="perHalaman" />
    </template>
  </TampilanData>
  <Lembar v-if="detail" :judul="`Detail ${label}`" cadangan="[data-testid=detail-baris]" @tutup="detail = null">
    <dl class="grid gap-3 text-sm wrap-anywhere" data-testid="isi-detail">
      <div v-for="c in columns" :key="c.label" class="grid gap-0.5 border-b pb-2">
        <dt class="text-muted-foreground">{{ c.label }}</dt>
        <dd><slot name="field" :row="detail" :column="c.label" :value="c.value(detail)">{{ c.value(detail) ?? '—' }}</slot></dd>
      </div>
    </dl>
    <template #aksi><Button type="button" @click="detail = null">Tutup</Button></template>
  </Lembar>
  <Lembar v-if="panelKolom" judul="Pilih kolom" cadangan="[data-testid=pilih-kolom]" @tutup="panelKolom = false">
    <div class="flex flex-col gap-2" data-testid="daftar-kolom">
      <label v-for="c in columns" :key="c.label" class="flex min-h-11 items-center gap-3 text-sm"><input type="checkbox" :checked="adaKolom(c.label)" @change="ganti(c.label)" /> {{ c.label }}</label>
    </div>
    <template #aksi>
      <Button type="button" hierarchy="secondary" @click="atur(columns.slice(0, UTAMA).map((c) => c.label))">{{ UTAMA }} kolom utama</Button>
      <Button type="button" hierarchy="secondary" @click="atur(columns.map((c) => c.label))">Pilih semua</Button>
      <Button type="button" hierarchy="secondary" @click="atur([])">Kosongkan semua</Button>
      <Button type="button" @click="panelKolom = false">Selesai</Button>
    </template>
  </Lembar>
  </div>
</template>
