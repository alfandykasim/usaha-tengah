<script setup lang="ts">
import { ListChecks, Receipt } from '@lucide/vue'
import TombolAksi from './components/TombolAksi.vue'
import { ArrowDownLeft, ShoppingCart, TrendingUp } from '@lucide/vue'
import { computed, ref, watch } from 'vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import KartuStat from './components/KartuStat.vue'
import TabHalaman from './components/TabHalaman.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import RincianPembelian from './RincianPembelian.vue'
import RincianStruk from './RincianStruk.vue'
import TombolEkspor from './TombolEkspor.vue'
import { api, rupiah } from '@/lib/api'
import { kueri, kueriKantor, useMuat } from '@/lib/muat'
import { useFilterUrl, useParam } from '@/lib/rute'

interface LabaRugi {
  penjualan: number; retur: number; penjualan_bersih: number; hpp: number; laba_kotor: number
  pendapatan_lain: number; pendapatan_lain_rinci: { nama: string; jumlah: number }[]
  biaya: { nama: string; jumlah: number }[]; biaya_total: number
  kerugian_barang: number; kelebihan_barang: number; penyusutan: number; pembelian: number; laba_bersih: number
}
interface Transaksi { id: string; kantor_id: string; kantor: string; waktu: string; jenis: string; modul: string; kategori: string; keterangan: string; jumlah: number; metode: string; lunas: boolean }
interface Pembelian { id: string; kantor_id: string; kantor: string; waktu: string; supplier: string; total: number; jumlah_barang: number; catatan: string }
interface Tagihan { pihak_id: string | null; nama: string; telepon: string; bank?: string; total: number; jumlah: number; tertua: string; umur_0_30: number; umur_31_60: number; umur_60_lebih: number; jatuh_tempo?: string; lewat_tempo?: number }
interface Barang { nama: string; kategori: string; qty: number; omzet: number; modal: number; laba: number }
interface Hasil { baris?: (Transaksi | Pembelian | Tagihan | Barang | Nama)[]; arus?: Arus; jam?: Jam; kasir?: Kasir; kerugian?: Kerugian; laporan?: unknown }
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
interface RekapKasir { kasir: string; shift: number; selisih: number; kurang: number; lebih: number }
// Siapa yang paling sering selisih uang laci: shift dikelompokkan per kasir (yang membuka shift).
const rekapKasir = (shift: Kasir['shift']): RekapKasir[] => {
  const per = new Map<string, RekapKasir>()
  for (const x of shift) {
    const nama = x.kasir ?? '(tanpa nama)'
    const r = per.get(nama) ?? { kasir: nama, shift: 0, selisih: 0, kurang: 0, lebih: 0 }
    r.shift++
    if (x.selisih !== null && Math.abs(x.selisih) >= 1) {
      r.selisih++
      if (x.selisih < 0) r.kurang -= x.selisih
      else r.lebih += x.selisih
    }
    per.set(nama, r)
  }
  return [...per.values()].sort((a, b) => b.kurang - a.kurang || b.selisih - a.selisih || a.kasir.localeCompare(b.kasir))
}
type Kolom = { label: string; value: (r: never) => string | number }
interface Tabel { judul: string; resource: string; kolom: Kolom[]; baris: unknown[] }
interface Laundry {
  pesanan: number; omzet: number; express: number; terlambat: number; kg: number; hpp_bahan: number; diskon: number
  per_layanan: { nama: string; satuan: string; qty: number; total: number; pesanan: number }[]
  per_hari: { tanggal: string; pesanan: number; omzet: number }[]
  upah: { pekerja: string; tahap: string; tugas: number; kg: number; upah: number }[]
}
interface Kos { kamar: number; terisi: number; diterima: number; ditagih: number; sisa: number; proyeksi_bulanan: number; per_kamar: { kamar: string; penghuni: string; dibayar: number; belum_dibayar: number }[] }
interface Booking {
  total: number; selesai: number; batal: number; tidak_datang: number; pendapatan: number
  per_sumber: { nama: string; selesai: number; menit: number; pendapatan: number; komisi: number }[]
  per_layanan: { nama: string; selesai: number; menit: number; pendapatan: number }[]
  per_jam: number[]
}

interface Parkir {
  iuran: number; total: number; keluar: number; di_dalam: number
  per_jenis: { nama: string; keluar: number; langganan: number; hilang: number; tarif: number; denda: number; rata_menit: number }[]
  karcis: { id: string; kantor_id: string; no: string; plat: string; jenis: string; masuk: string; keluar: string; langganan: boolean; hilang: number; tarif: number; denda: number }[]
}
interface Fnb {
  pesanan: number; lunas: number; batal: number; terbuka: number; omzet: number; terbuka_sekarang: number; nilai_terbuka_sekarang: number
  per_meja: { meja: string; pesanan: number; omzet: number }[]
  per_menu: { menu: string; qty: number; omzet: number }[]
  bawa_pulang: number; antar: number; rata_siap_menit: number | null; rata_antar_menit: number | null
  per_stasiun: { stasiun: string; qty: number; omzet: number }[]
  per_jam: { jam: number; qty: number }[]
}
interface Rental {
  sesi: number; menit: number; paket: number; jualan: number; pendapatan: number; berjalan: number
  per_unit: { nama: string; sesi: number; menit: number; paket: number; pendapatan: number }[]
  sesi_daftar: { id: string; unit: string; pelanggan: string; mulai: string; selesai: string; menit: number; paket: boolean; tarif: number; jualan: number }[]
}
interface Loker {
  diambil: number; hilang: number; biaya: number; denda: number; iuran: number; pendapatan: number; dititip: number; langganan: number
  per_jenis: { nama: string; diambil: number; hilang: number; biaya: number; denda: number }[]
  barang: { id: string; no: string; jenis: string; pelanggan: string; titip: string; ambil: string; hilang: number; biaya: number; denda: number; langganan: boolean }[]
}
type JurnalManual = { nomor: string; tanggal: string; uraian: string; total: number; membalik: string | null; dibalik: boolean; pengguna: string | null }

const TAB = [
  { id: 'laba-rugi', label: 'Laba rugi' }, { id: 'transaksi', label: 'Transaksi' }, { id: 'pembelian', label: 'Pembelian' },
  { id: 'piutang', label: 'Piutang pelanggan' }, { id: 'utang-supplier', label: 'Utang supplier' },
  { id: 'arus-kas', label: 'Arus kas' }, { id: 'saldo-kas', label: 'Saldo kas' }, { id: 'barang', label: 'Per barang' }, { id: 'kategori', label: 'Per kategori' }, { id: 'jam-ramai', label: 'Jam ramai' },
  { id: 'kasir', label: 'Kasir & shift' }, { id: 'pajak', label: 'Pajak' }, { id: 'kerugian', label: 'Kerugian barang' },
  { id: 'laundry', label: 'Laundry' }, { id: 'kos', label: 'Sewa kos' }, { id: 'booking', label: 'Booking' },
  { id: 'parkir', label: 'Parkiran' }, { id: 'rental', label: 'Rental waktu' }, { id: 'loker', label: 'Loker' }, { id: 'fnb', label: 'Warung & Kafe' }, { id: 'jurnal-manual', label: 'Jurnal manual' },
] as const
const emit = defineEmits<{ keluar: [] }>()
const props = defineProps<{ tabAwal?: string }>()
const tab = useParam('tab', props.tabAwal ?? 'laba-rugi', true)
const struk = ref<Transaksi | null>(null)
const beli = ref<Pembelian | null>(null)
const f = useFilterUrl()
const tanpaTanggal = computed(() => ['piutang', 'utang-supplier', 'saldo-kas'].includes(tab.value))
const path = () => tanpaTanggal.value
  ? `/laporan/${tab.value}${kueriKantor(f.value)}`
  : tab.value === 'barang'
    ? `/laporan/penjualan?${kueri(f.value, { per: 'barang' })}`
    : `/laporan/${tab.value}?${kueri(f.value)}`
const { data, galat, muat } = useMuat<Hasil & Partial<LabaRugi>>(path, [tab, () => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))
const tanggal = (iso: string) => (iso ? new Date(iso.replace(' ', 'T')).toLocaleString('id-ID') : '—')
// Kop yang hanya tampil saat dicetak / disimpan PDF: jenis laporan, usaha, kantor, dan periode.
const kop = computed(() => {
  const per = (data.value as { data_per?: { kantor_id: string; nama: string; tenant?: string }[] } | undefined)?.data_per ?? []
  const tgl = (x: string) => new Date(`${x}T00:00`).toLocaleDateString('id-ID', { day: 'numeric', month: 'long', year: 'numeric' })
  return {
    judul: TAB.find((t) => t.id === tab.value)?.label ?? 'Laporan',
    usaha: [...new Set(per.map((k) => k.tenant).filter(Boolean))].join(', ') || 'Usaha',
    kantor: f.value.kantorId ? (per.find((k) => k.kantor_id === f.value.kantorId)?.nama ?? 'Kantor') : 'Semua kantor',
    periode: `${tgl(f.value.dari)} – ${tgl(f.value.sampai)}`,
  }
})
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
const lanjutan = computed<{ ringkas: readonly (readonly [string, number, boolean?])[]; tabel: Tabel[] } | null>(() => {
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
      tabel: [t('Penjualan kasir per pengguna', 'kasir', [{ label: 'Kasir', value: (r: Kasir['kasir'][0]) => r.nama }, { label: 'Transaksi', value: (r: Kasir['kasir'][0]) => String(r.transaksi) }, { label: 'Penjualan', value: (r: Kasir['kasir'][0]) => rupiah(r.penjualan) }, { label: 'Diterima', value: (r: Kasir['kasir'][0]) => metode(r.per_metode) }, { label: 'Dibatalkan', value: (r: Kasir['kasir'][0]) => r.batal ? String(r.batal) : '—' }], d.kasir.kasir), t('Shift kasir', 'kasir-shift', [{ label: 'Shift', value: (r: Kasir['shift'][0]) => tanggal(r.dibuka) }, { label: 'Status', value: (r: Kasir['shift'][0]) => r.ditutup ? `tutup ${tanggal(r.ditutup)}` : 'Masih buka' }, { label: 'Kasir', value: (r: Kasir['shift'][0]) => r.kasir ?? '—' }, { label: 'Transaksi', value: (r: Kasir['shift'][0]) => String(r.transaksi) }, { label: 'Seharusnya di laci', value: (r: Kasir['shift'][0]) => rupiah(r.seharusnya) }, { label: 'Selisih', value: (r: Kasir['shift'][0]) => selisih(r) }], d.kasir.shift), t('Selisih kas per kasir', 'kasir-selisih', [{ label: 'Kasir', value: (r: RekapKasir) => r.kasir }, { label: 'Shift', value: (r: RekapKasir) => String(r.shift) }, { label: 'Shift selisih', value: (r: RekapKasir) => String(r.selisih) }, { label: 'Total kurang', value: (r: RekapKasir) => rupiah(r.kurang) }, { label: 'Total lebih', value: (r: RekapKasir) => rupiah(r.lebih) }], rekapKasir(d.kasir.shift))],
    }
  }
  if (tab.value === 'kerugian' && d.kerugian) {
    const k = d.kerugian
    return {
      ringkas: [['Kerugian barang', -k.rugi], ['Kelebihan barang (opname)', k.kelebihan]],
      tabel: [t('Barang rusak, hilang, dan selisih opname', 'kerugian', [{ label: 'Waktu', value: (r: Kerugian['rincian'][0]) => tanggal(r.waktu) }, { label: 'Barang', value: (r: Kerugian['rincian'][0]) => r.produk }, { label: 'Jenis', value: (r: Kerugian['rincian'][0]) => (r.jenis === 'opname' ? 'Opname' : 'Barang keluar') }, { label: 'Jumlah', value: (r: Kerugian['rincian'][0]) => String(r.qty) }, { label: 'Nilai (modal)', value: (r: Kerugian['rincian'][0]) => rupiah(r.nilai) }, { label: 'Catatan', value: (r: Kerugian['rincian'][0]) => r.catatan || '—' }], k.rincian), t('Riwayat stok opname', 'kerugian-opname', [{ label: 'Waktu', value: (r: Kerugian['opname'][0]) => tanggal(r.waktu) }, { label: 'Kantor', value: (r: Kerugian['opname'][0]) => r.kantor }, { label: 'Oleh', value: (r: Kerugian['opname'][0]) => r.pengguna || '—' }, { label: 'Barang dicacah', value: (r: Kerugian['opname'][0]) => String(r.dicacah) }, { label: 'Berubah', value: (r: Kerugian['opname'][0]) => String(r.berubah) }, { label: 'Selisih jumlah', value: (r: Kerugian['opname'][0]) => String(r.selisih_qty) }, { label: 'Selisih nilai', value: (r: Kerugian['opname'][0]) => rupiah(r.selisih_nilai) }], k.opname)],
    }
  }
  // Data tab sebelumnya bisa masih tampil sebentar saat berpindah tab; kenali lewat bidang khasnya.
  if (tab.value === 'laundry' && d.laporan && 'per_hari' in (d.laporan as object)) {
    const l = d.laporan as Laundry
    const nama = (r: { nama: string }) => r.nama
    return {
      ringkas: [['Omzet laundry', l.omzet], ['Jumlah pesanan', l.pesanan, true], ['Pesanan express', l.express, true], ['Pesanan terlambat', l.terlambat, true], ['Total cucian (kg)', l.kg, true], ['HPP bahan', -l.hpp_bahan], ['Potongan promo', -l.diskon]],
      tabel: [
        t('Penjualan per layanan', 'laundry-layanan', [{ label: 'Layanan', value: nama }, { label: 'Pesanan', value: (r: Laundry['per_layanan'][0]) => String(r.pesanan) }, { label: 'Jumlah', value: (r: Laundry['per_layanan'][0]) => `${r.qty} ${r.satuan}` }, { label: 'Omzet', value: (r: Laundry['per_layanan'][0]) => rupiah(r.total) }], l.per_layanan),
        t('Pesanan per hari', 'laundry-hari', [{ label: 'Tanggal', value: (r: Laundry['per_hari'][0]) => r.tanggal }, { label: 'Pesanan', value: (r: Laundry['per_hari'][0]) => String(r.pesanan) }, { label: 'Omzet', value: (r: Laundry['per_hari'][0]) => rupiah(r.omzet) }], l.per_hari),
        t('Upah borongan karyawan', 'laundry-upah', [{ label: 'Karyawan', value: (r: Laundry['upah'][0]) => r.pekerja }, { label: 'Tahap', value: (r: Laundry['upah'][0]) => r.tahap }, { label: 'Tugas', value: (r: Laundry['upah'][0]) => String(r.tugas) }, { label: 'Berat (kg)', value: (r: Laundry['upah'][0]) => String(r.kg) }, { label: 'Upah', value: (r: Laundry['upah'][0]) => rupiah(r.upah) }], l.upah),
      ],
    }
  }
  // Data tab sebelumnya bisa masih tampil sebentar saat berpindah tab; kenali lewat bidang khasnya.
  if (tab.value === 'kos' && d.laporan && 'per_kamar' in (d.laporan as object)) {
    const k = d.laporan as Kos
    return {
      ringkas: [['Jumlah kamar', k.kamar, true], ['Kamar terisi', k.terisi, true], ['Sewa diterima', k.diterima], ['Ditagih (jatuh tempo periode)', k.ditagih], ['Belum dibayar', k.sisa], ['Perkiraan sewa per bulan', k.proyeksi_bulanan]],
      tabel: [t('Sewa per kamar', 'kos-kamar', [{ label: 'Kamar', value: (r: Kos['per_kamar'][0]) => r.kamar }, { label: 'Penghuni', value: (r: Kos['per_kamar'][0]) => r.penghuni || '—' }, { label: 'Dibayar', value: (r: Kos['per_kamar'][0]) => rupiah(r.dibayar) }, { label: 'Belum dibayar', value: (r: Kos['per_kamar'][0]) => rupiah(r.belum_dibayar) }], k.per_kamar)],
    }
  }
  // Data tab sebelumnya bisa masih tampil sebentar saat berpindah tab; kenali lewat bidang khasnya.
  if (tab.value === 'booking' && d.laporan && 'per_sumber' in (d.laporan as object)) {
    const b = d.laporan as Booking
    return {
      ringkas: [['Jadwal', b.total, true], ['Selesai', b.selesai, true], ['Dibatalkan', b.batal, true], ['Tidak datang', b.tidak_datang, true], ['Pendapatan (selesai)', b.pendapatan]],
      tabel: [
        t('Per kapster atau tempat', 'booking-sumber', [{ label: 'Nama', value: (r: Booking['per_sumber'][0]) => r.nama }, { label: 'Selesai', value: (r: Booking['per_sumber'][0]) => String(r.selesai) }, { label: 'Menit', value: (r: Booking['per_sumber'][0]) => String(r.menit) }, { label: 'Pendapatan', value: (r: Booking['per_sumber'][0]) => rupiah(r.pendapatan) }, { label: 'Komisi', value: (r: Booking['per_sumber'][0]) => rupiah(r.komisi) }], b.per_sumber),
        t('Per layanan', 'booking-layanan', [{ label: 'Layanan', value: (r: Booking['per_layanan'][0]) => r.nama }, { label: 'Selesai', value: (r: Booking['per_layanan'][0]) => String(r.selesai) }, { label: 'Menit', value: (r: Booking['per_layanan'][0]) => String(r.menit) }, { label: 'Pendapatan', value: (r: Booking['per_layanan'][0]) => rupiah(r.pendapatan) }], b.per_layanan),
        t('Jam ramai', 'booking-jam', [{ label: 'Jam', value: (r: { jam: number }) => `${String(r.jam).padStart(2, '0')}.00` }, { label: 'Jadwal', value: (r: { n: number }) => String(r.n) }], b.per_jam.map((n, jam) => ({ jam, n })).filter((x) => x.n > 0)),
      ],
    }
  }
  if (tab.value === 'parkir' && d.laporan && 'per_jenis' in (d.laporan as object)) {
    const p = d.laporan as Parkir
    return {
      ringkas: [['Kendaraan keluar', p.keluar, true], ['Masih di dalam', p.di_dalam, true], ['Iuran langganan', p.iuran], ['Total pendapatan', p.total]],
      tabel: [t('Per jenis kendaraan', 'parkir-jenis', [{ label: 'Jenis', value: (r: Parkir['per_jenis'][0]) => r.nama }, { label: 'Keluar', value: (r: Parkir['per_jenis'][0]) => String(r.keluar) }, { label: 'Langganan', value: (r: Parkir['per_jenis'][0]) => String(r.langganan) }, { label: 'Karcis hilang', value: (r: Parkir['per_jenis'][0]) => String(r.hilang) }, { label: 'Tarif', value: (r: Parkir['per_jenis'][0]) => rupiah(r.tarif) }, { label: 'Denda', value: (r: Parkir['per_jenis'][0]) => rupiah(r.denda) }, { label: 'Rata-rata (menit)', value: (r: Parkir['per_jenis'][0]) => String(r.rata_menit) }], p.per_jenis),
        t('Karcis (200 terbaru)', 'parkir-karcis', [{ label: 'Karcis', value: (r: Parkir['karcis'][0]) => r.no }, { label: 'Plat', value: (r: Parkir['karcis'][0]) => r.plat || '—' }, { label: 'Jenis', value: (r: Parkir['karcis'][0]) => r.jenis }, { label: 'Masuk', value: (r: Parkir['karcis'][0]) => tanggal(r.masuk) }, { label: 'Keluar', value: (r: Parkir['karcis'][0]) => (r.keluar ? tanggal(r.keluar) : 'Di dalam') }, { label: 'Keterangan', value: (r: Parkir['karcis'][0]) => (r.hilang ? 'Karcis hilang' : r.langganan ? 'Langganan' : '—') }, { label: 'Tarif', value: (r: Parkir['karcis'][0]) => rupiah(r.tarif) }, { label: 'Denda', value: (r: Parkir['karcis'][0]) => rupiah(r.denda) }, { label: 'Foto', value: () => '' }], p.karcis)],
    }
  }
  if (tab.value === 'rental' && d.laporan && 'per_unit' in (d.laporan as object)) {
    const r = d.laporan as Rental
    return {
      ringkas: [['Sesi selesai', r.sesi, true], ['Sesi berjalan sekarang', r.berjalan, true], ['Pakai paket', r.paket, true], ['Menit pakai', r.menit, true], ['Jualan tambahan', r.jualan], ['Pendapatan', r.pendapatan]],
      tabel: [t('Per unit', 'rental-unit', [{ label: 'Unit', value: (x: Rental['per_unit'][0]) => x.nama }, { label: 'Sesi', value: (x: Rental['per_unit'][0]) => String(x.sesi) }, { label: 'Menit', value: (x: Rental['per_unit'][0]) => String(x.menit) }, { label: 'Paket', value: (x: Rental['per_unit'][0]) => String(x.paket) }, { label: 'Pendapatan', value: (x: Rental['per_unit'][0]) => rupiah(x.pendapatan) }], r.per_unit),
        t('Sesi (200 terbaru)', 'rental-sesi', [{ label: 'Unit', value: (x: Rental['sesi_daftar'][0]) => x.unit }, { label: 'Pelanggan', value: (x: Rental['sesi_daftar'][0]) => x.pelanggan || '—' }, { label: 'Mulai', value: (x: Rental['sesi_daftar'][0]) => tanggal(x.mulai) }, { label: 'Selesai', value: (x: Rental['sesi_daftar'][0]) => tanggal(x.selesai) }, { label: 'Menit', value: (x: Rental['sesi_daftar'][0]) => String(x.menit) }, { label: 'Paket', value: (x: Rental['sesi_daftar'][0]) => (x.paket ? 'Ya' : '—') }, { label: 'Tarif', value: (x: Rental['sesi_daftar'][0]) => rupiah(x.tarif) }, { label: 'Jualan', value: (x: Rental['sesi_daftar'][0]) => rupiah(x.jualan) }], r.sesi_daftar)],
    }
  }
  if (tab.value === 'loker' && d.laporan && 'per_jenis' in (d.laporan as object) && 'dititip' in (d.laporan as object)) {
    const l = d.laporan as Loker
    return {
      ringkas: [['Barang diambil', l.diambil, true], ['Masih dititip sekarang', l.dititip, true], ['Langganan aktif', l.langganan, true], ['Tanda terima hilang', l.hilang, true], ['Biaya titip', l.biaya], ['Denda', l.denda], ['Iuran langganan', l.iuran], ['Total pendapatan', l.pendapatan]],
      tabel: [t('Per jenis loker', 'loker-jenis', [{ label: 'Jenis', value: (x: Loker['per_jenis'][0]) => x.nama }, { label: 'Diambil', value: (x: Loker['per_jenis'][0]) => String(x.diambil) }, { label: 'Hilang', value: (x: Loker['per_jenis'][0]) => String(x.hilang) }, { label: 'Biaya', value: (x: Loker['per_jenis'][0]) => rupiah(x.biaya) }, { label: 'Denda', value: (x: Loker['per_jenis'][0]) => rupiah(x.denda) }], l.per_jenis),
        t('Barang diambil (200 terbaru)', 'loker-barang', [{ label: 'Tanda terima', value: (x: Loker['barang'][0]) => x.no }, { label: 'Jenis', value: (x: Loker['barang'][0]) => x.jenis }, { label: 'Pelanggan', value: (x: Loker['barang'][0]) => x.pelanggan || '—' }, { label: 'Dititip', value: (x: Loker['barang'][0]) => tanggal(x.titip) }, { label: 'Diambil', value: (x: Loker['barang'][0]) => tanggal(x.ambil) }, { label: 'Keterangan', value: (x: Loker['barang'][0]) => (x.hilang ? 'Tanda terima hilang' : x.langganan ? 'Langganan' : '—') }, { label: 'Biaya', value: (x: Loker['barang'][0]) => rupiah(x.biaya) }, { label: 'Denda', value: (x: Loker['barang'][0]) => rupiah(x.denda) }], l.barang)],
    }
  }
  if (tab.value === 'fnb' && d.laporan && 'per_meja' in (d.laporan as object)) {
    const x = d.laporan as Fnb
    return {
      ringkas: [['Pesanan', x.pesanan, true], ['Lunas', x.lunas, true], ['Dibatalkan', x.batal, true], ['Omzet (pesanan lunas)', x.omzet], ['Meja masih terbuka sekarang', x.terbuka_sekarang, true], ['Nilai belum dibayar', x.nilai_terbuka_sekarang], ['Bawa pulang', x.bawa_pulang, true], ['Antar', x.antar, true], ['Rata-rata siap (menit)', x.rata_siap_menit ?? 0, true], ['Rata-rata diantar (menit)', x.rata_antar_menit ?? 0, true]],
      tabel: [
        t('Per meja', 'fnb-meja', [{ label: 'Meja', value: (r: Fnb['per_meja'][0]) => r.meja }, { label: 'Pesanan', value: (r: Fnb['per_meja'][0]) => String(r.pesanan) }, { label: 'Omzet', value: (r: Fnb['per_meja'][0]) => rupiah(r.omzet) }], x.per_meja),
        t('Menu terlaris', 'fnb-menu', [{ label: 'Menu', value: (r: Fnb['per_menu'][0]) => r.menu }, { label: 'Terjual', value: (r: Fnb['per_menu'][0]) => String(r.qty) }, { label: 'Omzet', value: (r: Fnb['per_menu'][0]) => rupiah(r.omzet) }], x.per_menu),
        t('Per stasiun', 'fnb-stasiun', [{ label: 'Stasiun', value: (r: Fnb['per_stasiun'][0]) => r.stasiun }, { label: 'Porsi', value: (r: Fnb['per_stasiun'][0]) => String(r.qty) }, { label: 'Nilai', value: (r: Fnb['per_stasiun'][0]) => rupiah(r.omzet) }], x.per_stasiun),
        t('Jam ramai', 'fnb-jam', [{ label: 'Jam', value: (r: Fnb['per_jam'][0]) => `${String(r.jam).padStart(2, '0')}.00` }, { label: 'Porsi', value: (r: Fnb['per_jam'][0]) => String(r.qty) }], x.per_jam),
      ],
    }
  }
  if (tab.value === 'jurnal-manual' && Array.isArray(d.laporan)) {
    const j = d.laporan as unknown as JurnalManual[]
    return {
      ringkas: [['Jumlah jurnal', j.length, true], ['Total nilai', j.reduce((a, r) => a + r.total, 0)]],
      tabel: [t('Jurnal penyesuaian', 'jurnal-manual', [{ label: 'Nomor', value: (r: JurnalManual) => r.nomor }, { label: 'Tanggal', value: (r: JurnalManual) => r.tanggal }, { label: 'Uraian', value: (r: JurnalManual) => r.uraian || '—' }, { label: 'Total', value: (r: JurnalManual) => rupiah(r.total) }, { label: 'Keterangan', value: (r: JurnalManual) => r.membalik ? `Membalik ${r.membalik}` : r.dibalik ? 'Sudah dibalik' : '—' }, { label: 'Oleh', value: (r: JurnalManual) => r.pengguna ?? '—' }], j)],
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
  <HalamanPanel judul="Laporan keuangan" deskripsi="Laba rugi, arus kas, penjualan, piutang, utang, kasir, pajak, dan kerugian barang dari data yang sudah dikirim aplikasi UsahaKu." :galat="galat">
    <template #tab><TabHalaman v-model="tab" :tabs="TAB" label="Jenis laporan" /></template>
    <template #aksi><TombolEkspor v-if="data" :nama="tab" :kolom="ringkasan || lanjutan ? (lanjutan?.tabel[0]?.kolom as typeof kolomAktif | undefined) : kolomAktif" :baris="ringkasan ? undefined : lanjutan ? lanjutan.tabel[0]?.baris : baris<unknown>()" /></template>
    <template #alat><FilterLaporan v-model="f" :tanpa-tanggal="tanpaTanggal" :muat="muat" /></template>
    <template v-if="data">
      <header class="hidden print:block" data-testid="kop-cetak">
        <p class="text-xl font-bold">{{ kop.judul }}</p>
        <p>{{ kop.usaha }} · {{ kop.kantor }}</p>
        <p v-if="!tanpaTanggal">Periode {{ kop.periode }}</p>
      </header>
      <template v-if="ringkasan">
        <section v-if="banding" class="grid gap-3 sm:grid-cols-3" data-testid="banding">
          <KartuStat v-for="[label, ini, lalu] in [['Penjualan bersih', banding.ini.bersih, banding.lalu.bersih], ['Laba bersih', banding.ini.laba, banding.lalu.laba], ['Uang masuk', banding.ini.masuk, banding.lalu.masuk]] as const" :key="label" :label="label" :ikon="label === 'Laba bersih' ? TrendingUp : label === 'Uang masuk' ? ArrowDownLeft : ShoppingCart" :nilai="rupiah(ini)" :keterangan="selisihPersen(ini, lalu)" :bahaya="ini < 0" :title="`${banding.label}: ${rupiah(lalu)}`" />
          <p class="text-sm text-muted-foreground sm:col-span-3">Persen dibanding {{ banding.label }}.</p>
        </section>
        <section class="kartu p-5" data-testid="laba-rugi">
          <dl class="grid gap-1">
            <div v-for="[label, nilai, tebal] in ringkasan" :key="label" class="flex justify-between gap-3 border-b py-2 last:border-0" :class="tebal && 'font-semibold'"><dt class="whitespace-pre">{{ label }}</dt><dd class="tabular-nums" :class="nilai < 0 && label === 'Laba bersih' && 'text-destructive'">{{ nilai < 0 ? '−' : '' }}{{ rupiah(Math.abs(nilai)) }}</dd></div>
          </dl>
          <p class="mt-3 text-sm text-muted-foreground">Belanja stok {{ rupiah(data.pembelian ?? 0) }} tidak dihitung sebagai biaya: barangnya masuk persediaan dan baru jadi biaya lewat HPP saat terjual. Angka mengikuti laporan di aplikasi desktop dari data yang sudah tersinkron.</p>
        </section>
      </template>
      <template v-else-if="lanjutan">
        <section v-if="lanjutan.ringkas.length" class="kartu p-5" :data-testid="`ringkas-${tab}`">
          <dl class="grid gap-2"><div v-for="[label, nilai, biasa] in lanjutan.ringkas" :key="label" class="flex justify-between gap-3 border-b py-2 last:border-0"><dt>{{ label }}</dt><dd class="tabular-nums">{{ biasa ? nilai : rupiah(nilai) }}</dd></div></dl>
        </section>
        <KartuData v-for="tb in lanjutan.tabel" :key="tb.resource" :datax="`laporan-${tb.resource}`" :kosong="!tb.baris.length" :pesan-kosong="`${tb.judul}: belum ada data pada periode atau kantor ini.`">
          <TabelRekaman :resource="`laporan-${tb.resource}`" :label="tb.judul.toLowerCase()" :judul="tb.judul" :rows="tb.baris as never[]" :columns="tb.kolom as never">
            <template v-if="tb.resource === 'parkir-karcis'" #field="{ row, column, value }">
              <span v-if="column === 'Foto'" class="flex gap-1">
                <a v-for="arah in ['masuk', 'keluar']" :key="arah" :href="`/api/v1/laporan/gambar/parkir/${(row as Parkir['karcis'][0]).id}-${arah}?kantor_id=${(row as Parkir['karcis'][0]).kantor_id}`" target="_blank" rel="noopener" :title="`Foto ${arah}`">
                  <img :src="`/api/v1/laporan/gambar/parkir/${(row as Parkir['karcis'][0]).id}-${arah}?kantor_id=${(row as Parkir['karcis'][0]).kantor_id}`" alt="" loading="lazy" class="size-10 rounded-md border object-cover" @error="($event.target as HTMLElement).parentElement?.remove()">
                </a>
              </span>
              <template v-else>{{ value === '' || value == null ? '—' : value }}</template>
            </template>
          </TabelRekaman>
        </KartuData>
      </template>
      <KartuData v-else :datax="`laporan-${tab}`" :kosong="!baris().length">
        <TabelRekaman v-if="tab === 'transaksi'" resource="laporan-transaksi" label="transaksi" judul="Transaksi" :rows="baris<Transaksi>()" :columns="kolomTransaksi">
          <template #aksi="{ row }"><TombolAksi :ikon="Receipt" label="Struk" data-testid="detail-struk" @click="struk = row"/></template>
        </TabelRekaman>
        <TabelRekaman v-else-if="tab === 'pembelian'" resource="laporan-pembelian" label="pembelian" judul="Pembelian" :rows="baris<Pembelian>()" :columns="kolomPembelian">
          <template #aksi="{ row }"><TombolAksi :ikon="ListChecks" label="Rincian" data-testid="detail-pembelian" @click="beli = row"/></template>
        </TabelRekaman>
        <TabelRekaman v-else :resource="`laporan-${tab}`" :label="tab === 'piutang' ? 'piutang pelanggan' : 'utang supplier'" :judul="tab === 'piutang' ? 'Piutang pelanggan' : 'Utang supplier'" :rows="baris<Tagihan>()" :columns="kolomTagihan" />
        <p v-if="baris().length >= 200" class="mt-2 text-sm text-muted-foreground">Menampilkan 200 data terbaru. Persempit periode untuk melihat lainnya.</p>
      </KartuData>
    </template>
    <RincianPembelian v-if="beli" jenis="pembelian" :id="beli.id" :kantor-id="beli.kantor_id" @tutup="beli = null" />
  <RincianStruk v-if="struk" :id="struk.id" :kantor-id="struk.kantor_id" @tutup="struk = null" />
  </HalamanPanel>
</template>
