<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
import { api } from '@/lib/api'
import { kosong, type Konten } from '@/lib/landing'

const emit = defineEmits<{ keluar: [] }>()
const k = ref<Konten>(kosong())
const pesan = ref('')
const galat = ref('')

// Daftar teks diedit sebagai satu baris per butir.
const baris = (a: string[]) => a.join('\n')
const keBaris = (t: string) => t.split('\n').map((s) => s.trim()).filter(Boolean)

function tangani(e: unknown) {
  if ((e as { status?: number }).status === 401) return emit('keluar')
  galat.value = (e as Error).message
}

onMounted(async () => {
  try {
    k.value = { ...kosong(), ...(await api<Konten>('/landing')) }
  } catch (e) {
    tangani(e)
  }
})

async function simpan() {
  pesan.value = galat.value = ''
  try {
    k.value = await api<Konten>('/admin/landing', { method: 'PUT', body: JSON.stringify(k.value) })
    pesan.value = 'Tersimpan.'
  } catch (e) {
    tangani(e)
  }
}
</script>

<template>
  <section class="flex flex-col gap-3" aria-labelledby="h-landing" data-testid="admin-landing">
    <h2 id="h-landing" class="text-lg font-semibold">Landing page</h2>
    <p class="text-sm text-gray-500">Bidang kosong memakai teks bawaan (judul, subjudul, fitur, langkah) atau menyembunyikan bagian itu (harga, FAQ, kontak).</p>
    <form class="flex flex-col gap-3" @submit.prevent="simpan">
      <input v-model="k.judul" maxlength="120" placeholder="Judul" aria-label="Judul" class="rounded border px-3 py-2" />
      <textarea v-model="k.subjudul" maxlength="300" rows="2" placeholder="Subjudul" aria-label="Subjudul" class="rounded border px-3 py-2"></textarea>
      <div class="grid gap-2 sm:grid-cols-2">
        <input v-model="k.whatsapp" inputmode="numeric" pattern="[0-9]{8,15}" placeholder="WhatsApp (628123…, tanpa +)" aria-label="WhatsApp" class="rounded border px-3 py-2" />
        <input v-model="k.email" type="email" maxlength="120" placeholder="Email kontak" aria-label="Email kontak" class="rounded border px-3 py-2" />
      </div>
      <input v-model="k.footer" maxlength="200" placeholder="Teks footer" aria-label="Footer" class="rounded border px-3 py-2" />
      <textarea :value="baris(k.langkah)" rows="3" placeholder="Langkah cara kerja (satu per baris)" aria-label="Langkah" class="rounded border px-3 py-2" @input="k.langkah = keBaris(($event.target as HTMLTextAreaElement).value)"></textarea>

      <fieldset class="flex flex-col gap-2"><legend class="font-medium">Fitur</legend>
        <div v-for="(f, i) in k.fitur" :key="i" class="grid gap-2 sm:grid-cols-[1fr_2fr_auto]">
          <input v-model="f.judul" maxlength="80" placeholder="Judul fitur" aria-label="Judul fitur" class="rounded border px-3 py-2" />
          <input v-model="f.isi" maxlength="300" placeholder="Isi" aria-label="Isi fitur" class="rounded border px-3 py-2" />
          <Button type="button" variant="outline" @click="k.fitur.splice(i, 1)">Hapus</Button>
        </div>
        <div><Button type="button" variant="outline" :disabled="k.fitur.length >= 12" @click="k.fitur.push({ judul: '', isi: '' })">Tambah fitur</Button></div>
      </fieldset>

      <fieldset class="flex flex-col gap-2"><legend class="font-medium">Paket harga</legend>
        <div v-for="(p, i) in k.paket" :key="i" class="flex flex-col gap-2 rounded border p-3" data-testid="paket">
          <div class="grid gap-2 sm:grid-cols-3">
            <input v-model="p.nama" required maxlength="40" placeholder="Nama paket" aria-label="Nama paket" class="rounded border px-3 py-2" />
            <input v-model="p.harga" required maxlength="40" placeholder="Harga (mis. Rp 150.000)" aria-label="Harga" class="rounded border px-3 py-2" />
            <input v-model="p.periode" maxlength="40" placeholder="per tahun" aria-label="Periode" class="rounded border px-3 py-2" />
          </div>
          <textarea :value="baris(p.fitur)" rows="3" placeholder="Isi paket (satu per baris)" aria-label="Isi paket" class="rounded border px-3 py-2" @input="p.fitur = keBaris(($event.target as HTMLTextAreaElement).value)"></textarea>
          <div class="flex items-center justify-between">
            <label class="flex items-center gap-2 text-sm"><input v-model="p.sorot" type="checkbox" /> Sorot sebagai paling dipilih</label>
            <Button type="button" variant="outline" @click="k.paket.splice(i, 1)">Hapus paket</Button>
          </div>
        </div>
        <div><Button type="button" variant="outline" :disabled="k.paket.length >= 6" @click="k.paket.push({ nama: '', harga: '', periode: '', fitur: [], sorot: false })">Tambah paket</Button></div>
      </fieldset>

      <fieldset class="flex flex-col gap-2"><legend class="font-medium">Pertanyaan umum</legend>
        <div v-for="(f, i) in k.faq" :key="i" class="grid gap-2 sm:grid-cols-[1fr_2fr_auto]">
          <input v-model="f.tanya" required maxlength="150" placeholder="Pertanyaan" aria-label="Pertanyaan" class="rounded border px-3 py-2" />
          <input v-model="f.jawab" required maxlength="600" placeholder="Jawaban" aria-label="Jawaban" class="rounded border px-3 py-2" />
          <Button type="button" variant="outline" @click="k.faq.splice(i, 1)">Hapus</Button>
        </div>
        <div><Button type="button" variant="outline" :disabled="k.faq.length >= 20" @click="k.faq.push({ tanya: '', jawab: '' })">Tambah pertanyaan</Button></div>
      </fieldset>

      <p v-if="galat" role="alert" class="text-sm text-red-600">{{ galat }}</p>
      <p v-if="pesan" role="status" class="text-sm text-green-700">{{ pesan }}</p>
      <div><Button type="submit">Simpan landing</Button></div>
    </form>
  </section>
</template>
