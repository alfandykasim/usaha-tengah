<script setup lang="ts">
import { Alert, Button } from '@idds/vue'
import { computed, ref } from 'vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { rupiah } from '@/lib/api'
import { filterAwal, kueri, kueriKantor, useMuat } from '@/lib/muat'

interface LabaRugi {
  penjualan: number; retur: number; penjualan_bersih: number; hpp: number; laba_kotor: number
  pendapatan_lain: number; biaya: { nama: string; jumlah: number }[]; biaya_total: number; pembelian: number; laba_bersih: number
}
interface Transaksi { id: string; kantor: string; waktu: string; jenis: string; modul: string; kategori: string; keterangan: string; jumlah: number; metode: string; lunas: boolean }
interface Pembelian { id: string; kantor: string; waktu: string; supplier: string; total: number; jumlah_barang: number; catatan: string }
interface Tagihan { pihak_id: string; nama: string; telepon: string; total: number; jumlah: number; tertua: string; umur_0_30: number; umur_31_60: number; umur_60_lebih: number }
interface Hasil { baris?: (Transaksi | Pembelian | Tagihan)[]; ringkasan?: JenisUsaha; arus?: Arus; jam?: Jam; kasir?: Kasir; kerugian?: Kerugian }
interface Nama { nama: string; jumlah: number }
interface Arus { masuk: number; keluar: number; per_metode: Nama[]; per_rekening: Nama[]; modal_masuk: number; prive_keluar: number; pembelian: number; refund: number; isi_saldo: number; bayar_saldo: number }
interface Jam { per_jam: { jam: number; jumlah: number; transaksi: number }[]; per_hari: { tanggal: string; jumlah: number }[] }
interface Kasir {
  kasir: { nama: string; transaksi: number; penjualan: number; batal: number; per_metode: Nama[] }[]
  shift: { kantor: string; kasir: string; dibuka: string; ditutup: string | null; modal_awal: number; seharusnya: number | null; dihitung: number | null; selisih: number | null }[]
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
  { id: 'arus-kas', label: 'Arus kas' }, { id: 'kategori', label: 'Per kategori' }, { id: 'jam-ramai', label: 'Jam ramai' },
  { id: 'kasir', label: 'Kasir & shift' }, { id: 'pajak', label: 'Pajak' }, { id: 'kerugian', label: 'Kerugian barang' },
  { id: 'jenis-usaha', label: 'Laundry, kos, booking' },
] as const
const emit = defineEmits<{ keluar: [] }>()
const tab = ref<(typeof TAB)[number]['id']>('laba-rugi')
const f = ref(filterAwal())
const tanpaTanggal = computed(() => tab.value === 'piutang' || tab.value === 'utang-supplier')
const path = () => tanpaTanggal.value
  ? `/laporan/${tab.value}${kueriKantor(f.value)}`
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
const nol = (n: number | null | undefined) => (n === null || n === undefined ? '—' : rupiah(n))
const metode = (m: Nama[]) => m.map((x) => `${x.nama} ${rupiah(x.jumlah)}`).join(', ') || '—'
// Laporan lanjutan: ringkasan angka (bila ada) dan satu atau lebih tabel.
const lanjutan = computed<{ ringkas: readonly (readonly [string, number])[]; tabel: Tabel[] } | null>(() => {
  const d = data.value
  if (!d) return null
  const t = (judul: string, resource: string, kolom: Kolom[], baris: unknown[]): Tabel => ({ judul, resource, kolom, baris })
  if (tab.value === 'arus-kas' && d.arus) {
    const a = d.arus
    return {
      ringkas: [['Uang masuk', a.masuk], ['Uang keluar', -a.keluar], ['Setoran modal dan pinjaman', a.modal_masuk], ['Prive dan bayar pinjaman', -a.prive_keluar], ['Belanja stok', -a.pembelian], ['Refund retur', -a.refund], ['Isi saldo member (titipan)', a.isi_saldo], ['Belanja dibayar saldo', a.bayar_saldo]],
      tabel: [t('Uang masuk per metode', 'arus-metode', [{ label: 'Metode', value: (r: Nama) => r.nama }, { label: 'Jumlah', value: (r: Nama) => rupiah(r.jumlah) }], a.per_metode), t('Uang masuk per rekening', 'arus-rekening', [{ label: 'Rekening', value: (r: Nama) => r.nama }, { label: 'Jumlah', value: (r: Nama) => rupiah(r.jumlah) }], a.per_rekening)],
    }
  }
  if (tab.value === 'jam-ramai' && d.jam) {
    return {
      ringkas: [],
      tabel: [t('Per jam', 'jam-jam', [{ label: 'Jam', value: (r: Jam['per_jam'][0]) => `${String(r.jam).padStart(2, '0')}.00` }, { label: 'Transaksi', value: (r: Jam['per_jam'][0]) => String(r.transaksi) }, { label: 'Penjualan', value: (r: Jam['per_jam'][0]) => rupiah(r.jumlah) }], d.jam.per_jam.filter((x) => x.transaksi > 0)), t('Per hari', 'jam-hari', [{ label: 'Tanggal', value: (r: Jam['per_hari'][0]) => r.tanggal }, { label: 'Penjualan', value: (r: Jam['per_hari'][0]) => rupiah(r.jumlah) }], d.jam.per_hari)],
    }
  }
  if (tab.value === 'kategori') {
    return { ringkas: [], tabel: [t('Penjualan per kategori', 'kategori', [{ label: 'Kategori', value: (r: { kategori: string }) => r.kategori }, { label: 'Terjual', value: (r: { qty: number }) => String(r.qty) }, { label: 'Omzet', value: (r: { omzet: number }) => rupiah(r.omzet) }, { label: 'Modal', value: (r: { modal: number }) => rupiah(r.modal) }, { label: 'Laba', value: (r: { laba: number }) => rupiah(r.laba) }], d.baris ?? [])] }
  }
  if (tab.value === 'pajak') {
    return { ringkas: [], tabel: [t('PPN dan pembulatan penjualan kasir', 'pajak', [{ label: 'Periode', value: (r: { periode: string }) => r.periode }, { label: 'Penjualan', value: (r: { penjualan: number }) => rupiah(r.penjualan) }, { label: 'PPN', value: (r: { ppn: number }) => rupiah(r.ppn) }, { label: 'Pembulatan', value: (r: { pembulatan: number }) => rupiah(r.pembulatan) }, { label: 'DPP (perkiraan)', value: (r: { dpp: number }) => rupiah(r.dpp) }], d.baris ?? [])] }
  }
  if (tab.value === 'kasir' && d.kasir) {
    return {
      ringkas: [],
      tabel: [t('Penjualan per kasir', 'kasir', [{ label: 'Kasir', value: (r: Kasir['kasir'][0]) => r.nama }, { label: 'Transaksi', value: (r: Kasir['kasir'][0]) => String(r.transaksi) }, { label: 'Penjualan', value: (r: Kasir['kasir'][0]) => rupiah(r.penjualan) }, { label: 'Nota batal', value: (r: Kasir['kasir'][0]) => String(r.batal) }, { label: 'Metode bayar', value: (r: Kasir['kasir'][0]) => metode(r.per_metode) }], d.kasir.kasir), t('Riwayat shift', 'kasir-shift', [{ label: 'Dibuka', value: (r: Kasir['shift'][0]) => tanggal(r.dibuka) }, { label: 'Kasir', value: (r: Kasir['shift'][0]) => r.kasir }, { label: 'Kantor', value: (r: Kasir['shift'][0]) => r.kantor }, { label: 'Modal awal', value: (r: Kasir['shift'][0]) => nol(r.modal_awal) }, { label: 'Seharusnya', value: (r: Kasir['shift'][0]) => nol(r.seharusnya) }, { label: 'Dihitung', value: (r: Kasir['shift'][0]) => nol(r.dihitung) }, { label: 'Selisih', value: (r: Kasir['shift'][0]) => (r.ditutup ? nol(r.selisih) : 'Belum ditutup') }], d.kasir.shift)],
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
const ringkasan = computed(() => {
  const d = data.value as LabaRugi | undefined
  return d && tab.value === 'laba-rugi' && d.penjualan !== undefined
    ? [['Penjualan', d.penjualan], ['Retur', -d.retur], ['Harga pokok (HPP)', -d.hpp], ['Laba kotor', d.laba_kotor], ['Pendapatan lain', d.pendapatan_lain], ['Biaya usaha', -d.biaya_total], ['Laba bersih (perkiraan)', d.laba_bersih]] as const
    : null
})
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
      <section v-if="ringkasan" class="kartu p-4" data-testid="laba-rugi">
        <dl class="grid gap-2">
          <div v-for="[label, nilai] in ringkasan" :key="label" class="flex justify-between gap-3 border-b py-2 last:border-0" :class="label.startsWith('Laba') && 'font-semibold'"><dt>{{ label }}</dt><dd class="tabular-nums">{{ rupiah(nilai) }}</dd></div>
        </dl>
        <h2 class="mt-4 mb-2 font-semibold">Rincian biaya usaha</h2>
        <p v-if="!data.biaya?.length" class="text-sm text-muted-foreground">Tidak ada biaya pada periode ini.</p>
        <ul v-else class="grid gap-1 text-sm"><li v-for="b in data.biaya" :key="b.nama" class="flex justify-between gap-3"><span>{{ b.nama }}</span><span class="tabular-nums">{{ rupiah(b.jumlah) }}</span></li></ul>
        <p class="mt-3 text-sm text-muted-foreground">Pembelian stok {{ rupiah(data.pembelian ?? 0) }} tidak dihitung sebagai biaya (sudah masuk HPP saat barang terjual). HPP retur dan selisih stok belum dihitung.</p>
      </section>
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
