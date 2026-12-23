<script setup lang="ts">
import { computed } from 'vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import KartuStat from './components/KartuStat.vue'
import TabHalaman from './components/TabHalaman.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { rupiah } from '@/lib/api'
import { kueri, useMuat } from '@/lib/muat'
import { useFilterUrl, useParam } from '@/lib/rute'

// Jurnal umum, buku besar, dan neraca saldo: dihitung dari data sinkron dengan aturan yang sama seperti Jurnal umum di aplikasi UsahaKu.
interface Akun { kode: string; nama: string; jenis: string; normal: string }
interface Entri { id: string; tanggal: string; nomor: string; sumber: string; uraian: string; peringatan: boolean; baris: { akun: string; debit: number; kredit: number }[] }
interface Hasil {
  akuntansi: {
    jurnal: Entri[]; jurnal_total: number
    neraca: { baris: { akun: Akun; debit: number; kredit: number; saldo: number }[]; total_debit: number; total_kredit: number; seimbang: boolean; peringatan: number }
    uji: { jurnal: number; tidak_seimbang: number }
    akun: Akun[]
    buku: { akun: Akun; awal: number; akhir: number; baris: { tanggal: string; nomor: string; uraian: string; sumber: string; debit: number; kredit: number; saldo: number }[] } | null
  }
}
const TAB = [{ id: 'jurnal', label: 'Jurnal umum' }, { id: 'besar', label: 'Buku besar' }, { id: 'saldo', label: 'Neraca saldo' }] as const
const SUMBER: Record<string, string> = { nota: 'Nota', bayar: 'Pembayaran', batal: 'Pembatalan', opname: 'Stok opname', stok: 'Mutasi stok', shift: 'Tutup shift', manual: 'Penyesuaian' }
const emit = defineEmits<{ keluar: [] }>()
const tab = useParam('tab', 'jurnal', true)
const akun = useParam('akun')
const f = useFilterUrl()
const { data, galat, muat } = useMuat<Hasil>(() => `/laporan/akuntansi?${kueri(f.value, akun.value ? { akun: akun.value } : {})}`, [() => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId, () => akun.value], () => emit('keluar'))
const a = computed(() => data.value?.akuntansi)
const baris = computed(() => (a.value?.jurnal ?? []).flatMap((e) => e.baris.map((b, i) => ({ ...b, tanggal: i ? '' : e.tanggal, nomor: i ? '' : e.nomor, uraian: i ? '' : `${e.uraian}${e.peringatan ? ' ⚠' : ''}`, sumber: i ? '' : (SUMBER[e.sumber] ?? e.sumber) }))))
const kolomJurnal = [
  { label: 'Tanggal', value: (r: { tanggal: string }) => r.tanggal.slice(0, 10) }, { label: 'Nomor', value: (r: { nomor: string }) => r.nomor },
  { label: 'Keterangan', value: (r: { uraian: string }) => r.uraian }, { label: 'Sumber', value: (r: { sumber: string }) => r.sumber },
  { label: 'Akun', value: (r: { akun: string }) => r.akun },
  { label: 'Debit', value: (r: { debit: number }) => (r.debit ? rupiah(r.debit) : '') }, { label: 'Kredit', value: (r: { kredit: number }) => (r.kredit ? rupiah(r.kredit) : '') },
]
type BarisBuku = NonNullable<Hasil['akuntansi']['buku']>['baris'][number]
const kolomBuku = [
  { label: 'Tanggal', value: (r: BarisBuku) => r.tanggal.slice(0, 10) }, { label: 'Nomor', value: (r: BarisBuku) => r.nomor }, { label: 'Keterangan', value: (r: BarisBuku) => r.uraian },
  { label: 'Sumber', value: (r: BarisBuku) => SUMBER[r.sumber] ?? r.sumber }, { label: 'Debit', value: (r: BarisBuku) => (r.debit ? rupiah(r.debit) : '') },
  { label: 'Kredit', value: (r: BarisBuku) => (r.kredit ? rupiah(r.kredit) : '') }, { label: 'Saldo', value: (r: BarisBuku) => rupiah(r.saldo) },
]
type BarisSaldo = Hasil['akuntansi']['neraca']['baris'][number]
const kolomSaldo = [
  { label: 'Kode', value: (r: BarisSaldo) => r.akun.kode }, { label: 'Akun', value: (r: BarisSaldo) => r.akun.nama }, { label: 'Jenis', value: (r: BarisSaldo) => r.akun.jenis },
  { label: 'Debit', value: (r: BarisSaldo) => rupiah(r.debit) }, { label: 'Kredit', value: (r: BarisSaldo) => rupiah(r.kredit) }, { label: 'Saldo', value: (r: BarisSaldo) => rupiah(r.saldo) },
]
</script>

<template>
  <HalamanPanel judul="Jurnal umum" deskripsi="Catatan akuntansi yang dihitung otomatis dari nota, pembayaran, stok, shift, dan jurnal penyesuaian. Sama dengan Jurnal umum di aplikasi UsahaKu; hanya untuk dilihat." :galat="galat">
    <template #tab><TabHalaman v-model="tab" :tabs="TAB" label="Bagian akuntansi" /></template>
    <template #alat>
      <FilterLaporan v-model="f" :muat="muat" />
      <label v-if="tab === 'besar'" class="flex flex-col gap-1.5 text-sm"><span class="font-medium">Akun</span>
        <select v-model="akun" class="h-10 rounded-md border bg-background px-3" data-testid="pilih-akun">
          <option value="">Pilih akun…</option>
          <option v-for="x in a?.akun ?? []" :key="x.nama" :value="x.nama">{{ x.kode }} · {{ x.nama }}</option>
        </select>
      </label>
    </template>
    <template v-if="a">
      <section class="grid grid-cols-2 gap-3 sm:grid-cols-4 sm:gap-4">
        <KartuStat label="Jurnal" :nilai="String(a.uji.jurnal)" />
        <KartuStat label="Tidak seimbang" :nilai="String(a.uji.tidak_seimbang)" :bahaya="a.uji.tidak_seimbang > 0" />
        <KartuStat label="Debit = kredit" :nilai="a.neraca.seimbang ? 'Ya' : 'Tidak'" :bahaya="!a.neraca.seimbang" />
        <KartuStat label="Perlu dilihat" :nilai="String(a.neraca.peringatan)" :bahaya="a.neraca.peringatan > 0" />
      </section>
      <KartuData v-if="tab === 'jurnal'" :kosong="!baris.length" pesan-kosong="Belum ada jurnal pada periode ini.">
        <p v-if="a.jurnal_total > a.jurnal.length" class="mb-2 text-sm text-muted-foreground">Menampilkan {{ a.jurnal.length }} jurnal terbaru dari {{ a.jurnal_total }}. Persempit periode untuk melihat yang lain.</p>
        <TabelRekaman resource="jurnal-umum" label="jurnal umum" judul="Jurnal umum" :rows="baris" :columns="kolomJurnal" />
      </KartuData>
      <KartuData v-else-if="tab === 'besar'" :kosong="!a.buku" pesan-kosong="Pilih akun untuk melihat buku besarnya.">
        <template v-if="a.buku">
          <p class="mb-2 text-sm">Saldo awal <strong>{{ rupiah(a.buku.awal) }}</strong> · saldo akhir <strong>{{ rupiah(a.buku.akhir) }}</strong> (sisi normal {{ a.buku.akun.normal }})</p>
          <TabelRekaman resource="buku-besar" label="buku besar" :judul="`Buku besar: ${a.buku.akun.nama}`" :rows="a.buku.baris" :columns="kolomBuku" />
        </template>
      </KartuData>
      <KartuData v-else :kosong="!a.neraca.baris.length" pesan-kosong="Belum ada saldo akun.">
        <p class="mb-2 text-sm">Total debit <strong>{{ rupiah(a.neraca.total_debit) }}</strong> · total kredit <strong>{{ rupiah(a.neraca.total_kredit) }}</strong> · sampai {{ f.sampai }}</p>
        <TabelRekaman resource="neraca-saldo" label="neraca saldo" judul="Neraca saldo" :rows="a.neraca.baris" :columns="kolomSaldo" />
      </KartuData>
    </template>
    <template #aksi><TombolEkspor v-if="a && tab === 'jurnal'" nama="jurnal-umum" :kolom="kolomJurnal" :baris="baris" /></template>
  </HalamanPanel>
</template>
