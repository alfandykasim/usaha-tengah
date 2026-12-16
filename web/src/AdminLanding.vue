<script setup lang="ts">
import { pesanInline } from '@/lib/toast'
import DaftarUrut from './components/DaftarUrut.vue'
import { onMounted, ref } from 'vue'
import Bidang from './Bidang.vue'
import { Button } from '@idds/vue'
import Lembar from './Lembar.vue'
import { useLayout } from '@/lib/layout'
import { api } from '@/lib/api'
import { kosong, type Konten } from '@/lib/landing'

const emit = defineEmits<{ keluar: [] }>()
const { desktop } = useLayout()
const bagian = ref('') // mobile: bagian yang sedang dibuka di panel
const BAGIAN = [['fitur', 'Fitur'], ['paket', 'Paket harga'], ['faq', 'Pertanyaan umum']] as const
const panel = (id: string, judul: string) => (desktop.value ? { class: 'kartu flex flex-col gap-3 p-5' } : { judul, cadangan: `[data-testid=bagian-${id}]`, onTutup: () => (bagian.value = '') })
const k = ref<Konten>(kosong())
const pesan = ref('')
const galat = ref('')

// Daftar teks diedit sebagai satu baris per butir.
const baris = (a: string[]) => a.join('\n')
const keBaris = (t: string) => t.split('\n').map((s) => s.trim()).filter(Boolean)

function tangani(e: unknown) {
  if ((e as { status?: number }).status === 401) return emit('keluar')
  galat.value = pesanInline(e)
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
    k.value = await api<Konten>('/admin/landing', { method: 'PUT', body: JSON.stringify({ ...k.value, paket: k.value.paket.map((p) => ({ ...p, fitur: p.fitur.map((x) => x.trim()).filter(Boolean) })) }), sukses: 'Landing page disimpan.' })
    pesan.value = 'Tersimpan.'
  } catch (e) {
    tangani(e)
  }
}
</script>

<template>
  <div class="flex flex-col gap-5" data-testid="admin-landing">
    <p class="text-sm text-muted-foreground">Susun urutan dengan pegangan seret atau panah; urutan baru tersimpan bersama tombol Simpan landing. Bidang kosong memakai teks bawaan (judul, subjudul, fitur, langkah) atau menyembunyikan bagian itu (harga, FAQ, kontak).</p>
    <form class="flex flex-col gap-5" @submit.prevent="simpan">
      <section class="kartu flex flex-col gap-4 p-5" aria-labelledby="h-teks">
        <h2 id="h-teks" class="text-lg font-semibold">Teks utama</h2>
        <Bidang label="Judul" hint="Judul besar di bagian atas halaman depan."><input v-model="k.judul" maxlength="120" aria-label="Judul" class="isian" /></Bidang>
        <Bidang label="Subjudul"><textarea v-model="k.subjudul" maxlength="300" rows="2" aria-label="Subjudul" class="isian"></textarea></Bidang>
        <Bidang label="Langkah cara kerja" hint="Satu langkah per baris."><textarea :value="baris(k.langkah)" rows="3" aria-label="Langkah" class="isian" @input="k.langkah = keBaris(($event.target as HTMLTextAreaElement).value)"></textarea></Bidang>
        <Bidang label="Teks footer"><input v-model="k.footer" maxlength="200" aria-label="Footer" class="isian" /></Bidang>
      </section>
      <section class="kartu flex flex-col gap-4 p-5" aria-labelledby="h-kontak">
        <h2 id="h-kontak" class="text-lg font-semibold">Kontak</h2>
        <div class="grid gap-4 sm:grid-cols-2">
          <Bidang label="WhatsApp" hint="Format 628123…, tanpa tanda +."><input v-model="k.whatsapp" inputmode="numeric" pattern="[0-9]{8,15}" aria-label="WhatsApp" class="isian" /></Bidang>
          <Bidang label="Email kontak"><input v-model="k.email" type="email" maxlength="120" aria-label="Email kontak" class="isian" /></Bidang>
        </div>
      </section>

      <component :is="desktop ? 'section' : Lembar" v-if="desktop || bagian === 'fitur'" v-bind="panel('fitur', 'Fitur')"><fieldset class="flex flex-col gap-3"><legend class="mb-1 text-lg font-semibold">Fitur</legend>
        <DaftarUrut :items="k.fitur" label="fitur">
          <template #default="{ item: f, i }">
            <div class="grid gap-2 sm:grid-cols-[1fr_2fr_auto]">
              <input v-model="f.judul" maxlength="80" placeholder="Judul fitur" aria-label="Judul fitur" class="isian" />
              <input v-model="f.isi" maxlength="300" placeholder="Isi" aria-label="Isi fitur" class="isian" />
              <Button type="button" hierarchy="secondary" @click="k.fitur.splice(i, 1)">Hapus</Button>
            </div>
          </template>
        </DaftarUrut>
        <div><Button type="button" hierarchy="secondary" :disabled="k.fitur.length >= 12" @click="k.fitur.push({ judul: '', isi: '' })">Tambah fitur</Button></div>
      </fieldset></component>

      <component :is="desktop ? 'section' : Lembar" v-if="desktop || bagian === 'paket'" v-bind="panel('paket', 'Paket harga')"><fieldset class="flex flex-col gap-3"><legend class="mb-1 text-lg font-semibold">Paket harga</legend>
        <DaftarUrut :items="k.paket" label="paket">
          <template #default="{ item: p, i }">
            <div class="flex flex-col gap-2" data-testid="paket">
              <div class="grid gap-2 sm:grid-cols-3">
                <input v-model="p.nama" required maxlength="40" placeholder="Nama paket" aria-label="Nama paket" class="isian" />
                <input v-model="p.harga" required maxlength="40" placeholder="Harga (mis. Rp 150.000)" aria-label="Harga" class="isian" />
                <input v-model="p.periode" maxlength="40" placeholder="per tahun" aria-label="Periode" class="isian" />
              </div>
              <p class="text-sm font-medium">Isi paket <span class="font-normal text-muted-foreground">(seret ke paket lain untuk memindahkan)</span></p>
              <DaftarUrut :items="p.fitur" grup="isi-paket" label="isi paket">
                <template #default="{ i: n }">
                  <input v-model="p.fitur[n]" maxlength="120" placeholder="Isi paket" aria-label="Isi paket" class="isian" />
                </template>
              </DaftarUrut>
              <div class="flex flex-wrap items-center justify-between gap-2">
                <Button type="button" hierarchy="secondary" size="sm" :disabled="p.fitur.length >= 15" @click="p.fitur.push('')">Tambah isi</Button>
                <label class="flex items-center gap-2 text-sm"><input v-model="p.sorot" type="checkbox" /> Sorot sebagai paling dipilih</label>
                <Button type="button" hierarchy="secondary" @click="k.paket.splice(i, 1)">Hapus paket</Button>
              </div>
            </div>
          </template>
        </DaftarUrut>
        <div><Button type="button" hierarchy="secondary" :disabled="k.paket.length >= 6" @click="k.paket.push({ nama: '', harga: '', periode: '', fitur: [], sorot: false })">Tambah paket</Button></div>
      </fieldset></component>

      <component :is="desktop ? 'section' : Lembar" v-if="desktop || bagian === 'faq'" v-bind="panel('faq', 'Pertanyaan umum')"><fieldset class="flex flex-col gap-3"><legend class="mb-1 text-lg font-semibold">Pertanyaan umum</legend>
        <DaftarUrut :items="k.faq" label="pertanyaan">
          <template #default="{ item: f, i }">
            <div class="grid gap-2 sm:grid-cols-[1fr_2fr_auto]">
              <input v-model="f.tanya" required maxlength="150" placeholder="Pertanyaan" aria-label="Pertanyaan" class="isian" />
              <input v-model="f.jawab" required maxlength="600" placeholder="Jawaban" aria-label="Jawaban" class="isian" />
              <Button type="button" hierarchy="secondary" @click="k.faq.splice(i, 1)">Hapus</Button>
            </div>
          </template>
        </DaftarUrut>
        <div><Button type="button" hierarchy="secondary" :disabled="k.faq.length >= 20" @click="k.faq.push({ tanya: '', jawab: '' })">Tambah pertanyaan</Button></div>
      </fieldset></component>

      <div v-if="!desktop" class="flex flex-col gap-2">
        <Button v-for="[id, nama] in BAGIAN" :key="id" type="button" hierarchy="secondary" size="lg" :data-testid="`bagian-${id}`" @click="bagian = id">{{ nama }}</Button>
      </div>

      <p v-if="galat" role="alert" class="text-sm text-red-600">{{ galat }}</p>
      <p v-if="pesan" role="status" class="text-sm text-green-700">{{ pesan }}</p>
      <div class="sticky bottom-0 z-10 -mx-1 flex items-center gap-3 border-t bg-background/95 px-1 py-3 backdrop-blur" :class="!desktop && 'bottom-16'">
        <Button type="submit" :size="desktop ? 'md' : 'lg'" :class="!desktop && 'w-full'">Simpan landing</Button>
      </div>
    </form>
  </div>
</template>
