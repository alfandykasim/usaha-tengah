<script setup lang="ts">
import { ListChecks } from '@lucide/vue'
import TombolAksi from './components/TombolAksi.vue'
import { computed, ref } from 'vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import KartuStat from './components/KartuStat.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import RincianPembelian from './RincianPembelian.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { rupiah } from '@/lib/api'
import { kueriKantor, useMuat } from '@/lib/muat'
import { useFilterUrl } from '@/lib/rute'

// Laporan daftar hanya-baca: satu komponen untuk Pesanan pembelian, Promo, Member, dan Pinjaman dan aset.
type Baris = Record<string, string | number | boolean | null>
type Kolom = { label: string; value: (r: Baris) => string | number; uang?: boolean }
interface Bagian { judul: string; kosong: string; rows: Baris[]; kunci: string; kolom: Kolom[] }
interface Konfigurasi { judul: string; deskripsi: string; jalur: string; bagian: (d: Record<string, unknown>) => Bagian[]; kartu?: (d: Record<string, unknown>) => { label: string; nilai: string }[] }

const t = (k: string) => (r: Baris) => String(r[k] ?? '')
const n = (k: string) => (r: Baris) => Number(r[k] ?? 0)
const ya = (k: string) => (r: Baris) => (r[k] ? 'Ya' : 'Tidak')
const daftar = (d: unknown) => (Array.isArray(d) ? (d as Baris[]) : [])

const KONFIG: Record<string, Konfigurasi> = {
  'pesanan-pembelian': {
    judul: 'Pesanan pembelian',
    deskripsi: 'Pesanan ke pemasok dari aplikasi UsahaKu beserta jumlah yang sudah dan belum diterima. Hanya untuk dilihat.',
    jalur: 'pesanan-pembelian',
    bagian: (d) => [{
      judul: 'Daftar pesanan pembelian', kosong: 'Belum ada pesanan pembelian.', rows: daftar(d.pesanan), kunci: 'pesanan_id',
      kolom: [
        { label: 'Nomor', value: t('nomor') }, { label: 'Pemasok', value: t('pemasok') }, { label: 'Status', value: t('status') },
        { label: 'Dibuat', value: t('dibuat') }, { label: 'Perkiraan tiba', value: t('perkiraan_tiba') },
        { label: 'Jumlah dipesan', value: n('qty') }, { label: 'Diterima', value: n('diterima') }, { label: 'Belum diterima', value: n('sisa') },
        { label: 'Nilai', value: n('nilai'), uang: true },
      ],
    }],
  },
  promo: {
    judul: 'Promo',
    deskripsi: 'Aturan promo dan voucher dari aplikasi UsahaKu. Ubah lewat aplikasi; halaman ini hanya untuk dilihat.',
    jalur: 'promo',
    bagian: (d) => [{
      judul: 'Daftar promo', kosong: 'Belum ada promo.', rows: daftar(d.promo), kunci: 'promo_id',
      kolom: [
        { label: 'Nama', value: t('nama') }, { label: 'Kode', value: t('kode') },
        { label: 'Jenis', value: (r) => ({ percent: 'Persen', amount: 'Potongan rupiah', bxgy: 'Beli X gratis Y' })[String(r.jenis)] ?? String(r.jenis) },
        { label: 'Nilai', value: (r) => (r.jenis === 'percent' ? `${r.nilai}%` : r.jenis === 'bxgy' ? `Beli ${r.beli} gratis ${r.gratis}` : rupiah(Number(r.nilai))) },
        { label: 'Belanja minimal', value: n('belanja_min'), uang: true },
        { label: 'Mulai', value: t('mulai') }, { label: 'Selesai', value: t('selesai') },
        { label: 'Batas pakai', value: n('maks_pakai') }, { label: 'Aktif', value: ya('aktif') },
      ],
    }],
  },
  member: {
    judul: 'Member',
    deskripsi: 'Saldo, poin, dan paket member dari aplikasi UsahaKu. Saldo dan poin adalah jumlah semua mutasinya. Hanya untuk dilihat.',
    jalur: 'member',
    kartu: (d) => {
      const m = d.member as { total_saldo?: number; total_poin?: number; member?: unknown[] } | undefined
      return m ? [{ label: 'Member', nilai: String(m.member?.length ?? 0) }, { label: 'Total saldo member', nilai: rupiah(m.total_saldo ?? 0) }, { label: 'Total poin', nilai: String(m.total_poin ?? 0) }] : []
    },
    bagian: (d) => [{
      judul: 'Daftar member', kosong: 'Belum ada member.', rows: daftar((d.member as { member?: unknown } | undefined)?.member), kunci: 'pelanggan_id',
      kolom: [
        { label: 'Nama', value: t('nama') }, { label: 'No. member', value: t('no_member') }, { label: 'Telepon', value: t('telepon') },
        { label: 'Saldo', value: n('saldo'), uang: true }, { label: 'Poin', value: n('poin') }, { label: 'Paket aktif', value: n('paket_aktif') },
      ],
    }],
  },
  'pinjaman-aset': {
    judul: 'Pinjaman dan aset',
    deskripsi: 'Pinjaman, cicilan, aset beserta penyusutannya, dan biaya berulang dari aplikasi UsahaKu. Hanya untuk dilihat.',
    jalur: 'pinjaman-aset',
    bagian: (d) => {
      const x = (d.pinjaman_aset ?? {}) as Record<string, unknown>
      return [
        {
          judul: 'Pinjaman', kosong: 'Belum ada pinjaman.', rows: daftar(x.pinjaman), kunci: 'pinjaman_id',
          kolom: [
            { label: 'Nama', value: t('nama') }, { label: 'Pokok', value: n('pokok'), uang: true }, { label: 'Tenor (bulan)', value: n('tenor') },
            { label: 'Bunga per bulan', value: n('bunga_per_bulan'), uang: true }, { label: 'Sudah dibayar (kali)', value: n('sudah_dibayar') },
            { label: 'Sisa pokok', value: n('sisa_pokok'), uang: true }, { label: 'Cicilan berikut', value: n('cicilan_berikut'), uang: true },
            { label: 'Status', value: (r) => (r.lunas ? 'Lunas' : 'Berjalan') },
          ],
        },
        {
          judul: 'Aset', kosong: 'Belum ada aset.', rows: daftar(x.aset), kunci: 'aset_id',
          kolom: [
            { label: 'Nama', value: t('nama') }, { label: 'Tanggal beli', value: t('tanggal_beli') }, { label: 'Harga', value: n('harga'), uang: true },
            { label: 'Umur (bulan)', value: n('umur_bulan') }, { label: 'Susut per bulan', value: n('susut_per_bulan'), uang: true },
            { label: 'Akumulasi susut', value: n('akumulasi_susut'), uang: true }, { label: 'Nilai buku', value: n('nilai_buku'), uang: true },
          ],
        },
        {
          judul: 'Biaya berulang', kosong: 'Belum ada biaya berulang.', rows: daftar(x.biaya_berulang), kunci: 'biaya_id',
          kolom: [
            { label: 'Nama', value: t('nama') }, { label: 'Kategori', value: t('kategori') }, { label: 'Jumlah', value: n('jumlah'), uang: true },
            { label: 'Tanggal tiap bulan', value: n('tanggal') }, { label: 'Metode', value: t('metode') }, { label: 'Terakhir dibayar', value: t('terakhir_dibayar') },
          ],
        },
      ]
    },
  },
}

const props = defineProps<{ jenis: string }>()
const emit = defineEmits<{ keluar: [] }>()
const k = computed(() => KONFIG[props.jenis] ?? KONFIG.promo)
const f = useFilterUrl()
const kantor = ref(new Map<string, string>())
const pesanan = ref<{ id: string; kantorId: string } | null>(null)
const { data, galat, muat } = useMuat<Record<string, unknown>>(() => `/laporan/${k.value.jalur}${kueriKantor(f.value)}`, [() => f.value.kantorId, () => f.value.tenantId, () => props.jenis], () => emit('keluar'))
const bagian = computed(() => (data.value ? k.value.bagian(data.value) : []))
const kartu = computed(() => (data.value && k.value.kartu ? k.value.kartu(data.value) : []))
</script>

<template>
  <HalamanPanel :judul="k.judul" :deskripsi="k.deskripsi" :galat="galat">
    <template #aksi><TombolEkspor v-if="data && bagian[0]" :nama="props.jenis" :kolom="bagian[0].kolom" :baris="bagian[0].rows" /></template>
    <template #alat>
      <FilterLaporan v-model="f" :muat="muat" tanpa-tanggal @kantor="kantor = new Map($event.map((x) => [x.kantor_id, x.nama]))" />
    </template>
    <div v-if="kartu.length" class="grid gap-4 sm:grid-cols-3">
      <KartuStat v-for="c in kartu" :key="c.label" :label="c.label" :nilai="c.nilai" />
    </div>
    <KartuData v-if="!data" :datax="`tabel-${props.jenis}`" :memuat="!galat" :kosong="false" pesan-kosong="" />
    <KartuData v-for="b in bagian" :key="b.judul" :datax="`tabel-${props.jenis}`" :memuat="false" :kosong="!!data && !b.rows.length" :pesan-kosong="b.kosong">
      <TabelRekaman :resource="`${props.jenis}-${b.kunci}`" :label="b.judul.toLowerCase()" :judul="b.judul" :rows="b.rows" :columns="b.kolom" :row-key="(r: Baris) => `${r.kantor_id}-${r[b.kunci]}`">
        <template #field="{ row, column, value }">
          <template v-if="b.kolom.find((c) => c.label === column)?.uang && typeof value === 'number'">{{ rupiah(value) }}</template>
          <template v-else>{{ value === '' || value == null ? '—' : value }}</template>
          <span v-if="column === b.kolom[0].label && !f.kantorId && kantor.has(String(row.kantor_id))" class="block text-xs text-muted-foreground">{{ kantor.get(String(row.kantor_id)) }}</span>
        </template>
        <template v-if="props.jenis === 'pesanan-pembelian'" #aksi="{ row }">
          <TombolAksi :ikon="ListChecks" label="Rincian" data-testid="detail-pembelian" @click="pesanan = { id: String(row.pesanan_id), kantorId: String(row.kantor_id) }"/>
        </template>
      </TabelRekaman>
    </KartuData>
  <RincianPembelian v-if="pesanan" jenis="pesanan-pembelian" :id="pesanan.id" :kantor-id="pesanan.kantorId" @tutup="pesanan = null" />
  </HalamanPanel>
</template>
