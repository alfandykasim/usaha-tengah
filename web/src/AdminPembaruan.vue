<script setup lang="ts">
import { Trash2 } from '@lucide/vue'
import TombolAksi from './components/TombolAksi.vue'
import { pesanInline } from '@/lib/toast'
import TabelRekaman from './components/TabelRekaman.vue'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import Bidang from './Bidang.vue'
import { Alert, Button } from '@idds/vue'
import { ref } from 'vue'
import { api } from '@/lib/api'
import { konfirmasi } from '@/lib/konfirmasi'
import { useMuat } from '@/lib/muat'

interface Rilis { id: number; versi: string; platform: string; nama: string; ukuran: number; sha256: string; catatan: string; dibuat: string; url: string; luar?: boolean }
const emit = defineEmits<{ keluar: [] }>()
const { data, galat, muat } = useMuat<Rilis[]>(() => '/admin/pembaruan', [], () => emit('keluar'))
const PLATFORM = [['linux-x86_64', 'Linux (AppImage)'], ['windows-x86_64', 'Windows (installer)'], ['android', 'Android (APK)'], ['darwin-aarch64', 'macOS Apple Silicon'], ['darwin-x86_64', 'macOS Intel']] as const
const form = ref({ versi: '', platform: 'linux-x86_64', catatan: '' })
const sumber = ref<'berkas' | 'tautan'>('tautan')
const tautan = ref('')
const berkas = ref<File | null>(null)
const tanda = ref<File | null>(null)
const pesan = ref('')
const kerja = ref(false)
const ukuran = (n: number) => (n >= 1048576 ? `${(n / 1048576).toFixed(1)} MB` : `${Math.ceil(n / 1024)} KB`)
const waktu = (iso: string) => new Date(iso).toLocaleString('id-ID')
const kolom = [
  { label: 'Versi', value: (r: Rilis) => r.versi },
  { label: 'Platform', value: (r: Rilis) => PLATFORM.find(([k]) => k === r.platform)?.[1] ?? r.platform },
  { label: 'Berkas', value: (r: Rilis) => (r.luar ? `${r.nama} (link luar)` : `${r.nama} (${ukuran(r.ukuran)})`) },
  { label: 'Diunggah', value: (r: Rilis) => waktu(r.dibuat) },
]

async function unggah() {
  pesan.value = ''
  const luar = sumber.value === 'tautan'
  if (luar && !/^https:\/\/\S+$/.test(tautan.value.trim())) return (pesan.value = 'Isi link unduhan langsung yang diawali https://.')
  if (!luar && !berkas.value) return (pesan.value = 'Pilih berkas installer.')
  if (form.value.platform !== 'android' && !tanda.value) return (pesan.value = 'Pilih berkas tanda tangan (.sig) untuk desktop.')
  kerja.value = true
  try {
    const sig = tanda.value ? (await tanda.value.text()).trim() : ''
    if (luar) {
      await api('/admin/pembaruan/tautan', { method: 'POST', body: JSON.stringify({ versi: form.value.versi.trim(), platform: form.value.platform, url: tautan.value.trim(), tanda_tangan: sig, catatan: form.value.catatan.trim() }), sukses: `Versi ${form.value.versi} disimpan.` })
    } else if (berkas.value) {
    const q = new URLSearchParams({ versi: form.value.versi.trim(), platform: form.value.platform, nama: berkas.value.name.replace(/[^A-Za-z0-9._-]/g, '_'), tanda_tangan: sig, catatan: form.value.catatan.trim() })
    await api(`/admin/pembaruan?${q}`, { method: 'POST', body: berkas.value, headers: { 'Content-Type': 'application/octet-stream' }, sukses: `Versi ${form.value.versi} diunggah.` })
    }
    tautan.value = ''
    form.value.versi = form.value.catatan = ''
    berkas.value = tanda.value = null
    await muat()
  } catch (e) {
    pesan.value = pesanInline(e)
  } finally {
    kerja.value = false
  }
}

async function hapus(r: Rilis) {
  if (!(await konfirmasi({ judul: 'Hapus rilis?', pesan: `${r.nama} (${r.versi}) tidak bisa diunduh lagi.`, ok: 'Hapus', bahaya: true }))) return
  pesan.value = ''
  try {
    await api(`/admin/pembaruan/${r.id}`, { method: 'DELETE', sukses: 'Rilis dihapus.' })
    await muat()
  } catch (e) {
    pesan.value = pesanInline(e)
  }
}
</script>

<template>
  <HalamanPanel judul="Pembaruan aplikasi" deskripsi="Unggah installer UsahaKu terbaru per platform. Aplikasi yang tersambung ke server ini akan menawarkan pembaruan.">
    <Alert v-if="galat || pesan" role="alert" variant="critical" :message="galat || pesan" />
    <form class="kartu flex flex-col gap-4 p-5" data-testid="form-pembaruan" @submit.prevent="unggah">
      <h2 class="text-lg font-semibold">Tambah versi baru</h2>
      <fieldset class="flex flex-wrap gap-4 text-sm" aria-label="Sumber installer">
        <label class="flex items-center gap-2"><input v-model="sumber" type="radio" value="tautan" /> Link luar (GitLab Releases, R2, …)</label>
        <label class="flex items-center gap-2"><input v-model="sumber" type="radio" value="berkas" /> Unggah ke server ini</label>
      </fieldset>
      <div class="grid gap-4 sm:grid-cols-2">
        <Bidang label="Versi" hint="Format 0.7.18 (tanpa -beta)."><input v-model="form.versi" required pattern="[0-9]+\.[0-9]+\.[0-9]+" aria-label="Versi" class="isian" placeholder="0.7.18" /></Bidang>
        <Bidang label="Platform"><select v-model="form.platform" aria-label="Platform" class="isian"><option v-for="[k, n] in PLATFORM" :key="k" :value="k">{{ n }}</option></select></Bidang>
      </div>
      <Bidang v-if="sumber === 'tautan'" label="Link unduhan" hint="Harus langsung mengunduh berkas (bukan halaman). Google Drive tidak cocok."><input v-model="tautan" type="url" required aria-label="Link unduhan" class="isian" placeholder="https://gitlab.com/…/UsahaKu_0.7.18_amd64.AppImage" /></Bidang>
      <Bidang v-else label="Berkas installer" hint="Linux: .AppImage atau .AppImage.tar.gz; Windows: .exe atau .msi (atau .zip); Android: .apk. Maks 400 MB."><input type="file" required aria-label="Berkas installer" class="isian" @change="berkas = ($event.target as HTMLInputElement).files?.[0] ?? null" /></Bidang>
      <Bidang v-if="form.platform !== 'android'" label="Berkas tanda tangan (.sig)" hint="Dibuat saat build, namanya sama dengan installer ditambah .sig."><input type="file" accept=".sig" aria-label="Berkas tanda tangan" class="isian" @change="tanda = ($event.target as HTMLInputElement).files?.[0] ?? null" /></Bidang>
      <Bidang label="Catatan rilis" hint="Tampil di aplikasi saat ada pembaruan."><textarea v-model="form.catatan" maxlength="1000" rows="3" aria-label="Catatan rilis" class="isian"></textarea></Bidang>
      <div><Button type="submit" :disabled="kerja">{{ kerja ? 'Menyimpan…' : sumber === 'tautan' ? 'Simpan' : 'Unggah' }}</Button></div>
    </form>
    <KartuData :memuat="!data && !galat" :kosong="!!data && !data.length" pesan-kosong="Belum ada rilis yang diunggah.">
      <TabelRekaman data-testid="rilis" resource="rilis-aplikasi" label="rilis aplikasi" judul="Rilis tersedia" :rows="data ?? []" :row-key="(r) => String(r.id)" :columns="kolom">
        <template #aksi="{ row: r }">
          <a :href="r.url" class="mr-2 text-sm underline" download>Unduh</a>
          <TombolAksi :ikon="Trash2" label="Hapus" @click="hapus(r)"/>
        </template>
      </TabelRekaman>
    </KartuData>
  </HalamanPanel>
</template>
