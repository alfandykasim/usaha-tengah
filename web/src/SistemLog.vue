<script setup lang="ts">
import { Badge, Button, SelectDropdown } from '@idds/vue'
import { Activity, AlertTriangle, Clock, Database, Download, HardDrive, RefreshCw, Trash2 } from '@lucide/vue'
import { computed, onMounted, onUnmounted, ref, shallowRef } from 'vue'
import Bidang from './Bidang.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import KartuStat from './components/KartuStat.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import TombolEkspor from './TombolEkspor.vue'
import { api } from '@/lib/api'
import { konfirmasi } from '@/lib/konfirmasi'
import { useMuat } from '@/lib/muat'
import { useParam } from '@/lib/rute'

// Pemantauan production tanpa terminal: status server, log, dan unduh cadangan database. Muat ulang tiap 30 detik.
interface Status {
  versi: string
  mulai: string
  uptime_detik: number
  memori_mb: number | null
  database: { versi: string; ukuran: string; koneksi: number; migrasi: number; galat_24_jam: number; peringatan_24_jam: number; baris: Record<string, number> }
}
interface Baris { id?: number; waktu: string; tingkat: string; sumber: string; pesan: string }

const emit = defineEmits<{ keluar: [] }>()
const tingkat = useParam('tingkat')
const cari = useParam('cari')
const sumber = useParam('log', 'tersimpan')
const status = useMuat<Status>(() => '/admin/sistem/status', [], () => emit('keluar'))
const q = () => new URLSearchParams(Object.entries({ tingkat: tingkat.value, cari: cari.value.trim() }).filter(([, v]) => v))
const log = useMuat<{ tersimpan: Baris[]; terbaru: Baris[] }>(() => `/admin/sistem/log?${q()}`, [tingkat, cari], () => emit('keluar'))
const muat = () => Promise.all([status.muat(), log.muat()])
let jam: ReturnType<typeof setInterval> | undefined
onMounted(() => (jam = setInterval(muat, 30_000)))
onUnmounted(() => clearInterval(jam))

const lama = (d: number) => (d < 3600 ? `${Math.floor(d / 60)} menit` : d < 86_400 ? `${Math.floor(d / 3600)} jam ${Math.floor((d % 3600) / 60)} menit` : `${Math.floor(d / 86_400)} hari ${Math.floor((d % 86_400) / 3600)} jam`)
const kartu = computed(() => {
  const s = status.data.value
  if (!s) return []
  return [
    { label: 'Versi server', nilai: s.versi, ikon: Activity, ket: `Menyala ${lama(s.uptime_detik)}` },
    { label: 'Memori server', nilai: s.memori_mb == null ? '—' : `${s.memori_mb} MB`, ikon: HardDrive, ket: `Sejak ${new Date(s.mulai).toLocaleString('id-ID')}` },
    { label: 'Database', nilai: s.database.ukuran, ikon: Database, ket: `PostgreSQL ${s.database.versi} · ${s.database.koneksi} koneksi · migrasi ${s.database.migrasi}` },
    { label: 'Galat 24 jam', nilai: String(s.database.galat_24_jam), ikon: AlertTriangle, ket: `${s.database.peringatan_24_jam} peringatan`, bahaya: s.database.galat_24_jam > 0 },
    { label: 'Data tersimpan', nilai: (s.database.baris.data_sinkron ?? 0).toLocaleString('id-ID'), ikon: Clock, ket: `baris sinkron · ${s.database.baris.tenant} tenant · ${s.database.baris.kantor} kantor · ${s.database.baris.pengguna} pengguna` },
  ]
})
const baris = computed(() => (sumber.value === 'terbaru' ? (log.data.value?.terbaru ?? []).filter((b) => (!tingkat.value || b.tingkat === tingkat.value) && (!cari.value.trim() || `${b.pesan} ${b.sumber}`.toLowerCase().includes(cari.value.trim().toLowerCase()))) : (log.data.value?.tersimpan ?? [])))
const kolom = [
  { label: 'Waktu', value: (b: Baris) => new Date(b.waktu).toLocaleString('id-ID') },
  { label: 'Tingkat', value: (b: Baris) => b.tingkat },
  { label: 'Sumber', value: (b: Baris) => b.sumber },
  { label: 'Pesan', value: (b: Baris) => b.pesan },
]
const opsiTingkat = [{ value: '', label: 'Semua tingkat' }, { value: 'ERROR', label: 'Galat (ERROR)' }, { value: 'WARN', label: 'Peringatan (WARN)' }, { value: 'INFO', label: 'Info (log terbaru saja)' }]
const warna = (t: string): 'error' | 'warning' | 'neutral' => (t === 'ERROR' ? 'error' : t === 'WARN' ? 'warning' : 'neutral')

// Pemulihan mengganti SELURUH data dengan isi cadangan (termasuk sesi login); konfirmasi ketik + dialog.
const berkas = shallowRef<File | null>(null)
const ketik = ref('')
const memulihkan = ref(false)
async function pulihkan() {
  const f = berkas.value
  if (!f || ketik.value !== 'PULIHKAN' || memulihkan.value) return
  if (!(await konfirmasi({ judul: 'Pulihkan database dari cadangan?', pesan: `Semua data sekarang diganti isi ${f.name}. Data yang masuk setelah cadangan dibuat akan hilang. Unduh cadangan terbaru dulu bila ragu.`, ok: 'Pulihkan sekarang', bahaya: true }))) return
  memulihkan.value = true
  try {
    await api('/admin/sistem/pulihkan', { method: 'POST', body: f, headers: { 'Content-Type': 'application/octet-stream', 'X-Konfirmasi': ketik.value }, sukses: 'Database dipulihkan dari cadangan. Masuk lagi bila diminta.' })
    ketik.value = ''
    berkas.value = null
  } catch {
    // Galat sudah tampil sebagai toast (api).
  } finally {
    memulihkan.value = false
  }
  await muat()
}

async function hapus() {
  if (!(await konfirmasi({ judul: 'Hapus semua log tersimpan?', pesan: 'Log galat dan peringatan di database dihapus. Tindakan ini dicatat di audit log.', ok: 'Hapus log', bahaya: true }))) return
  await api('/admin/sistem/log', { method: 'DELETE', sukses: 'Log tersimpan dihapus.' }).catch(() => {})
  await log.muat()
}
</script>

<template>
  <HalamanPanel judul="Sistem & log" deskripsi="Pantau server production tanpa terminal: status, galat, log, dan cadangan database. Diperbarui otomatis tiap 30 detik." :galat="status.galat.value || log.galat.value">
    <template #aksi>
      <Button hierarchy="secondary" :prefix-icon="RefreshCw" @click="muat">Muat ulang</Button>
    </template>
    <section v-if="kartu.length" class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-5" data-testid="status-sistem" aria-label="Status server">
      <KartuStat v-for="k in kartu" :key="k.label" :label="k.label" :nilai="k.nilai" :ikon="k.ikon" :keterangan="k.ket" :bahaya="k.bahaya" />
    </section>

    <section class="kartu flex flex-col gap-3 p-5" aria-labelledby="h-cadangan">
      <h2 id="h-cadangan" class="text-lg font-semibold">Cadangan database</h2>
      <p class="text-sm text-muted-foreground">Unduh salinan lengkap database (format <code>pg_dump</code>) dan simpan di tempat aman di luar server. Pulihkan lewat formulir di bawah. Setiap unduhan dan pemulihan dicatat di audit log.</p>
      <div><a href="/api/v1/admin/sistem/cadangan" download data-testid="unduh-cadangan" class="inline-flex min-h-11 items-center gap-2 rounded-lg bg-primary px-4 text-sm font-semibold text-primary-foreground hover:opacity-90"><Download :size="18" aria-hidden="true" />Unduh cadangan database</a></div>
      <form class="mt-2 flex flex-col gap-3 border-t pt-4" data-testid="pulihkan" @submit.prevent="pulihkan">
        <h3 class="font-semibold">Pulihkan dari cadangan</h3>
        <p class="text-sm text-muted-foreground">Unggah file <code>.dump</code> dari tombol di atas. <strong class="text-red-700">Seluruh data sekarang diganti</strong> isi cadangan dalam satu transaksi: bila file rusak, database tidak berubah. Pengguna mungkin perlu masuk lagi.</p>
        <Bidang label="File cadangan (.dump)">
          <input type="file" accept=".dump,application/octet-stream" required class="text-sm" data-testid="berkas-cadangan" @change="berkas = ($event.target as HTMLInputElement).files?.[0] ?? null" />
        </Bidang>
        <Bidang label="Ketik PULIHKAN untuk konfirmasi">
          <input v-model="ketik" autocomplete="off" required class="isian" data-testid="ketik-pulihkan" />
        </Bidang>
        <div><Button type="submit" class="bg-red-600 text-white hover:bg-red-600/90" :disabled="!berkas || ketik !== 'PULIHKAN' || memulihkan">{{ memulihkan ? 'Memulihkan…' : 'Pulihkan database' }}</Button></div>
      </form>
    </section>

    <section class="flex flex-col gap-3" aria-labelledby="h-log">
      <div class="flex flex-wrap items-end gap-3">
        <h2 id="h-log" class="mr-auto text-lg font-semibold">Log server</h2>
        <Bidang label="Tampilkan"><SelectDropdown v-model="sumber" :options="[{ value: 'tersimpan', label: 'Galat & peringatan (tersimpan 30 hari)' }, { value: 'terbaru', label: 'Log terbaru (sejak server menyala)' }]" mandatory-selected aria-label="Sumber log" /></Bidang>
        <Bidang label="Tingkat"><SelectDropdown v-model="tingkat" :options="opsiTingkat" mandatory-selected aria-label="Tingkat log" /></Bidang>
        <Bidang label="Cari"><input v-model.lazy="cari" type="search" placeholder="Cari pesan, lalu Enter" class="isian" /></Bidang>
        <TombolEkspor :nama="`log-${sumber}`" :kolom="kolom" :baris="baris" />
        <Button v-if="sumber === 'tersimpan'" hierarchy="secondary" :prefix-icon="Trash2" data-testid="hapus-log" @click="hapus">Hapus log</Button>
      </div>
      <KartuData :memuat="!log.data.value && !log.galat.value" :kosong="!!log.data.value && !baris.length" pesan-kosong="Tidak ada log. Server berjalan tanpa galat.">
        <TabelRekaman resource="sistem-log" label="log server" judul="Log server" :rows="baris" :row-key="(b) => `${b.id ?? ''}${b.waktu}${b.pesan}`" :columns="kolom">
          <template #field="{ column, value }">
            <Badge v-if="column === 'Tingkat'" :variant="warna(String(value))" size="sm">{{ value }}</Badge>
            <span v-else-if="column === 'Pesan'" class="font-mono text-xs break-all">{{ value }}</span>
            <template v-else>{{ value }}</template>
          </template>
        </TabelRekaman>
      </KartuData>
    </section>
  </HalamanPanel>
</template>
