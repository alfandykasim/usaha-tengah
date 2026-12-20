<script setup lang="ts">
import { KeyRound, Power, PowerOff } from '@lucide/vue'
import TombolAksi from './components/TombolAksi.vue'
import { pesanInline } from '@/lib/toast'
import HalamanPanel from './components/HalamanPanel.vue'
import KartuData from './components/KartuData.vue'
import TabelRekaman from './components/TabelRekaman.vue'
import { Check, Minus, Plus } from '@lucide/vue'
import { onMounted, ref, watch } from 'vue'
import PilihUsaha from './components/PilihUsaha.vue'
import { denganUsaha } from '@/lib/usaha'
import { useParam } from '@/lib/rute'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import { useLayout } from '@/lib/layout'
import { Button } from '@idds/vue'
import { api } from '@/lib/api'

interface Pengguna { id: string; email: string; role: 'owner' | 'manajer'; aktif: boolean }

const props = defineProps<{ saya: string; usaha?: { id: string; nama: string }[] }>()
const pilihan = useParam('usaha') // email sendiri: akun sendiri tidak bisa diubah di sini
const emit = defineEmits<{ keluar: [] }>()
const { desktop } = useLayout()
const formulir = ref(false) // mobile: formulir tambah pengguna dibuka di panel
const daftar = ref<Pengguna[]>([])
const galat = ref('')
const info = ref('')
const menyimpan = ref(false)
const memuat = ref(true)
const baru = ref({ email: '', kata_sandi: '', role: 'manajer' })
const kolom = [
  { label: 'Email', value: (p: Pengguna) => p.email },
  { label: 'Peran', value: (p: Pengguna) => NAMA[p.role] },
  { label: 'Status', value: (p: Pengguna) => (p.aktif ? 'Aktif' : 'Nonaktif') },
]
const reset = ref<{ id: string; sandi: string } | null>(null)

const NAMA = { owner: 'Pemilik', manajer: 'Manajer' } as const

// Tampilan dari server (pembatasan sebenarnya ada di endpoint). Kasir login lewat aplikasi UsahaKu, bukan web.
const HAK = [
  { superadmin: false, nama: 'Lihat dasbor, penjualan, kas, stok, kantor', owner: true, manajer: true, kasir: false },
  { superadmin: false, nama: 'Kelola pengguna dan hak akses', owner: true, manajer: false, kasir: false },
  { superadmin: false, nama: 'Ubah profil usaha', owner: true, manajer: false, kasir: false },
  { superadmin: true, nama: 'Ganti kata sandi sendiri', owner: true, manajer: true, kasir: false },
  { superadmin: false, nama: 'Transaksi di aplikasi kasir', owner: false, manajer: false, kasir: true },
  { nama: 'Kelola tenant, serial, audit, dan halaman depan', owner: false, manajer: false, kasir: false, superadmin: true },
  { nama: 'Reset kata sandi pengguna tenant dari pusat', owner: false, manajer: false, kasir: false, superadmin: true },
  { nama: 'Lihat sebagai pemilik', owner: false, manajer: false, kasir: false, superadmin: true },
]
const KOLOM = [['superadmin', 'Superadmin'], ['owner', 'Pemilik'], ['manajer', 'Manajer'], ['kasir', 'Kasir (aplikasi)']] as const

function tangani(e: unknown) {
  if ((e as { status?: number }).status === 401) return emit('keluar')
  galat.value = pesanInline(e)
}
async function muat() {
  try {
    daftar.value = await api<Pengguna[]>(denganUsaha('/pengguna', pilihan.value))
  } catch (e) {
    tangani(e)
  } finally {
    memuat.value = false
  }
}
async function jalankan(aksi: () => Promise<unknown>, berhasil: string) {
  if (menyimpan.value) return
  menyimpan.value = true
  galat.value = info.value = ''
  try {
    await aksi()
    await muat()
    info.value = berhasil
  } catch (e) {
    tangani(e)
  } finally {
    menyimpan.value = false
  }
}
const kirim = (method: string, path: string, body: unknown, sukses: string) => api(denganUsaha(path, pilihan.value), { method, body: JSON.stringify(body), sukses })

const tambah = () =>
  jalankan(async () => {
    await kirim('POST', '/pengguna', baru.value, `Pengguna ${baru.value.email} ditambahkan.`)
    baru.value = { email: '', kata_sandi: '', role: 'manajer' }
    formulir.value = false
  }, 'Pengguna ditambahkan. Beri tahu email dan kata sandi sementaranya.')
const ubah = (p: Pengguna, isi: Record<string, unknown>, berhasil: string) => jalankan(() => kirim('PATCH', `/pengguna/${p.id}`, isi, berhasil), berhasil)
function gantiPeran(p: Pengguna, event: Event) {
  const select = event.target as HTMLSelectElement
  const role = select.value
  select.value = p.role
  if (window.confirm(`Ubah peran ${p.email}? Sesi aktif akun ini akan diakhiri.`)) {
    void ubah(p, { role }, `Peran ${p.email} diubah.`)
  }
}
function gantiStatus(p: Pengguna) {
  if (p.aktif && !window.confirm(`Nonaktifkan ${p.email} dan akhiri sesi aktifnya?`)) return
  void ubah(p, { aktif: !p.aktif }, p.aktif ? `${p.email} dinonaktifkan dan dikeluarkan.` : `${p.email} diaktifkan.`)
}
const simpanSandi = (p: Pengguna) =>
  ubah(p, { kata_sandi: reset.value?.sandi }, `Kata sandi ${p.email} direset; perangkat yang sedang masuk dikeluarkan.`).then(() => {
    if (!galat.value) reset.value = null
  })

watch(pilihan, () => {
  memuat.value = true
  void muat()
})
onMounted(muat)
</script>

<template>
  <HalamanPanel judul="Pengguna" deskripsi="Atur siapa yang boleh masuk ke laporan usaha Anda dan apa yang boleh mereka lakukan." :galat="galat" :info="info">
    <template #aksi><Button :prefix-icon="Plus" data-testid="buka-tambah-pengguna" @click="formulir = true">Tambah pengguna</Button></template>

    <PilihUsaha v-model="pilihan" :usaha="props.usaha ?? []" />
    <KartuData :memuat="memuat" :kosong="!memuat && !daftar.length" pesan-kosong="Belum ada pengguna.">
      <TabelRekaman data-testid="pengguna" resource="pengguna-tenant" label="pengguna" judul="Daftar pengguna" :rows="daftar" :row-key="(p) => p.id" :columns="kolom">
        <template #field="{ row: p, column, value }">
          <span v-if="column === 'Email'" class="font-semibold">{{ value }}<span v-if="p.email === props.saya" class="ml-2 text-xs font-normal text-muted-foreground">(Anda)</span></span>
          <template v-else>{{ value }}</template>
        </template>
        <template #aksi="{ row: p }">
          <template v-if="p.email !== props.saya">
            <select :disabled="menyimpan" :value="p.role" :aria-label="`Peran ${p.email}`" class="isian !w-auto" @change="gantiPeran(p, $event)">
              <option value="owner">Pemilik</option>
              <option value="manajer">Manajer</option>
            </select>
            <TombolAksi :ikon="KeyRound" label="Reset kata sandi" :disabled="menyimpan" @click="reset = { id: p.id, sandi: '' }"/>
            <TombolAksi :ikon="p.aktif ? PowerOff : Power" :label="p.aktif ? 'Nonaktifkan' : 'Aktifkan'" :disabled="menyimpan" @click="gantiStatus(p)"/>
          </template>
        </template>
      </TabelRekaman>
    </KartuData>

    <Lembar v-if="formulir" judul="Tambah pengguna" cadangan="[data-testid=buka-tambah-pengguna]" @tutup="formulir = false">
      <form class="flex flex-col gap-4" @submit.prevent="tambah">
        <Bidang label="Email" hint="Dipakai untuk masuk."><input v-model="baru.email" type="email" required class="isian" /></Bidang>
        <Bidang label="Kata sandi sementara" hint="Minimal 8 karakter."><input v-model="baru.kata_sandi" type="password" required minlength="8" autocomplete="new-password" class="isian" /></Bidang>
        <Bidang label="Peran">
          <select v-model="baru.role" class="isian">
            <option value="manajer">Manajer (hanya lihat laporan)</option>
            <option value="owner">Pemilik (laporan dan pengguna)</option>
          </select>
        </Bidang>
        <Button :disabled="menyimpan" type="submit" size="lg">Tambah pengguna</Button>
      </form>
    </Lembar>

    <Lembar v-if="reset" judul="Reset kata sandi" @tutup="reset = null">
      <form class="flex flex-col gap-4" @submit.prevent="simpanSandi(daftar.find((x) => x.id === reset?.id)!)">
        <Bidang label="Kata sandi sementara baru" hint="Minimal 8 karakter."><input v-model="reset.sandi" type="password" required minlength="8" autocomplete="new-password" class="isian" /></Bidang>
        <Button :disabled="menyimpan" type="submit" size="lg">Simpan</Button>
      </form>
    </Lembar>

    <section class="flex flex-col gap-3" aria-labelledby="h-hak" data-testid="matriks">
      <div>
        <h2 id="h-hak" class="text-lg font-semibold">Hak akses per peran</h2>
        <p class="text-sm text-muted-foreground">Superadmin melihat laporan melalui menu Lihat sebagai. Akses kasir diatur di aplikasi UsahaKu.</p>
      </div>
      <div v-if="desktop" class="kartu overflow-x-auto">
        <table class="tabel min-w-[32rem]">
          <thead><tr><th>Hak</th><th v-for="[k, n] in KOLOM" :key="k" class="text-center">{{ n }}</th></tr></thead>
          <tbody>
            <tr v-for="h in HAK" :key="h.nama">
              <td>{{ h.nama }}</td>
              <td v-for="[k] in KOLOM" :key="k" class="text-center">
                <Check v-if="h[k]" :size="16" class="mx-auto text-emerald-700" aria-label="Boleh" />
                <Minus v-else :size="16" class="mx-auto text-muted-foreground" aria-label="Tidak boleh" />
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <ul v-else class="grid gap-3">
        <li v-for="h in HAK" :key="h.nama" class="kartu flex flex-col gap-1 p-5 text-sm">
          <span class="font-medium">{{ h.nama }}</span>
          <span class="text-muted-foreground">{{ KOLOM.filter(([k]) => h[k]).map(([, n]) => n).join(', ') || 'Tidak ada peran' }}</span>
        </li>
      </ul>
    </section>
  </HalamanPanel>
</template>
