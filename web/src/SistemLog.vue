<script setup lang="ts">
import { Badge, Button, SelectDropdown } from '@idds/vue'
import { Activity, AlertTriangle, Clock, Database, Download, FileText, Gauge, HardDrive, Pause, Play, RefreshCw, Server, Timer, Trash2, Upload, X } from '@lucide/vue'
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from 'vue'
import Bidang from './Bidang.vue'
import DetailLog, { type BarisLog } from './components/DetailLog.vue'
import GrafikGaris from './components/GrafikGaris.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import KartuStat from './components/KartuStat.vue'
import TabHalaman from './components/TabHalaman.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import TombolEkspor from './TombolEkspor.vue'
import { api } from '@/lib/api'
import { konfirmasi } from '@/lib/konfirmasi'
import { useMuat } from '@/lib/muat'
import { useParam } from '@/lib/rute'
import { usePaginasi } from '@/lib/paginasi'
import { toastGalat } from '@/lib/toast'
import Paginasi from './components/Paginasi.vue'

// Pemantauan production tanpa terminal: status, grafik langsung, log, database, dan cadangan. Status & log dimuat ulang tiap 30 detik.
interface Status {
  versi: string
  mulai: string
  uptime_detik: number
  memori_mb: number | null
  database: {
    versi: string
    ukuran: string
    koneksi: number
    koneksi_maks?: number
    kueri_lama?: number
    cache_hit?: number | null
    tabel_terbesar?: { nama: string; ukuran: string; baris: number }[]
    migrasi: number
    galat_24_jam: number
    peringatan_24_jam: number
    baris: Record<string, number>
  }
}
type Kunci = 'cpu' | 'memori' | 'disk' | 'koneksi_db'
interface Sampel { waktu: string; cpu: number | null; memori: number | null; disk: number | null; beban: number | null; proses_mb: number | null; koneksi_db: number | null }
interface Metrik {
  interval_detik: number
  seri: { kunci: Kunci; label: string; satuan: string; maks: number | null; aman: number | null; bahaya: number | null }[]
  info: { cpu_inti: number | null; memori_total_mb: number | null; disk_total_gb: number | null; disk_terpakai_gb: number | null; beban: number | null; os: string; arsitektur: string; region: string | null; mesin: string | null }
  sampel: Sampel[]
}

const TAB = [
  { id: 'ringkasan', label: 'Ringkasan', ikon: Activity },
  { id: 'grafik', label: 'Grafik', ikon: Gauge },
  { id: 'log', label: 'Log', ikon: FileText },
  { id: 'database', label: 'Database', ikon: Database },
  { id: 'cadangan', label: 'Cadangan', ikon: HardDrive },
] as const
const emit = defineEmits<{ keluar: [] }>()
const tab = useParam('tab', 'ringkasan', true)
const tingkat = useParam('tingkat')
const cari = useParam('cari')
const sumber = useParam('log', 'tersimpan')
const status = useMuat<Status>(() => '/admin/sistem/status', [], () => emit('keluar'))
const q = () => new URLSearchParams(Object.entries({ tingkat: tingkat.value, cari: cari.value.trim() }).filter(([, v]) => v))
const otomatis = useMuat<{ cadangan: { id: number; dibuat: string; ukuran: number }[]; simpan: number }>(() => '/admin/sistem/cadangan/otomatis', [], () => emit('keluar'))
const log = useMuat<{ tersimpan: BarisLog[]; terbaru: BarisLog[] }>(() => `/admin/sistem/log?${q()}`, [tingkat, cari], () => emit('keluar'))
const muat = () => Promise.all([status.muat(), log.muat()])
let jam: ReturnType<typeof setInterval> | undefined
onMounted(() => {
  jam = setInterval(muat, 30_000)
  // Info host (ringkasan) juga dari endpoint metrik; cukup sekali bila tab grafik tidak aktif.
  if (tab.value !== 'grafik') ambilMetrik()
})

const lama = (d: number) => (d < 3600 ? `${Math.floor(d / 60)} menit` : d < 86_400 ? `${Math.floor(d / 3600)} jam ${Math.floor((d % 3600) / 60)} menit` : `${Math.floor(d / 86_400)} hari ${Math.floor((d % 86_400) / 3600)} jam`)
const angka = (n: number | null | undefined) => (n == null ? '—' : n.toLocaleString('id-ID'))
const kartu = computed(() => {
  const s = status.data.value
  if (!s) return []
  return [
    { label: 'Versi server', nilai: s.versi, ikon: Activity, ket: `Menyala ${lama(s.uptime_detik)}` },
    { label: 'Memori server', nilai: s.memori_mb == null ? '—' : `${s.memori_mb} MB`, ikon: HardDrive, ket: `Sejak ${new Date(s.mulai).toLocaleString('id-ID')}` },
    { label: 'Database', nilai: s.database.ukuran, ikon: Database, ket: `PostgreSQL ${s.database.versi} · ${s.database.koneksi} koneksi · migrasi ${s.database.migrasi}` },
    { label: 'Galat 24 jam', nilai: String(s.database.galat_24_jam), ikon: AlertTriangle, ket: `${s.database.peringatan_24_jam} peringatan`, bahaya: s.database.galat_24_jam > 0 },
    { label: 'Data tersimpan', nilai: angka(s.database.baris.data_sinkron ?? 0), ikon: Clock, ket: `baris sinkron · ${s.database.baris.tenant} tenant · ${s.database.baris.kantor} kantor · ${s.database.baris.pengguna} pengguna` },
  ]
})
const kartuDb = computed(() => {
  const d = status.data.value?.database
  if (!d) return []
  return [
    { label: 'Ukuran database', nilai: d.ukuran, ikon: Database, ket: `PostgreSQL ${d.versi}` },
    { label: 'Koneksi', nilai: `${d.koneksi}${d.koneksi_maks ? ` / ${d.koneksi_maks}` : ''}`, ikon: Server, ket: 'aktif / maksimum', bahaya: !!d.koneksi_maks && d.koneksi / d.koneksi_maks >= 0.9 },
    { label: 'Cache hit', nilai: d.cache_hit == null ? '—' : `${d.cache_hit.toLocaleString('id-ID', { maximumFractionDigits: 1 })}%`, ikon: Gauge, ket: 'idealnya di atas 99%', bahaya: d.cache_hit != null && d.cache_hit < 90 },
    { label: 'Kueri lama', nilai: angka(d.kueri_lama ?? 0), ikon: Timer, ket: 'kueri aktif lebih dari 5 detik', bahaya: (d.kueri_lama ?? 0) > 0 },
    { label: 'Migrasi', nilai: String(d.migrasi), ikon: Activity, ket: 'migrasi terpasang' },
    { label: 'Galat 24 jam', nilai: String(d.galat_24_jam), ikon: AlertTriangle, ket: `${d.peringatan_24_jam} peringatan`, bahaya: d.galat_24_jam > 0 },
  ]
})
const kolomTabel = [
  { label: 'Tabel', value: (t: { nama: string }) => t.nama },
  { label: 'Ukuran', value: (t: { ukuran: string }) => t.ukuran },
  { label: 'Perkiraan baris', value: (t: { baris: number }) => angka(t.baris) },
]
const jumlahBaris = computed(() => Object.entries(status.data.value?.database.baris ?? {}).map(([nama, n]) => ({ nama, n })))

// --- Grafik langsung: Putar = minta sampel baru (`sejak` = sampel terakhir) tiap interval; Jeda = beku.
const metrik = shallowRef<Metrik | null>(null)
const sampel = shallowRef<Sampel[]>([])
const galatMetrik = ref('')
const putar = ref(true)
const jendela = ref('900')
let detak: ReturnType<typeof setTimeout> | undefined
async function ambilMetrik() {
  clearTimeout(detak)
  const akhir = sampel.value.at(-1)?.waktu
  try {
    const m = await api<Metrik>(`/admin/sistem/metrik${akhir ? `?sejak=${encodeURIComponent(akhir)}` : ''}`)
    metrik.value = m
    sampel.value = [...sampel.value, ...m.sampel.filter((s) => !akhir || s.waktu > akhir)].slice(-720)
    galatMetrik.value = ''
  } catch (e) {
    if ((e as { status?: number }).status === 401) return emit('keluar')
    galatMetrik.value = (e as Error).message
  }
  if (putar.value && tab.value === 'grafik') detak = setTimeout(ambilMetrik, (metrik.value?.interval_detik ?? 5) * 1000)
}
watch([tab, putar], () => (tab.value === 'grafik' && putar.value ? ambilMetrik() : clearTimeout(detak)), { immediate: true })
onUnmounted(() => {
  clearInterval(jam)
  clearTimeout(detak)
})
const tampil = computed(() => {
  const akhir = sampel.value.at(-1)
  if (!akhir) return []
  const batas = Date.parse(akhir.waktu) - Number(jendela.value) * 1000
  return sampel.value.filter((s) => Date.parse(s.waktu) >= batas)
})
const waktu = computed(() => tampil.value.map((s) => s.waktu))
const info = computed(() => metrik.value?.info)
const opsiJendela = [{ value: '300', label: '5 menit' }, { value: '900', label: '15 menit' }, { value: '3600', label: '1 jam' }]

// --- Log gaya Laravel: `[2026-12-17 10:00:00] production.ERROR: pesan`.
const baris = computed(() => (sumber.value === 'terbaru' ? (log.data.value?.terbaru ?? []).filter((b) => (!tingkat.value || b.tingkat === tingkat.value) && (!cari.value.trim() || `${b.pesan} ${b.sumber}`.toLowerCase().includes(cari.value.trim().toLowerCase()))) : (log.data.value?.tersimpan ?? [])))
const cap = (w: string) => {
  const d = new Date(w)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`
}
const { halaman: halLog, tampil: barisHal, total: totalLog } = usePaginasi(baris, 25, 'hal')

// Unduh lewat fetch (bukan tautan) supaya galat server tampil sebagai toast, bukan halaman galat browser.
const mengunduh = ref('')
async function unduh(path: string, cadangan: string) {
  mengunduh.value = path
  try {
    const r = await fetch(`/api/v1${path}`, { credentials: 'same-origin' })
    if (!r.ok) {
      const j = await r.json().catch(() => null)
      toastGalat(j?.error?.pesan ?? `Unduhan gagal (kode ${r.status}).`)
      return
    }
    const a = document.createElement('a')
    a.href = URL.createObjectURL(await r.blob())
    a.download = r.headers.get('content-disposition')?.match(/filename="([^"]+)"/)?.[1] ?? cadangan
    a.click()
    URL.revokeObjectURL(a.href)
  } catch {
    toastGalat('Server tidak terjangkau. Pastikan server berjalan.')
  } finally {
    mengunduh.value = ''
  }
}

const kolom = [
  { label: 'Waktu', value: (b: BarisLog) => new Date(b.waktu).toLocaleString('id-ID') },
  { label: 'Tingkat', value: (b: BarisLog) => b.tingkat },
  { label: 'Sumber', value: (b: BarisLog) => b.sumber },
  { label: 'Pesan', value: (b: BarisLog) => b.pesan },
]
const opsiTingkat = [{ value: '', label: 'Semua tingkat' }, { value: 'ERROR', label: 'Galat (ERROR)' }, { value: 'WARN', label: 'Peringatan (WARN)' }, { value: 'INFO', label: 'Info (log terbaru saja)' }]
const warna = (t: string): 'error' | 'warning' | 'neutral' => (t === 'ERROR' ? 'error' : t === 'WARN' ? 'warning' : 'neutral')
const rinci = shallowRef<BarisLog | null>(null)

// --- Pemulihan mengganti SELURUH data dengan isi cadangan (termasuk sesi login); konfirmasi ketik + dialog.
const berkas = shallowRef<File | null>(null)
const inputBerkas = ref<HTMLInputElement | null>(null)
const seret = ref(false)
const ketik = ref('')
const memulihkan = ref(false)
function jatuhkan(e: DragEvent) {
  seret.value = false
  berkas.value = e.dataTransfer?.files?.[0] ?? berkas.value
}
function buangBerkas() {
  berkas.value = null
  if (inputBerkas.value) inputBerkas.value.value = ''
}
async function pulihkan() {
  const f = berkas.value
  if (!f || ketik.value !== 'PULIHKAN' || memulihkan.value) return
  if (!(await konfirmasi({ judul: 'Pulihkan database dari cadangan?', pesan: `Semua data sekarang diganti isi ${f.name}. Data yang masuk setelah cadangan dibuat akan hilang. Unduh cadangan terbaru dulu bila ragu.`, ok: 'Pulihkan sekarang', bahaya: true }))) return
  memulihkan.value = true
  try {
    await api('/admin/sistem/pulihkan', { method: 'POST', body: f, headers: { 'Content-Type': 'application/octet-stream', 'X-Konfirmasi': ketik.value }, sukses: 'Database dipulihkan dari cadangan. Masuk lagi bila diminta.' })
    ketik.value = ''
    buangBerkas()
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
  <HalamanPanel judul="Sistem & log" deskripsi="Pantau server production tanpa terminal: status, grafik langsung, galat, log, database, dan cadangan. Status dan log diperbarui otomatis tiap 30 detik." :galat="status.galat.value || log.galat.value || galatMetrik">
    <template #tab><TabHalaman v-model="tab" :tabs="TAB" label="Bagian sistem" /></template>
    <template #aksi>
      <Button hierarchy="secondary" :prefix-icon="RefreshCw" @click="muat">Muat ulang</Button>
    </template>

    <div role="tabpanel" :aria-labelledby="`tab-${tab}`" class="flex flex-col gap-6">
      <template v-if="tab === 'ringkasan'">
        <section v-if="kartu.length" class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-5" data-testid="status-sistem" aria-label="Status server">
          <KartuStat v-for="k in kartu" :key="k.label" :label="k.label" :nilai="k.nilai" :ikon="k.ikon" :keterangan="k.ket" :bahaya="k.bahaya" />
        </section>
        <KartuData :memuat="!status.data.value && !status.galat.value" :kosong="false" pesan-kosong="">
          <dl v-if="status.data.value" class="grid grid-cols-1 gap-x-6 gap-y-2 p-5 text-sm sm:grid-cols-2" aria-label="Info host">
            <div class="flex justify-between gap-3 border-b py-1"><dt class="text-muted-foreground">Menyala sejak</dt><dd>{{ new Date(status.data.value.mulai).toLocaleString('id-ID') }}</dd></div>
            <div class="flex justify-between gap-3 border-b py-1"><dt class="text-muted-foreground">Lama menyala</dt><dd>{{ lama(status.data.value.uptime_detik) }}</dd></div>
            <template v-if="info">
              <div class="flex justify-between gap-3 border-b py-1"><dt class="text-muted-foreground">Sistem operasi</dt><dd>{{ info.os }} ({{ info.arsitektur }})</dd></div>
              <div class="flex justify-between gap-3 border-b py-1"><dt class="text-muted-foreground">CPU</dt><dd>{{ angka(info.cpu_inti) }} inti · beban {{ angka(info.beban) }}</dd></div>
              <div class="flex justify-between gap-3 border-b py-1"><dt class="text-muted-foreground">Memori total</dt><dd>{{ angka(info.memori_total_mb) }} MB</dd></div>
              <div class="flex justify-between gap-3 border-b py-1"><dt class="text-muted-foreground">Disk</dt><dd>{{ angka(info.disk_terpakai_gb) }} / {{ angka(info.disk_total_gb) }} GB</dd></div>
              <div v-if="info.region || info.mesin" class="flex justify-between gap-3 border-b py-1"><dt class="text-muted-foreground">Region · mesin</dt><dd class="break-all">{{ info.region ?? '—' }} · {{ info.mesin ?? '—' }}</dd></div>
            </template>
            <p v-else class="text-muted-foreground sm:col-span-2">Memuat info host…</p>
          </dl>
        </KartuData>
      </template>

      <section v-else-if="tab === 'grafik'" class="flex flex-col gap-4" aria-labelledby="h-grafik">
        <div class="flex flex-wrap items-end gap-3">
          <h2 id="h-grafik" class="mr-auto text-lg font-semibold">Grafik langsung</h2>
          <Bidang label="Rentang"><SelectDropdown v-model="jendela" :options="opsiJendela" mandatory-selected aria-label="Rentang grafik" /></Bidang>
          <Button hierarchy="secondary" :prefix-icon="putar ? Pause : Play" :aria-pressed="putar" data-testid="putar-grafik" @click="putar = !putar">{{ putar ? 'Jeda' : 'Putar' }}</Button>
        </div>
        <p class="text-sm text-muted-foreground" role="status">{{ putar ? `Diperbarui tiap ${metrik?.interval_detik ?? 5} detik.` : 'Dijeda — grafik dibekukan.' }} {{ tampil.length }} sampel.</p>
        <KartuData :memuat="!metrik && !galatMetrik" :kosong="!!metrik && !tampil.length" pesan-kosong="Belum ada sampel metrik.">
          <div class="grid grid-cols-1 gap-3 p-3 md:grid-cols-2">
            <GrafikGaris v-for="s in metrik?.seri ?? []" :key="s.kunci" :judul="s.label" :satuan="s.satuan" :maks="s.maks" :aman="s.aman" :bahaya="s.bahaya" :nilai="tampil.map((x) => x[s.kunci])" :waktu="waktu" />
            <GrafikGaris judul="Memori proses" satuan=" MB" kecil :nilai="tampil.map((x) => x.proses_mb)" :waktu="waktu" />
            <GrafikGaris judul="Beban CPU" kecil :nilai="tampil.map((x) => x.beban)" :waktu="waktu" />
          </div>
        </KartuData>
      </section>

      <section v-else-if="tab === 'log'" class="flex flex-col gap-3" aria-labelledby="h-log">
        <div class="flex flex-wrap items-end gap-3">
          <h2 id="h-log" class="mr-auto text-lg font-semibold">Log server</h2>
          <Bidang label="Tampilkan"><SelectDropdown v-model="sumber" :options="[{ value: 'tersimpan', label: 'Galat & peringatan (tersimpan 30 hari)' }, { value: 'terbaru', label: 'Log terbaru (sejak server menyala)' }]" mandatory-selected aria-label="Sumber log" /></Bidang>
          <Bidang label="Tingkat"><SelectDropdown v-model="tingkat" :options="opsiTingkat" mandatory-selected aria-label="Tingkat log" /></Bidang>
          <Bidang label="Cari"><input v-model.lazy="cari" type="search" placeholder="Cari pesan, lalu Enter" class="isian" /></Bidang>
          <TombolEkspor :nama="`log-${sumber}`" :kolom="kolom" :baris="baris" />
          <Button hierarchy="secondary" :prefix-icon="Download" :disabled="!!mengunduh" data-testid="unduh-log" @click="unduh('/admin/sistem/log/berkas', 'usaha-pusat.log')">{{ mengunduh === '/admin/sistem/log/berkas' ? 'Mengunduh…' : 'Unduh .log' }}</Button>
          <Button v-if="sumber === 'tersimpan'" hierarchy="secondary" :prefix-icon="Trash2" data-testid="hapus-log" @click="hapus">Hapus log</Button>
        </div>
        <KartuData :memuat="!log.data.value && !log.galat.value" :kosong="!!log.data.value && !baris.length" pesan-kosong="Tidak ada log. Server berjalan tanpa galat.">
          <ul class="divide-y font-mono text-xs" aria-label="Baris log">
            <li v-for="(b, i) in barisHal" :key="`${b.id ?? i}${b.waktu}`">
              <button type="button" class="flex w-full items-start gap-2 px-4 py-2.5 text-left hover:bg-muted focus-visible:bg-muted" :aria-label="`Rincian log ${b.tingkat} ${cap(b.waktu)}: ${b.pesan}`" data-testid="baris-log" @click="rinci = b">
                <Badge :variant="warna(b.tingkat)" size="sm" class="shrink-0">{{ b.tingkat }}</Badge>
                <span class="min-w-0 flex-1 truncate"><span class="text-muted-foreground">[{{ cap(b.waktu) }}]</span> production.{{ b.tingkat }}: {{ b.pesan }}</span>
                <span v-if="b.ada_jejak" class="shrink-0 text-muted-foreground">jejak</span>
              </button>
            </li>
          </ul>
        </KartuData>
        <Paginasi v-model="halLog" :total="totalLog" :per-halaman="25" />
        <DetailLog v-if="rinci" :key="`${rinci.id ?? ''}${rinci.waktu}`" :baris="rinci" @tutup="rinci = null" />
      </section>

      <template v-else-if="tab === 'database'">
        <section v-if="kartuDb.length" class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3" data-testid="status-database" aria-label="Status database">
          <KartuStat v-for="k in kartuDb" :key="k.label" :label="k.label" :nilai="k.nilai" :ikon="k.ikon" :keterangan="k.ket" :bahaya="k.bahaya" />
        </section>
        <section class="flex flex-col gap-3" aria-labelledby="h-tabel">
          <h2 id="h-tabel" class="text-lg font-semibold">Tabel terbesar</h2>
          <KartuData :memuat="!status.data.value && !status.galat.value" :kosong="!!status.data.value && !status.data.value.database.tabel_terbesar?.length" pesan-kosong="Belum ada data tabel.">
            <TabelRekaman resource="sistem-tabel" label="tabel database" judul="Tabel terbesar" :rows="status.data.value?.database.tabel_terbesar ?? []" :row-key="(t) => t.nama" :columns="kolomTabel" />
          </KartuData>
        </section>
        <section class="kartu flex flex-col gap-2 p-5" aria-labelledby="h-baris">
          <h2 id="h-baris" class="text-lg font-semibold">Jumlah baris</h2>
          <dl class="grid grid-cols-2 gap-x-6 gap-y-1 text-sm sm:grid-cols-4">
            <div v-for="r in jumlahBaris" :key="r.nama" class="flex justify-between gap-2 border-b py-1"><dt class="text-muted-foreground">{{ r.nama }}</dt><dd class="tabular-nums">{{ angka(r.n) }}</dd></div>
          </dl>
        </section>
      </template>

      <section v-else class="kartu flex flex-col gap-3 p-5" aria-labelledby="h-cadangan">
        <h2 id="h-cadangan" class="text-lg font-semibold">Cadangan database</h2>
        <p class="text-sm text-muted-foreground">Unduh salinan lengkap database (format <code>pg_dump</code>) dan simpan di tempat aman di luar server. Pulihkan lewat formulir di bawah. Setiap unduhan dan pemulihan dicatat di audit log.</p>
        <div><Button :prefix-icon="Download" :disabled="!!mengunduh" data-testid="unduh-cadangan" @click="unduh('/admin/sistem/cadangan', 'usaha.dump')">{{ mengunduh === '/admin/sistem/cadangan' ? 'Membuat cadangan…' : 'Unduh cadangan database' }}</Button></div>
        <div class="mt-2 flex flex-col gap-2 border-t pt-4" data-testid="cadangan-otomatis">
          <h3 class="font-semibold">Cadangan otomatis harian</h3>
          <p class="text-sm text-muted-foreground">Server membuat cadangan sendiri sekali sehari dan menyimpan {{ otomatis.data.value?.simpan ?? 7 }} terakhir. Cadangan ini disimpan di database yang sama: melindungi dari data terhapus atau salah pulih, bukan dari database yang hilang. Tetap unduh dan simpan salinan di luar server secara berkala.</p>
          <p v-if="otomatis.data.value && !otomatis.data.value.cadangan?.length" class="text-sm text-muted-foreground">Belum ada. Cadangan pertama dibuat beberapa menit setelah server menyala.</p>
          <ul v-else class="divide-y rounded-lg border">
            <li v-for="c in otomatis.data.value?.cadangan ?? []" :key="c.id" class="flex flex-wrap items-center justify-between gap-2 px-4 py-2 text-sm">
              <span><span class="font-medium">{{ new Date(c.dibuat).toLocaleString('id-ID') }}</span> <span class="text-muted-foreground">· {{ (c.ukuran / 1048576).toLocaleString('id-ID', { maximumFractionDigits: 2 }) }} MB</span></span>
              <Button size="sm" hierarchy="secondary" :prefix-icon="Download" :disabled="!!mengunduh" :aria-label="`Unduh cadangan ${new Date(c.dibuat).toLocaleString('id-ID')}`" @click="unduh(`/admin/sistem/cadangan/otomatis/${c.id}`, 'usaha-otomatis.dump')">Unduh</Button>
            </li>
          </ul>
        </div>
        <form class="mt-2 flex flex-col gap-3 border-t pt-4" data-testid="pulihkan" @submit.prevent="pulihkan">
          <h3 class="font-semibold">Pulihkan dari cadangan</h3>
          <p class="text-sm text-muted-foreground">Unggah file <code>.dump</code> dari tombol di atas. <strong class="text-red-700 dark:text-red-400">Seluruh data sekarang diganti</strong> isi cadangan dalam satu transaksi: bila file rusak, database tidak berubah. Pengguna mungkin perlu masuk lagi.</p>
          <div class="flex flex-col gap-1.5 text-sm">
            <span id="label-berkas" class="font-medium">File cadangan (.dump)</span>
            <label
              class="relative flex min-h-28 cursor-pointer flex-col items-center justify-center gap-2 rounded-lg border-2 border-dashed p-4 text-center transition-colors focus-within:ring-2 focus-within:ring-primary hover:bg-muted"
              :class="seret ? 'border-primary bg-muted' : 'border-border'"
              data-testid="zona-berkas"
              @dragover.prevent="seret = true"
              @dragleave="seret = false"
              @drop.prevent="jatuhkan"
            >
              <input ref="inputBerkas" type="file" accept=".dump,application/octet-stream" :required="!berkas" class="sr-only" aria-labelledby="label-berkas" data-testid="berkas-cadangan" @change="berkas = ($event.target as HTMLInputElement).files?.[0] ?? null" />
              <Upload :size="24" class="text-muted-foreground" aria-hidden="true" />
              <span v-if="!berkas">Pilih file <code>.dump</code> atau seret ke sini</span>
              <span v-else class="font-medium break-all" data-testid="nama-berkas">{{ berkas.name }} <span class="text-muted-foreground">({{ (berkas.size / 1_048_576).toLocaleString('id-ID', { maximumFractionDigits: 2 }) }} MB)</span></span>
            </label>
            <div v-if="berkas"><button type="button" class="inline-flex min-h-11 items-center gap-1 rounded-lg px-2 text-sm text-muted-foreground hover:bg-muted" data-testid="buang-berkas" @click="buangBerkas"><X :size="16" aria-hidden="true" />Hapus pilihan file</button></div>
          </div>
          <Bidang label="Ketik PULIHKAN untuk konfirmasi">
            <input v-model="ketik" autocomplete="off" required class="isian" data-testid="ketik-pulihkan" />
          </Bidang>
          <div><Button type="submit" class="bg-red-600 text-white hover:bg-red-600/90" :disabled="!berkas || ketik !== 'PULIHKAN' || memulihkan">{{ memulihkan ? 'Memulihkan…' : 'Pulihkan database' }}</Button></div>
        </form>
      </section>
    </div>
  </HalamanPanel>
</template>
