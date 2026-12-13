<script setup lang="ts">
import { Button } from '@idds/vue'
import { ref } from 'vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'

const props = defineProps<{ tenant: { id: string; nama: string }[] }>()
const emit = defineEmits<{ dibuat: [] }>()
const awal = () => ({ tenant_id: props.tenant[0]?.id ?? '', nama_di_serial: '', berakhir: '', maks_perangkat: 1, catatan: '' })
const form = ref(awal())
const serial = ref('')
const galat = ref('')
const sibuk = ref(false)

const salin = () => navigator.clipboard.writeText(serial.value)

async function buat() {
  if (sibuk.value) return
  sibuk.value = true
  galat.value = ''
  try {
    const hasil = await api<{ serial: string }>('/admin/serial/buat', {
      method: 'POST',
      body: JSON.stringify({ ...form.value, catatan: form.value.catatan || undefined }),
      cache: 'no-store',
    })
    serial.value = hasil.serial
    form.value = awal()
    emit('dibuat')
  } catch (error) {
    galat.value = (error as Error).message
  } finally {
    sibuk.value = false
  }
}
</script>

<template>
  <section class="kartu grid gap-3 p-4 sm:p-6" aria-labelledby="h-buat-serial">
    <h2 id="h-buat-serial" class="text-lg font-semibold">Buat serial baru</h2>
    <p class="text-sm text-muted-foreground">Serial dibuat dan langsung didaftarkan ke tenant. Teks serial hanya tampil sekali: salin lalu berikan ke pelanggan.</p>
    <p v-if="galat" role="alert" class="text-sm text-destructive">{{ galat }}</p>
    <form class="grid gap-3 sm:grid-cols-2" @submit.prevent="buat">
      <Bidang label="Tenant pemilik serial">
        <select v-model="form.tenant_id" required class="isian min-h-11"><option v-for="t in tenant" :key="t.id" :value="t.id">{{ t.nama }}</option></select>
      </Bidang>
      <Bidang label="Nama di serial" hint="Nama usaha yang tampil di aplikasi."><input v-model="form.nama_di_serial" required maxlength="80" class="isian min-h-11" /></Bidang>
      <Bidang label="Berlaku sampai"><input v-model="form.berakhir" type="date" required class="isian min-h-11" /></Bidang>
      <Bidang label="Maksimum perangkat"><input v-model.number="form.maks_perangkat" type="number" min="1" max="1000" required class="isian min-h-11" /></Bidang>
      <Bidang label="Catatan (opsional)" class="sm:col-span-2"><input v-model="form.catatan" class="isian min-h-11" /></Bidang>
      <div><Button type="submit" class="min-h-11" :disabled="sibuk || !tenant.length">Buat serial</Button></div>
    </form>
    <div v-if="serial" class="grid gap-2 rounded-lg border p-3" role="status">
      <Bidang label="Serial baru" hint="Salin sekarang; tidak bisa dilihat lagi."><textarea class="isian" readonly rows="3" :value="serial"></textarea></Bidang>
      <div class="flex gap-2">
        <Button type="button" hierarchy="secondary" @click="salin">Salin serial</Button>
        <Button type="button" hierarchy="secondary" @click="serial = ''">Tutup</Button>
      </div>
    </div>
  </section>
</template>
