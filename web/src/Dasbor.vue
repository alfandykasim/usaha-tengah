<script setup lang="ts">
import HalamanPanel from './components/HalamanPanel.vue'
import KartuStat from './components/KartuStat.vue'
import { AlertTriangle, ArrowDownLeft, ArrowUpRight, CalendarClock, Receipt, Shirt, TrendingUp, Wallet } from '@lucide/vue'
import { Alert, Badge, Button } from '@idds/vue'
import { computed, ref } from 'vue'
import TabelRekaman from './components/TabelRekaman.vue'
import GrafikBatang from './components/GrafikBatang.vue'
import FilterLaporan from './FilterLaporan.vue'
import { rupiah } from '@/lib/api'
import { filterAwal, kueri, perubahan, periodeSebelumnya, useMuat } from '@/lib/muat'

interface Kantor { kantor_id: string; nama: string; terakhir_sinkron: string | null; aktif?: boolean }
interface Ringkasan {
  data_per: Kantor[]
  total: { omzet: number; jumlah_transaksi: number; kas_masuk: number; kas_keluar: number }
  periode: { periode: string; omzet: number; jumlah_transaksi: number; kas_masuk: number; kas_keluar: number }[]
}
interface Dasbor {
  pemasukan: number; pengeluaran: number; bersih: number; transaksi: number; piutang: number; laba_kotor: number
  per_modul: { modul: string; total: number }[]
  terlaris: { nama: string; qty: number; total: number }[]
  stok_menipis: { produk_id: string; nama: string; stok: number; min_stok: number }[]
  laundry_berjalan: number; jadwal_hari_ini: number; tagihan_sewa_belum: number
}

const emit = defineEmits<{ keluar: [] }>()
const f = ref(filterAwal())
const dep = [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId]
const kelompok = ref<'hari' | 'minggu' | 'bulan'>('hari')
const KELOMPOK = [{ nilai: 'hari', label: 'Harian' }, { nilai: 'minggu', label: 'Mingguan' }, { nilai: 'bulan', label: 'Bulanan' }] as const
const ringkasan = useMuat<Ringkasan>(() => `/laporan/ringkasan?${kueri(f.value, { kelompok: kelompok.value })}`, [...dep, kelompok], () => emit('keluar'))
// Angka kartu dan tabel dasbor sama dengan ringkasan di aplikasi desktop (pemasukan = semua pembayaran masuk).
const dasbor = useMuat<{ dasbor: Dasbor }>(() => `/laporan/dasbor?${kueri(f.value)}`, dep, () => emit('keluar'))
// Periode sebelumnya yang sama panjang, untuk keterangan naik/turun di kartu (galatnya tidak menghalangi dasbor).
const banding = useMuat<{ dasbor: Dasbor }>(() => `/laporan/dasbor?${kueri(periodeSebelumnya(f.value))}`, dep, () => emit('keluar'))
// Omzet kasir per kantor; grafik hanya tampil bila usaha punya lebih dari satu kantor.
const perKantor = useMuat<{ baris: { nama: string; penjualan: number }[] }>(() => `/laporan/penjualan?${kueri(f.value, { per: 'kantor' })}`, dep, () => emit('keluar'))
const grafikKantor = computed(() => (perKantor.data.value?.baris ?? []).map((b) => ({ label: b.nama, nilai: b.penjualan })))
const lalu = computed(() => banding.data.value?.dasbor)

const galat = computed(() => ringkasan.galat.value || dasbor.galat.value)
const d = computed(() => dasbor.data.value?.dasbor)
const kartu = computed(() => {
  const x = d.value
  if (!x) return []
  const daftar = [
    { label: 'Pemasukan', nilai: rupiah(x.pemasukan), ikon: ArrowDownLeft, ket: [`${x.transaksi} transaksi`, perubahan(x.pemasukan, lalu.value?.pemasukan)].filter(Boolean).join(' · ') },
    { label: 'Pengeluaran', nilai: rupiah(x.pengeluaran), ikon: ArrowUpRight, ket: perubahan(x.pengeluaran, lalu.value?.pengeluaran) },
    { label: 'Laba kotor penjualan', nilai: rupiah(x.laba_kotor), ikon: TrendingUp, ket: perubahan(x.laba_kotor, lalu.value?.laba_kotor) },
    { label: 'Piutang pelanggan', nilai: rupiah(x.piutang), ikon: Wallet },
  ]
  if (x.laundry_berjalan) daftar.push({ label: 'Laundry belum diambil', nilai: String(x.laundry_berjalan), ikon: Shirt })
  if (x.jadwal_hari_ini) daftar.push({ label: 'Jadwal booking hari ini', nilai: String(x.jadwal_hari_ini), ikon: CalendarClock })
  if (x.tagihan_sewa_belum) daftar.push({ label: 'Tagihan sewa belum lunas', nilai: String(x.tagihan_sewa_belum), ikon: Receipt })
  return daftar
})
const NAMA_MODUL: Record<string, string> = { kasir: 'Penjualan kasir', paket: 'Paket & member', laundry: 'Laundry', kos: 'Sewa kos', booking: 'Booking', umum: 'Pemasukan lain', saldo: 'Isi saldo member' }
const periode = computed(() => ringkasan.data.value?.periode ?? [])
const tertinggi = computed(() => Math.max(1, ...periode.value.map((p) => p.omzet)))
const hari = (p: string) =>
  p.length === 7
    ? new Date(`${p}-01T00:00`).toLocaleDateString('id-ID', { month: 'short', year: 'numeric' })
    : `${kelompok.value === 'minggu' ? 'Minggu ' : ''}${new Date(`${p}T00:00`).toLocaleDateString('id-ID', { day: 'numeric', month: 'short' })}`
const labelSumbu = (p: string) => (p.length === 7 ? new Date(`${p}-01T00:00`).toLocaleDateString('id-ID', { month: 'short' }) : p.slice(8))
const puncak = computed(() => periode.value.find((p) => p.omzet === tertinggi.value))
const ulangi = () => Promise.all([ringkasan.muat(), dasbor.muat(), banding.muat(), perKantor.muat()])
const modul = computed(() => d.value?.per_modul ?? [])
const terlaris = computed(() => d.value?.terlaris ?? [])
const menipis = computed(() => d.value?.stok_menipis ?? [])
const kolomModul = [
  { label: 'Modul', value: (r: Dasbor['per_modul'][number]) => NAMA_MODUL[r.modul] ?? r.modul },
  { label: 'Pemasukan', value: (r: Dasbor['per_modul'][number]) => rupiah(r.total) },
]
const kolomTerlaris = [
  { label: 'Barang', value: (r: Dasbor['terlaris'][number]) => r.nama },
  { label: 'Terjual', value: (r: Dasbor['terlaris'][number]) => r.qty },
  { label: 'Omzet', value: (r: Dasbor['terlaris'][number]) => rupiah(r.total) },
]
const kolomSinkron = [
  { label: 'Kantor', value: (k: Kantor) => k.nama },
  { label: 'Sinkron terakhir', value: (k: Kantor) => (k.aktif === false ? 'Nonaktif (tidak disinkron)' : k.terakhir_sinkron ? new Date(k.terakhir_sinkron).toLocaleString('id-ID') : 'Belum pernah sinkron') },
]
const kolomStok = [
  { label: 'Barang', value: (r: Dasbor['stok_menipis'][number]) => r.nama },
  { label: 'Stok', value: (r: Dasbor['stok_menipis'][number]) => r.stok },
  { label: 'Minimum', value: (r: Dasbor['stok_menipis'][number]) => r.min_stok },
]
</script>

<template>
  <HalamanPanel judul="Dasbor" deskripsi="Pemasukan, pengeluaran, laba kotor, dan piutang pada periode yang dipilih, sama dengan dasbor aplikasi UsahaKu.">
    <FilterLaporan v-model="f" :muat="ulangi" />
    <div v-if="galat" class="flex flex-wrap items-center gap-3">
      <Alert role="alert" variant="critical" :message="galat" class="flex-1" />
      <Button hierarchy="secondary" @click="ulangi">Coba lagi</Button>
    </div>
    <p v-else-if="!ringkasan.data.value || !d" role="status" class="text-sm text-muted-foreground">Memuat ringkasan usaha…</p>

    <section v-if="d" class="grid grid-cols-2 gap-3 lg:gap-4 xl:grid-cols-4" data-testid="ringkasan" aria-label="Ringkasan keuangan">
      <KartuStat v-for="k in kartu" :key="k.label" :label="k.label" :nilai="k.nilai" :ikon="k.ikon" :keterangan="k.ket" />
    </section>

    <section v-if="periode.length" class="kartu p-5" aria-labelledby="h-tren" data-testid="tren">
      <div class="mb-5 flex flex-wrap items-baseline justify-between gap-2">
        <h2 id="h-tren" class="text-lg font-semibold">Tren omzet</h2>
        <div class="flex gap-1" role="group" aria-label="Kelompokkan per">
          <Button v-for="k in KELOMPOK" :key="k.nilai" size="sm" :hierarchy="kelompok === k.nilai ? 'primary' : 'secondary'" :aria-pressed="kelompok === k.nilai" :data-testid="`kelompok-${k.nilai}`" @click="kelompok = k.nilai">{{ k.label }}</Button>
        </div>
        <p v-if="puncak" class="text-sm text-muted-foreground">Tertinggi <strong class="text-foreground tabular-nums">{{ rupiah(puncak.omzet) }}</strong> pada {{ hari(puncak.periode) }}</p>
      </div>
      <div class="overflow-x-auto pb-1">
        <ul class="flex min-w-full gap-1" role="list">
          <li v-for="p in periode" :key="p.periode" class="flex min-w-7 flex-1 flex-col text-center" :title="`${hari(p.periode)}: ${rupiah(p.omzet)}`">
            <span class="sr-only">{{ hari(p.periode) }}: {{ rupiah(p.omzet) }}</span>
            <div class="flex h-36 items-end justify-center border-b bg-muted/60 px-1 sm:h-48" aria-hidden="true">
              <div class="w-full max-w-9 rounded-t bg-primary" :style="{ height: `${Math.max(0, (p.omzet / tertinggi) * 100)}%` }"></div>
            </div>
            <span class="pt-1 text-xs text-muted-foreground" aria-hidden="true">{{ labelSumbu(p.periode) }}</span>
          </li>
        </ul>
      </div>
    </section>

    <p v-else-if="ringkasan.data.value" class="kartu p-5 text-sm text-muted-foreground">Belum ada data omzet pada periode ini.</p>

    <GrafikBatang v-if="grafikKantor.length > 1" judul="Omzet kasir per kantor" :data="grafikKantor" :format="rupiah" data-testid="grafik-kantor" />

    <div v-if="modul.length || terlaris.length || menipis.length" class="grid gap-5 lg:grid-cols-2">
      <section v-if="modul.length" class="min-w-0" data-testid="per-modul">
        <TabelRekaman resource="dasbor-modul" label="pemasukan per modul" judul="Pemasukan per modul" :rows="modul" :row-key="(r) => r.modul" :columns="kolomModul" />
      </section>
      <section v-if="terlaris.length" class="min-w-0" data-testid="terlaris">
        <TabelRekaman resource="dasbor-terlaris" label="barang terlaris" judul="5 barang terlaris" :rows="terlaris" :row-key="(r) => r.nama" :columns="kolomTerlaris" />
      </section>
      <section v-if="menipis.length" class="min-w-0" data-testid="menipis">
        <TabelRekaman resource="dasbor-stok" label="stok menipis" judul="Stok menipis" :rows="menipis" :row-key="(r) => r.produk_id" :columns="kolomStok">
          <template #field="{ column, value }">
            <span v-if="column === 'Barang'" class="inline-flex items-center gap-1.5 text-red-700"><AlertTriangle :size="14" aria-hidden="true" />{{ value }}</span>
            <span v-else>{{ value }}</span>
          </template>
        </TabelRekaman>
      </section>
    </div>

    <section v-if="ringkasan.data.value?.data_per?.length" data-testid="status-kantor">
      <TabelRekaman resource="dasbor-sinkron" label="sinkronisasi kantor" judul="Sinkronisasi kantor" :rows="ringkasan.data.value.data_per" :row-key="(k) => k.kantor_id" :columns="kolomSinkron">
        <template #field="{ column, value }">
          <Badge v-if="column === 'Sinkron terakhir' && (value === 'Belum pernah sinkron' || value === 'Nonaktif (tidak disinkron)')" :variant="value === 'Belum pernah sinkron' ? 'warning' : 'neutral'" size="sm">{{ value }}</Badge>
          <template v-else>{{ value }}</template>
        </template>
      </TabelRekaman>
    </section>
  </HalamanPanel>
</template>
