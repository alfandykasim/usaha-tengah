<script setup lang="ts">
import { onMounted, ref } from 'vue'
import Lembar from './Lembar.vue'
import { api, rupiah } from '@/lib/api'

// Rincian satu transaksi (kasir, barang, pembayaran) dalam drawer; data dibaca saat dibuka.
interface Struk {
  id: string
  waktu: string
  kasir: string | null
  keterangan: string
  jumlah: number
  batal: boolean
  item: { nama: string; qty: number; harga: number; diskon: number; subtotal: number }[]
  pembayaran: { metode: string; jumlah: number }[]
}
const props = defineProps<{ id: string; kantorId: string }>()
const emit = defineEmits<{ tutup: [] }>()
const struk = ref<Struk>()
const galat = ref('')
onMounted(async () => {
  try {
    struk.value = (await api<{ struk: Struk }>(`/laporan/transaksi/${encodeURIComponent(props.id)}?kantor_id=${props.kantorId}`)).struk
  } catch (e) {
    galat.value = (e as Error).message
  }
})
</script>

<template>
  <Lembar judul="Rincian transaksi" cadangan="[data-testid=detail-struk]" @tutup="emit('tutup')">
    <p v-if="galat" class="text-sm text-destructive" role="alert">{{ galat }}</p>
    <p v-else-if="!struk" class="text-sm text-muted-foreground">Memuat…</p>
    <div v-else class="grid gap-4 text-sm" data-testid="isi-struk">
      <dl class="grid gap-1">
        <div class="flex justify-between"><dt class="text-muted-foreground">Waktu</dt><dd>{{ struk.waktu }}</dd></div>
        <div class="flex justify-between"><dt class="text-muted-foreground">Kasir</dt><dd>{{ struk.kasir || '—' }}</dd></div>
        <div v-if="struk.keterangan" class="flex justify-between"><dt class="text-muted-foreground">Keterangan</dt><dd>{{ struk.keterangan }}</dd></div>
        <div v-if="struk.batal" class="font-medium text-destructive">Transaksi dibatalkan</div>
      </dl>
      <table v-if="struk.item.length" class="tabel">
        <thead><tr><th scope="col">Barang</th><th scope="col" class="text-right">Jml</th><th scope="col" class="text-right">Harga</th><th scope="col" class="text-right">Subtotal</th></tr></thead>
        <tbody>
          <tr v-for="(i, n) in struk.item" :key="n">
            <td>{{ i.nama }}</td><td class="text-right">{{ i.qty }}</td><td class="text-right">{{ rupiah(i.harga) }}</td><td class="text-right">{{ rupiah(i.subtotal) }}</td>
          </tr>
        </tbody>
      </table>
      <p v-else class="text-muted-foreground">Transaksi ini tidak punya rincian barang.</p>
      <div class="flex justify-between border-t pt-2 font-semibold"><span>Total</span><span>{{ rupiah(struk.jumlah) }}</span></div>
      <ul v-if="struk.pembayaran.length" class="grid gap-1">
        <li v-for="(p, n) in struk.pembayaran" :key="n" class="flex justify-between"><span class="capitalize">{{ p.metode || 'Pembayaran' }}</span><span>{{ rupiah(p.jumlah) }}</span></li>
      </ul>
    </div>
  </Lembar>
</template>
