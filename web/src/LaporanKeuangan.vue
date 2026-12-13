<script setup lang="ts">
import { Alert, Button } from '@idds/vue'
import { computed, ref, watch } from 'vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { api, rupiah } from '@/lib/api'
import { filterAwal, kueri, kueriKantor, useMuat } from '@/lib/muat'

interface LabaRugi {
  penjualan: number; retur: number; penjualan_bersih: number; hpp: number; laba_kotor: number
  pendapatan_lain: number; pendapatan_lain_rinci: { nama: string; jumlah: number }[]
  biaya: { nama: string; jumlah: number }[]; biaya_total: number
  kerugian_barang: number; kelebihan_barang: number; penyusutan: number; pembelian: number; laba_bersih: number
}
interface Transaksi { id: string; kantor: string; waktu: string; jenis: string; modul: string; kategori: string; keterangan: string; jumlah: number; metode: string; lunas: boolean }
interface Pembelian { id: string; kantor: string; waktu: string; supplier: string; total: number; jumlah_barang: number; catatan: string }
interface Tagihan { pihak_id: string | null; nama: string; telepon: string; bank?: string; total: number; jumlah: number; tertua: string; umur_0_30: number; umur_31_60: number; umur_60_lebih: number; jatuh_tempo?: string; lewat_tempo?: number }
interface Barang { nama: string; kategori: string; qty: number; omzet: number; modal: number; laba: number }
interface Hasil { baris?: (Transaksi | Pembelian | Tagihan | Barang | Nama)[]; ringkasan?: JenisUsaha; arus?: Arus; jam?: Jam; kasir?: Kasir; kerugian?: Kerugian }
interface Nama { nama: string; jumlah: number }
interface Arus { saldo_member: number; masuk: number; keluar: number; per_metode: Nama[]; per_rekening: Nama[]; modal_masuk: number; prive_keluar: number; pembelian: number; refund: number; isi_saldo: number; bayar_saldo: number }
interface Jam { per_jam: { jam: number; jumlah: number; transaksi: number }[]; per_hari: { tanggal: string; jumlah: number }[] }
interface Kasir {
  kasir: { nama: string; transaksi: number; penjualan: number; batal: number; per_metode: Nama[] }[]
  shift: { kantor: string; kasir: string | null; dibuka: string; ditutup: string | null; transaksi: number; modal_awal: number; seharusnya: number; dihitung: number | null; selisih: number | null }[]
}
interface Kerugian {
  rugi: number; kelebihan: number
  rincian: { produk: string; jenis: string; catatan: string; qty: number; nilai: number; waktu: string }[]
  opname: { kantor: string; waktu: string; pengguna: string; catatan: string; dicacah: number; berubah: number; selisih_qty: number; selisih_nilai: number }[]
}
type Kolom = { label: string; value: (r: never) => string | number }
interface Tabel { judul: string; resource: string; kolom: Kolom[]; baris: unknown[] }
interface PerStatus { status: string; jumlah: number }
interface JenisUsaha {
  laundry: { pesanan: number; total: number; per_status: PerStatus[] }
  kos: { kamar: number; terisi: number; tagihan: number; total_tagihan: number }
  booking: { jumlah: number; pendapatan: number; per_status: PerStatus[] }
}

const TAB = [
  { id: 'laba-rugi', label: 'Laba rugi' }, { id: 'transaksi', label: 'Transaksi' }, { id: 'pembelian', label: 'Pembelian' },
  { id: 'piutang', label: 'Piutang pelanggan' }, { id: 'utang-supplier', label: 'Utang supplier' },
  { id: 'arus-kas', label: 'Arus kas' }, { id: 'saldo-kas', label: 'Saldo kas' }, { id: 'barang', label: 'Per barang' }, { id: 'kategori', label: 'Per kategori' }, { id: 'jam-ramai', label: 'Jam ramai' },
  { id: 'kasir', label: 'Kasir & shift' }, { id: 'pajak', label: 'Pajak' }, { id: 'kerugian', label: 'Kerugian barang' },
  { id: 'jenis-usaha', label: 'Laundry, kos, booking' },
] as const
const emit = defineEmits<{ keluar: [] }>()
const tab = ref<(typeof TAB)[number]['id']>('laba-rugi')
const f = ref(filterAwal())
const tanpaTanggal = computed(() => ['piutang', 'utang-supplier', 'saldo-kas'].includes(tab.value))
const path = () => tanpaTanggal.value
  ? `/laporan/${tab.value}${kueriKantor(f.value)}`
  : tab.value === 'barang'
    ? `/laporan/penjualan?${kueri(f.value, { per: 'barang' })}`
    : `/laporan/${tab.value}?${kueri(f.value)}`
const { data, galat } = useMuat<Hasil & Partial<LabaRugi>>(path, [tab, () => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const tanggal = (iso: string) => (iso ? new Date(iso.replace(' ', 'T')).toLocaleString('id-ID') : '—')
const kolomAktif = computed(() => (tab.value === 'transaksi' ? kolomTransaksi : tab.value === 'pembelian' ? kolomPembelian : kolomTagihan) as { label: string; value: (r: unknown) => string | number }[])
const baris = <T,>() => (data.value?.baris ?? []) as T[]

const kolomTransaksi = [
  { label: 'Waktu', value: (r: Transaksi) => tanggal(r.waktu) }, { label: 'Kantor', value: (r: Transaksi) => r.kantor },
  { label: 'Jenis', value: (r: Transaksi) => (r.jenis === 'masuk' ? 'Masuk' : 'Keluar') }, { label: 'Modul', value: (r: Transaksi) => r.modul },
  { label: 'Keterangan', value: (r: Transaksi) => r.keterangan || r.kategori || '—' }, { label: 'Jumlah', value: (r: Transaksi) => rupiah(r.jumlah) },
  { label: 'Status', value: (r: Transaksi) => (r.lunas ? 'Lunas' : 'Belum lunas') },
]
const kolomPembelian = [
  { label: 'Waktu', value: (r: Pembelian) => tanggal(r.waktu) }, { label: 'Kantor', value: (r: Pembelian) => r.kantor },
  { label: 'Supplier', value: (r: Pembelian) => r.supplier }, { label: 'Barang', value: (r: Pembelian) => String(r.jumlah_barang) },
  { label: 'Total', value: (r: Pembelian) => rupiah(r.total) }, { label: 'Catatan', value: (r: Pembelian) => r.catatan || '—' },
]
const kolomTagihan = [
  { label: 'Nama', value: (r: Tagihan) => r.nama }, { label: 'Telepon', value: (r: Tagihan) => r.telepon || '—' },
  { label: 'Total sisa', value: (r: Tagihan) => rupiah(r.total) }, { label: '0–30 hari', value: (r: Tagihan) => rupiah(r.umur_0_30) },
  { label: '31–60 hari', value: (r: Tagihan) => rupiah(r.umur_31_60) }, { label: '>60 hari', value: (r: Tagihan) => rupiah(r.umur_60_lebih) },
  { label: 'Tertua', value: (r: Tagihan) => r.tertua },
]
const metode = (m: Nama[]) => m.map((x) => `${x.nama} ${rupiah(x.jumlah)}`).join(', ') || '—'
// Laporan lanjutan: ringkasan angka (bila ada) dan satu atau lebih tabel.
const lanjutan = computed<{ ringkas: readonly (readonly [string, number])[]; tabel: Tabel[] } | null>(() => {
  const d = data.value
  if (!d) return null
  const t = (judul: string, resource: string, kolom: Kolom[], baris: unknown[]): Tabel => ({ judul, resource, kolom, baris })
  if (tab.value === 'arus-kas' && d.arus) {
    const a = d.arus
    return {
      ringkas: [['Uang masuk', a.masuk], ['Uang keluar', -a.keluar], ['Setoran modal dan pinjaman', a.modal_masuk], ['Prive dan bayar pinjaman', -a.prive_keluar], ['Belanja stok', -a.pembelian], ['Refund retur', -a.refund], ['Isi saldo member (titipan)', a.isi_saldo], ['Belanja dibayar saldo', a.bayar_saldo], ['Saldo member belum terpakai (sekarang)', a.saldo_member]],
      tabel: [t('Uang masuk per metode', 'arus-metode', [{ label: 'Metode', value: (r: Nama) => r.nama }, { label: 'Jumlah', value: (r: Nama) => rupiah(r.jumlah) }], a.per_metode), t('Uang masuk per rekening', 'arus-rekening', [{ label: 'Rekening', value: (r: Nama) => r.nama }, { label: 'Jumlah', value: (r: Nama) => rupiah(r.jumlah) }], a.per_rekening)],
    }
  }
  if (tab.value === 'jam-ramai' && d.jam) {
    return {
      ringkas: [],
      tabel: [t('Per jam', 'jam-jam', [{ label: 'Jam', value: (r: Jam['per_jam'][0]) => `${String(r.jam).padStart(2, '0')}.00` }, { label: 'Transaksi', value: (r: Jam['per_jam'][0]) => String(r.transaksi) }, { label: 'Penjualan', value: (r: Jam['per_jam'][0]) => rupiah(r.jumlah) }], d.jam.per_jam.filter((x) => x.transaksi > 0)), t('Per hari', 'jam-hari', [{ label: 'Tanggal', value: (r: Jam['per_hari'][0]) => r.tanggal }, { label: 'Penjualan', value: (r: Jam['per_hari'][0]) => rupiah(r.jumlah) }], d.jam.per_hari)],
    }
  }
  if (tab.value === 'barang') {
    return { ringkas: [], tabel: [t('Penjualan per barang', 'barang', [{ label: 'Barang', value: (r: Barang) => r.nama }, { label: 'Kategori', value: (r: Barang) => r.kategori || '—' }, { label: 'Terjual', value: (r: Barang) => String(r.qty) }, { label: 'Omzet', value: (r: Barang) => rupiah(r.omzet) }, { label: 'Modal', value: (r: Barang) => rupiah(r.modal) }, { label: 'Laba', value: (r: Barang) => rupiah(r.laba) }], d.baris ?? [])] }
  }
  if (tab.value === 'saldo-kas') {
    return { ringkas: [], tabel: [t('Saldo tiap kas', 'saldo-kas', [{ label: 'Kas / rekening', value: (r: Nama) => r.nama }, { label: 'Saldo', value: (r: Nama) => rupiah(r.jumlah) }], d.baris ?? [])] }
  }
  if (tab.value === 'kategori') {
    return { ringkas: [], tabel: [t('Penjualan per kategori', 'kategori', [{ label: 'Kategori', value: (r: { kategori: string }) => r.kategori }, { label: 'Barang', value: (r: { barang: number }) => String(r.barang) }, { label: 'Terjual', value: (r: { qty: number }) => String(r.qty) }, { label: 'Omzet', value: (r: { omzet: number }) => rupiah(r.omzet) }, { label: 'Modal', value: (r: { modal: number }) => rupiah(r.modal) }, { label: 'Laba', value: (r: { laba: number }) => rupiah(r.laba) }], d.baris ?? [])] }
  }
  if (tab.value === 'pajak') {
    const sum = (k: 'nota' | 'penjualan' | 'dpp' | 'layanan' | 'ppn' | 'biaya_tambahan') => (d.baris as unknown as { periode: string; nota: number; penjualan: number; dpp: number; layanan: number; ppn: number; biaya_tambahan: number }[] ?? []).reduce((a, r) => a + r[k], 0)
    return { ringkas: [['Total penjualan', sum('penjualan')], ['DPP', sum('dpp')], ['Biaya layanan', sum('layanan')], ['PPN', sum('ppn')], ['Biaya tambahan', sum('biaya_tambahan')]], tabel: [t('Pajak dan biaya layanan penjualan kasir', 'pajak', [{ label: 'Periode', value: (r: { periode: string; nota: number; penjualan: number; dpp: number; layanan: number; ppn: number; biaya_tambahan: number }) => r.periode }, { label: 'Nota', value: (r: { periode: string; nota: number; penjualan: number; dpp: number; layanan: number; ppn: number; biaya_tambahan: number }) => String(r.nota) }, { label: 'Total penjualan', value: (r: { periode: string; nota: number; penjualan: number; dpp: number; layanan: number; ppn: number; biaya_tambahan: number }) => rupiah(r.penjualan) }, { label: 'DPP', value: (r: { periode: string; nota: number; penjualan: number; dpp: number; layanan: number; ppn: number; biaya_tambahan: number }) => rupiah(r.dpp) }, { label: 'Biaya layanan', value: (r: { periode: string; nota: number; penjualan: number; dpp: number; layanan: number; ppn: number; biaya_tambahan: number }) => rupiah(r.layanan) }, { label: 'PPN', value: (r: { periode: string; nota: number; penjualan: number; dpp: number; layanan: number; ppn: number; biaya_tambahan: number }) => rupiah(r.ppn) }, { label: 'Biaya tambahan', value: (r: { periode: string; nota: number; penjualan: number; dpp: number; layanan: number; ppn: number; biaya_tambahan: number }) => rupiah(r.biaya_tambahan) }], d.baris ?? [])] }
  }
  if (tab.value === 'kasir' && d.kasir) {
    const selisih = (r: Kasir['shift'][0]) => (r.selisih === null ? '—' : r.selisih === 0 ? 'Pas' : `${r.selisih < 0 ? '−' : '+'}${rupiah(Math.abs(r.selisih))}`)
    return {
      ringkas: [],
      tabel: [t('Penjualan kasir per pengguna', 'kasir', [{ label: 'Kasir', value: (r: Kasir['kasir'][0]) => r.nama }, { label: 'Transaksi', value: (r: Kasir['kasir'][0]) => String(r.transaksi) }, { label: 'Penjualan', value: (r: Kasir['kasir'][0]) => rupiah(r.penjualan) }, { label: 'Diterima', value: (r: Kasir['kasir'][0]) => metode(r.per_metode) }, { label: 'Dibatalkan', value: (r: Kasir['kasir'][0]) => r.batal ? String(r.batal) : '—' }], d.kasir.kasir), t('Shift kasir', 'kasir-shift', [{ label: 'Shift', value: (r: Kasir['shift'][0]) => tanggal(r.dibuka) }, { label: 'Status', value: (r: Kasir['shift'][0]) => r.ditutup ? `tutup ${tanggal(r.ditutup)}` : 'Masih buka' }, { label: 'Kasir', value: (r: Kasir['shift'][0]) => r.kasir ?? '—' }, { label: 'Transaksi', value: (r: Kasir['shift'][0]) => String(r.transaksi) }, { label: 'Seharusnya di laci', value: (r: Kasir['shift'][0]) => rupiah(r.seharusnya) }, { label: 'Selisih', value: (r: Kasir['shift'][0]) => selisih(r) }], d.kasir.shift)],
    }
  }
  if (tab.value === 'kerugian' && d.kerugian) {
    const k = d.kerugian
    return {
      ringkas: [['Kerugian barang', -k.rugi], ['Kelebihan barang (opname)', k.kelebihan]],
      tabel: [t('Barang rusak, hilang, dan selisih opname', 'kerugian', [{ label: 'Waktu', value: (r: Kerugian['rincian'][0]) => tanggal(r.waktu) }, { label: 'Barang', value: (r: Kerugian['rincian'][0]) => r.produk }, { label: 'Jenis', value: (r: Kerugian['rincian'][0]) => (r.jenis === 'opname' ? 'Opname' : 'Barang keluar') }, { label: 'Jumlah', value: (r: Kerugian['rincian'][0]) => String(r.qty) }, { label: 'Nilai (modal)', value: (r: Kerugian['rincian'][0]) => rupiah(r.nilai) }, { label: 'Catatan', value: (r: Kerugian['rincian'][0]) => r.catatan || '—' }], k.rincian), t('Riwayat stok opname', 'kerugian-opname', [{ label: 'Waktu', value: (r: Kerugian['opname'][0]) => tanggal(r.waktu) }, { label: 'Kantor', value: (r: Kerugian['opname'][0]) => r.kantor }, { label: 'Oleh', value: (r: Kerugian['opname'][0]) => r.pengguna || '—' }, { label: 'Barang dicacah', value: (r: Kerugian['opname'][0]) => String(r.dicacah) }, { label: 'Berubah', value: (r: Kerugian['opname'][0]) => String(r.berubah) }, { label: 'Selisih jumlah', value: (r: Kerugian['opname'][0]) => String(r.selisih_qty) }, { label: 'Selisih nilai', value: (r: Kerugian['opname'][0]) => rupiah(r.selisih_nilai) }], k.opname)],
    }
  }
  return null
})
// Laba rugi: urutan dan pos sama dengan laporan di aplikasi desktop; nilai negatif = pengurang.
const ringkasan = computed(() => {
  const d = data.value as LabaRugi | undefined
  if (!d || tab.value !== 'laba-rugi' || d.penjualan === undefined) return null
  const baris: [string, number, boolean?][] = [['Penjualan kasir', d.penjualan]]
  if (d.retur) baris.push(['Retur penjualan', -d.retur])
  baris.push(['Penjualan bersih', d.penjualan_bersih, true], ['Harga modal barang terjual (HPP)', -d.hpp], ['Laba kotor penjualan', d.laba_kotor, true])
  for (const x of d.pendapatan_lain_rinci ?? []) baris.push([x.nama, x.jumlah])
  baris.push(['Biaya operasional', -d.biaya_total, true])
  for (const x of d.biaya ?? []) baris.push([`  ${x.nama}`, -x.jumlah])
  if (d.kerugian_barang) baris.push(['Kerugian barang (rusak, hilang, selisih)', -d.kerugian_barang])
  if (d.kelebihan_barang) baris.push(['Kelebihan barang (opname)', d.kelebihan_barang])
  if (d.penyusutan) baris.push(['Penyusutan aset', -d.penyusutan])
  baris.push(['Laba bersih', d.laba_bersih, true])
  return baris
})

// Perbandingan dengan periode sebelumnya yang sama panjang (kartu ▲/▼ seperti di aplikasi desktop).
const hariMs = 86_400_000
const geser = (iso: string, hari: number) => new Date(Date.parse(`${iso}T00:00:00Z`) + hari * hariMs).toISOString().slice(0, 10)
const banding = ref<{ ini: { bersih: number; laba: number; masuk: number }; lalu: { bersih: number; laba: number; masuk: number }; label: string } | null>(null)
async function muatBanding() {
  banding.value = null
  if (tab.value !== 'laba-rugi') return
  const hari = Math.round((Date.parse(`${f.value.sampai}T00:00:00Z`) - Date.parse(`${f.value.dari}T00:00:00Z`)) / hariMs) + 1
  const sampaiLalu = geser(f.value.dari, -1)
  const dariLalu = geser(sampaiLalu, -(hari - 1))
  const ambil = async (dari: string, sampai: string) => {
    const q = kueri({ ...f.value, dari, sampai })
    const [lr, ak] = await Promise.all([api<LabaRugi>(`/laporan/laba-rugi?${q}`), api<{ arus: Arus }>(`/laporan/arus-kas?${q}`)])
    return { bersih: lr.penjualan_bersih, laba: lr.laba_bersih, masuk: ak.arus.masuk }
  }
  try {
    const [ini, lalu] = await Promise.all([ambil(f.value.dari, f.value.sampai), ambil(dariLalu, sampaiLalu)])
    banding.value = { ini, lalu, label: `${dariLalu} s.d. ${sampaiLalu}` }
  } catch {
    banding.value = null // pembanding hanya pelengkap; laporan utama tetap tampil
  }
}
watch([tab, () => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId], muatBanding, { immediate: true })
const selisihPersen = (ini: number, lalu: number) => {
  if (!lalu) return ini ? 'baru' : ''
  const p = Math.round(((ini - lalu) / Math.abs(lalu)) * 100)
  return `${p > 0 ? '▲' : p < 0 ? '▼' : '='} ${Math.abs(p)}%`
}
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header><h1 class="text-2xl font-bold">Laporan keuangan</h1><p class="text-sm text-muted-foreground">Laba rugi, arus kas, penjualan, piutang, utang, kasir, pajak, dan kerugian barang dari data yang sudah dikirim aplikasi UsahaKu.</p></header>
    <div class="flex flex-wrap gap-2" role="group" aria-label="Jenis laporan">
      <Button v-for="t in TAB" :key="t.id" :hierarchy="tab === t.id ? 'primary' : 'secondary'" :aria-pressed="tab === t.id" class="min-h-11" @click="tab = t.id">{{ t.label }}</Button>
    </div>
    <FilterLaporan v-model="f" :tanpa-tanggal="tanpaTanggal" />
    <TombolEkspor v-if="data" :nama="tab" :kolom="tab === 'jenis-usaha' ? undefined : ringkasan || lanjutan ? (lanjutan?.tabel[0]?.kolom as typeof kolomAktif | undefined) : kolomAktif" :baris="ringkasan || tab === 'jenis-usaha' ? undefined : lanjutan ? lanjutan.tabel[0]?.baris : baris<unknown>()" />
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <template v-if="data">
      <template v-if="ringkasan">
        <section v-if="banding" class="grid gap-3 sm:grid-cols-3" data-testid="banding">
          <div v-for="[label, ini, lalu] in [['Penjualan bersih', banding.ini.bersih, banding.lalu.bersih], ['Laba bersih', banding.ini.laba, banding.lalu.laba], ['Uang masuk', banding.ini.masuk, banding.lalu.masuk]] as const" :key="label" class="kartu p-4">
            <p class="text-sm text-muted-foreground">{{ label }}</p>
            <p class="text-2xl font-bold tabular-nums" :class="ini < 0 && 'text-destructive'">{{ rupiah(ini) }}</p>
            <p class="text-sm text-muted-foreground" :title="`${banding.label}: ${rupiah(lalu)}`">{{ selisihPersen(ini, lalu) }}</p>
          </div>
          <p class="text-sm text-muted-foreground sm:col-span-3">Persen dibanding {{ banding.label }}.</p>
        </section>
        <section class="kartu p-4" data-testid="laba-rugi">
          <dl class="grid gap-1">
            <div v-for="[label, nilai, tebal] in ringkasan" :key="label" class="flex justify-between gap-3 border-b py-2 last:border-0" :class="tebal && 'font-semibold'"><dt class="whitespace-pre">{{ label }}</dt><dd class="tabular-nums" :class="nilai < 0 && label === 'Laba bersih' && 'text-destructive'">{{ nilai < 0 ? '−' : '' }}{{ rupiah(Math.abs(nilai)) }}</dd></div>
          </dl>
          <p class="mt-3 text-sm text-muted-foreground">Belanja stok {{ rupiah(data.pembelian ?? 0) }} tidak dihitung sebagai biaya: barangnya masuk persediaan dan baru jadi biaya lewat HPP saat terjual. Angka mengikuti laporan di aplikasi desktop dari data yang sudah tersinkron.</p>
        </section>
      </template>
      <template v-else-if="lanjutan">
        <section v-if="lanjutan.ringkas.length" class="kartu p-4" :data-testid="`ringkas-${tab}`">
          <dl class="grid gap-2"><div v-for="[label, nilai] in lanjutan.ringkas" :key="label" class="flex justify-between gap-3 border-b py-2 last:border-0"><dt>{{ label }}</dt><dd class="tabular-nums">{{ rupiah(nilai) }}</dd></div></dl>
        </section>
        <section v-for="tb in lanjutan.tabel" :key="tb.resource" class="kartu overflow-x-auto p-4" :data-testid="`laporan-${tb.resource}`">
          <h2 class="mb-2 font-semibold">{{ tb.judul }}</h2>
          <p v-if="!tb.baris.length" class="text-sm text-muted-foreground">Belum ada data pada periode atau kantor ini.</p>
          <TabelRekaman v-else :resource="`laporan-${tb.resource}`" :label="tb.judul.toLowerCase()" :rows="tb.baris as never[]" :columns="tb.kolom as never" />
        </section>
      </template>
      <section v-else-if="tab === 'jenis-usaha' && data.ringkasan" class="grid gap-4 sm:grid-cols-3" data-testid="jenis-usaha">
        <div class="kartu p-4"><h2 class="font-semibold">Laundry</h2><p class="text-2xl font-bold tabular-nums">{{ rupiah(data.ringkasan.laundry.total) }}</p><p class="text-sm text-muted-foreground">{{ data.ringkasan.laundry.pesanan }} pesanan</p>
          <ul class="mt-2 text-sm"><li v-for="x in data.ringkasan.laundry.per_status" :key="x.status">{{ x.status || '—' }}: {{ x.jumlah }}</li></ul></div>
        <div class="kartu p-4"><h2 class="font-semibold">Kos</h2><p class="text-2xl font-bold tabular-nums">{{ rupiah(data.ringkasan.kos.total_tagihan) }}</p><p class="text-sm text-muted-foreground">{{ data.ringkasan.kos.tagihan }} tagihan sewa</p>
          <p class="mt-2 text-sm">Kamar terisi {{ data.ringkasan.kos.terisi }} dari {{ data.ringkasan.kos.kamar }}</p></div>
        <div class="kartu p-4"><h2 class="font-semibold">Booking</h2><p class="text-2xl font-bold tabular-nums">{{ rupiah(data.ringkasan.booking.pendapatan) }}</p><p class="text-sm text-muted-foreground">{{ data.ringkasan.booking.jumlah }} booking (pendapatan dari yang selesai)</p>
          <ul class="mt-2 text-sm"><li v-for="x in data.ringkasan.booking.per_status" :key="x.status">{{ x.status || '—' }}: {{ x.jumlah }}</li></ul></div>
      </section>
      <section v-else class="kartu overflow-x-auto p-4" :data-testid="`laporan-${tab}`">
        <p v-if="!baris().length" class="text-sm text-muted-foreground">Belum ada data pada periode atau kantor ini.</p>
        <TabelRekaman v-else-if="tab === 'transaksi'" resource="laporan-transaksi" label="transaksi" :rows="baris<Transaksi>()" :columns="kolomTransaksi" />
        <TabelRekaman v-else-if="tab === 'pembelian'" resource="laporan-pembelian" label="pembelian" :rows="baris<Pembelian>()" :columns="kolomPembelian" />
        <TabelRekaman v-else :resource="`laporan-${tab}`" :label="tab === 'piutang' ? 'piutang pelanggan' : 'utang supplier'" :rows="baris<Tagihan>()" :columns="kolomTagihan" />
        <p v-if="baris().length >= 200" class="mt-2 text-sm text-muted-foreground">Menampilkan 200 data terbaru. Persempit periode untuk melihat lainnya.</p>
      </section>
    </template>
  </main>
</template>
