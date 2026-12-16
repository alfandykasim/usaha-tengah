<script setup lang="ts">
import { computed } from 'vue'
import GrafikBatang from './components/GrafikBatang.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuStat from './components/KartuStat.vue'
import TabHalaman from './components/TabHalaman.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import FilterLaporan from './FilterLaporan.vue'
import TombolEkspor from './TombolEkspor.vue'
import { Contact, Users } from '@lucide/vue'
import { rupiah } from '@/lib/api'
import { kueri, useMuat } from '@/lib/muat'
import { useFilterUrl, useParam } from '@/lib/rute'

// Analisis pemilik: perbandingan antar kantor, pelanggan, dan prediksi stok habis pada periode filter.
interface Kantor { kantor_id: string; nama: string; penjualan: number; transaksi: number; retur: number; rata_nota: number; persen_retur: number; shift: number; shift_selisih: number; kurang_kas: number }
interface Pelanggan { pelanggan_id: string; nama: string; telepon: string; kunjungan: number; belanja?: number; terakhir: string | null; hari?: number }
interface AnalisisPelanggan { jumlah: number; aktif: number; belanja: number; teratas: Pelanggan[]; tidak_kembali: Pelanggan[] }
interface Barang { produk_id: string; kantor: string; nama: string; satuan: string; stok: number; min_stok: number; terjual: number; per_hari: number; sisa_hari: number }
interface Hasil { kantor?: Kantor[]; pelanggan?: AnalisisPelanggan; barang?: Barang[] }

const TAB = [
  { id: 'kantor', label: 'Antar kantor' },
  { id: 'pelanggan', label: 'Pelanggan' },
  { id: 'stok', label: 'Prediksi stok habis' },
] as const
const emit = defineEmits<{ keluar: [] }>()
const tab = useParam('tab', 'kantor', true)
const f = useFilterUrl()
const { data, galat, muat } = useMuat<Hasil>(() => `/laporan/analisis/${tab.value}?${kueri(f.value)}`, [tab, () => f.value.dari, () => f.value.sampai, () => f.value.kantorId, () => f.value.tenantId], () => emit('keluar'))

const tgl = (s: string | null) => (s ? new Date(`${s}T00:00`).toLocaleDateString('id-ID', { day: 'numeric', month: 'short', year: 'numeric' }) : '—')
// Data tab sebelumnya bisa masih tampil sebentar saat berpindah tab; ambil hanya bidang tab ini.
const kantor = computed(() => (tab.value === 'kantor' ? (data.value?.kantor ?? null) : null))
const pelanggan = computed(() => (tab.value === 'pelanggan' ? (data.value?.pelanggan ?? null) : null))
const barang = computed(() => (tab.value === 'stok' ? (data.value?.barang ?? null) : null))

const kolomKantor = [
  { label: 'Kantor', value: (r: Kantor) => r.nama },
  { label: 'Penjualan', value: (r: Kantor) => rupiah(r.penjualan) },
  { label: 'Nota', value: (r: Kantor) => r.transaksi },
  { label: 'Rata-rata nota', value: (r: Kantor) => rupiah(r.rata_nota) },
  { label: 'Retur', value: (r: Kantor) => `${rupiah(r.retur)} (${r.persen_retur}%)` },
  { label: 'Shift', value: (r: Kantor) => r.shift },
  { label: 'Shift selisih kas', value: (r: Kantor) => r.shift_selisih },
  { label: 'Kas kurang', value: (r: Kantor) => rupiah(r.kurang_kas) },
]
const kolomTeratas = [
  { label: 'Pelanggan', value: (r: Pelanggan) => r.nama },
  { label: 'Telepon', value: (r: Pelanggan) => r.telepon || '—' },
  { label: 'Kunjungan', value: (r: Pelanggan) => r.kunjungan },
  { label: 'Belanja', value: (r: Pelanggan) => rupiah(r.belanja ?? 0) },
  { label: 'Terakhir', value: (r: Pelanggan) => tgl(r.terakhir) },
]
const kolomHilang = [
  { label: 'Pelanggan', value: (r: Pelanggan) => r.nama },
  { label: 'Telepon', value: (r: Pelanggan) => r.telepon || '—' },
  { label: 'Terakhir belanja', value: (r: Pelanggan) => tgl(r.terakhir) },
  { label: 'Tidak kembali', value: (r: Pelanggan) => `${r.hari} hari` },
  { label: 'Total kunjungan', value: (r: Pelanggan) => r.kunjungan },
]
const kolomStok = [
  { label: 'Barang', value: (r: Barang) => r.nama },
  { label: 'Kantor', value: (r: Barang) => r.kantor },
  { label: 'Stok', value: (r: Barang) => `${r.stok} ${r.satuan}` },
  { label: 'Laku per hari', value: (r: Barang) => r.per_hari.toLocaleString('id-ID') },
  { label: 'Perkiraan habis', value: (r: Barang) => (r.sisa_hari === 0 ? 'Sudah habis' : `± ${r.sisa_hari} hari`) },
]
const ekspor = computed(() =>
  kantor.value ? { kolom: kolomKantor, baris: kantor.value } : pelanggan.value ? { kolom: kolomTeratas, baris: pelanggan.value.teratas } : barang.value ? { kolom: kolomStok, baris: barang.value } : null,
)
</script>

<template>
  <HalamanPanel judul="Analisis" deskripsi="Bandingkan kantor, kenali pelanggan setia dan yang lama tidak kembali, dan perkirakan kapan stok habis." :galat="galat">
    <template #tab><TabHalaman v-model="tab" :tabs="TAB" label="Jenis analisis" /></template>
    <template #aksi><TombolEkspor v-if="ekspor" :nama="`analisis-${tab}`" :kolom="ekspor.kolom as never" :baris="ekspor.baris as never" /></template>
    <template #alat><FilterLaporan v-model="f" :muat="muat" /></template>

    <template v-if="kantor">
      <GrafikBatang v-if="kantor.length > 1" judul="Penjualan kasir per kantor" :data="kantor.map((k) => ({ label: k.nama, nilai: k.penjualan }))" :format="rupiah" />
      <TabelRekaman resource="analisis-kantor" label="perbandingan kantor" judul="Perbandingan antar kantor" :rows="kantor" :row-key="(r) => r.kantor_id" :columns="kolomKantor" data-testid="analisis-kantor" />
    </template>

    <template v-else-if="pelanggan">
      <section class="grid grid-cols-2 gap-3 xl:grid-cols-3" aria-label="Ringkasan pelanggan">
        <KartuStat label="Pelanggan terdaftar" :nilai="String(pelanggan.jumlah)" :ikon="Contact" />
        <KartuStat label="Belanja pada periode" :nilai="String(pelanggan.aktif)" :ikon="Users" :keterangan="rupiah(pelanggan.belanja)" />
      </section>
      <TabelRekaman resource="analisis-pelanggan" label="pelanggan teratas" judul="20 pelanggan dengan belanja terbanyak" :rows="pelanggan.teratas" :row-key="(r) => r.pelanggan_id" :columns="kolomTeratas" data-testid="pelanggan-teratas" />
      <TabelRekaman resource="analisis-hilang" label="pelanggan tidak kembali" judul="Lama tidak kembali (lebih dari 30 hari)" :rows="pelanggan.tidak_kembali" :row-key="(r) => r.pelanggan_id" :columns="kolomHilang" data-testid="pelanggan-hilang" />
      <p class="text-sm text-muted-foreground">Umur piutang pelanggan ada di Laporan keuangan → Piutang pelanggan.</p>
    </template>

    <template v-else-if="barang">
      <p class="text-sm text-muted-foreground">Perkiraan = stok sekarang ÷ rata-rata terjual per hari pada periode filter. Hanya barang yang laku pada periode ini.</p>
      <TabelRekaman resource="analisis-stok" label="prediksi stok" judul="Barang yang paling cepat habis" :rows="barang" :row-key="(r) => `${r.kantor}-${r.produk_id}`" :columns="kolomStok" data-testid="prediksi-stok">
        <template #field="{ column, value, row }">
          <span v-if="column === 'Perkiraan habis'" :class="(row as Barang).sisa_hari <= 7 ? 'font-semibold text-red-700' : ''">{{ value }}</span>
          <template v-else>{{ value }}</template>
        </template>
      </TabelRekaman>
    </template>
  </HalamanPanel>
</template>
