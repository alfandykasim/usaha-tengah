<script setup lang="ts">
import { onMounted, ref } from 'vue'
import Lembar from './Lembar.vue'
import { api, rupiah } from '@/lib/api'

// Rincian pembelian atau pesanan pembelian (pemasok dan daftar barang) dalam drawer; data dibaca saat dibuka.
interface Item { nama: string; qty: number; harga: number; subtotal: number; diterima?: number; sisa?: number }
interface Dok { id: string; waktu: string; pemasok: string; catatan: string; total?: number; nomor?: string; status?: string; perkiraan_tiba?: string; item: Item[] }
const props = defineProps<{ jenis: 'pembelian' | 'pesanan-pembelian'; id: string; kantorId: string }>()
const emit = defineEmits<{ tutup: [] }>()
const dok = ref<Dok>()
const galat = ref('')
const pesanan = props.jenis === 'pesanan-pembelian'
onMounted(async () => {
  try {
    const r = await api<Record<string, Dok>>(`/laporan/${props.jenis}/${encodeURIComponent(props.id)}?kantor_id=${props.kantorId}`)
    dok.value = pesanan ? r.pesanan : r.pembelian
  } catch (e) {
    galat.value = (e as Error).message
  }
})
const jumlah = () => dok.value?.total ?? dok.value?.item.reduce((a, i) => a + i.subtotal, 0) ?? 0
</script>

<template>
  <Lembar :judul="pesanan ? 'Rincian pesanan pembelian' : 'Rincian pembelian'" cadangan="[data-testid=detail-pembelian]" @tutup="emit('tutup')">
    <p v-if="galat" class="text-sm text-destructive" role="alert">{{ galat }}</p>
    <p v-else-if="!dok" class="text-sm text-muted-foreground">Memuat…</p>
    <div v-else class="grid gap-4 text-sm" data-testid="isi-pembelian">
      <dl class="grid gap-1">
        <div v-if="dok.nomor" class="flex justify-between"><dt class="text-muted-foreground">Nomor</dt><dd>{{ dok.nomor }}</dd></div>
        <div class="flex justify-between"><dt class="text-muted-foreground">Pemasok</dt><dd>{{ dok.pemasok || '—' }}</dd></div>
        <div class="flex justify-between"><dt class="text-muted-foreground">Waktu</dt><dd>{{ dok.waktu || '—' }}</dd></div>
        <div v-if="dok.status" class="flex justify-between"><dt class="text-muted-foreground">Status</dt><dd>{{ dok.status }}</dd></div>
        <div v-if="dok.perkiraan_tiba" class="flex justify-between"><dt class="text-muted-foreground">Perkiraan tiba</dt><dd>{{ dok.perkiraan_tiba }}</dd></div>
        <div v-if="dok.catatan" class="flex justify-between"><dt class="text-muted-foreground">Catatan</dt><dd>{{ dok.catatan }}</dd></div>
      </dl>
      <table v-if="dok.item.length" class="tabel">
        <thead>
          <tr>
            <th scope="col">Barang</th><th scope="col" class="text-right">Jml</th>
            <template v-if="pesanan"><th scope="col" class="text-right">Diterima</th><th scope="col" class="text-right">Sisa</th></template>
            <th scope="col" class="text-right">Harga</th><th scope="col" class="text-right">Subtotal</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(i, n) in dok.item" :key="n">
            <td>{{ i.nama || '—' }}</td><td class="text-right">{{ i.qty }}</td>
            <template v-if="pesanan"><td class="text-right">{{ i.diterima }}</td><td class="text-right">{{ i.sisa }}</td></template>
            <td class="text-right">{{ rupiah(i.harga) }}</td><td class="text-right">{{ rupiah(i.subtotal) }}</td>
          </tr>
        </tbody>
      </table>
      <p v-else class="text-muted-foreground">Belum ada rincian barang.</p>
      <div class="flex justify-between border-t pt-2 font-semibold"><span>Total</span><span>{{ rupiah(jumlah()) }}</span></div>
    </div>
  </Lembar>
</template>
