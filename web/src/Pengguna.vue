<script setup lang="ts">
import DaftarRekaman from './components/DaftarRekaman.vue'
import { Check, Minus } from '@lucide/vue'
import { onMounted, ref } from 'vue'
import Bidang from './Bidang.vue'
import Lembar from './Lembar.vue'
import { useLayout } from '@/lib/layout'
import { Button } from '@idds/vue'
import { api } from '@/lib/api'

interface Pengguna { id: string; email: string; role: 'owner' | 'manajer'; aktif: boolean }

const props = defineProps<{ saya: string }>() // email sendiri: akun sendiri tidak bisa diubah di sini
const emit = defineEmits<{ keluar: [] }>()
const { desktop } = useLayout()
const formulir = ref(false) // mobile: formulir tambah pengguna dibuka di panel
const daftar = ref<Pengguna[]>([])
const galat = ref('')
const info = ref('')
const menyimpan = ref(false)
const memuat = ref(true)
const baru = ref({ email: '', kata_sandi: '', role: 'manajer' })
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
  galat.value = (e as Error).message
}
async function muat() {
  try {
    daftar.value = await api<Pengguna[]>('/pengguna')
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
const kirim = (method: string, path: string, body: unknown) => api(path, { method, body: JSON.stringify(body) })

const tambah = () =>
  jalankan(async () => {
    await kirim('POST', '/pengguna', baru.value)
    baru.value = { email: '', kata_sandi: '', role: 'manajer' }
    formulir.value = false
  }, 'Pengguna ditambahkan. Beri tahu email dan kata sandi sementaranya.')
const ubah = (p: Pengguna, isi: Record<string, unknown>, berhasil: string) => jalankan(() => kirim('PATCH', `/pengguna/${p.id}`, isi), berhasil)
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

onMounted(muat)
</script>

<template>
  <main class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 lg:px-8">
    <header>
      <h1 class="text-2xl font-bold">Pengguna</h1>
      <p class="text-sm text-muted-foreground">Atur siapa yang boleh masuk ke laporan usaha Anda dan apa yang boleh mereka lakukan.</p>
    </header>
    <p v-if="galat" role="alert" class="rounded-lg border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">{{ galat }}</p>
    <p v-if="info" role="status" class="rounded-lg border border-emerald-300 bg-emerald-50 px-3 py-2 text-sm text-emerald-900">{{ info }}</p>

    <section class="kartu flex flex-col gap-3 p-4" aria-labelledby="h-pengguna">
      <h2 id="h-pengguna" class="text-lg font-semibold">Daftar pengguna</h2>
      <p v-if="memuat" role="status" class="text-sm text-muted-foreground">Memuat pengguna…</p>
      <DaftarRekaman data-testid="pengguna" resource="pengguna-tenant" label="pengguna">
        <li v-for="p in daftar" :key="p.id" class="flex flex-col gap-3 rounded-lg border px-4 py-3" :class="!p.aktif && 'opacity-70'">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <span class="flex flex-col">
              <span class="font-medium">{{ p.email }}<span v-if="p.email === props.saya" class="ml-2 text-xs font-normal text-muted-foreground">(Anda)</span></span>
              <span class="text-sm text-muted-foreground">{{ NAMA[p.role] }} · {{ p.aktif ? 'Aktif' : 'Nonaktif' }}</span>
            </span>
            <span v-if="p.email !== props.saya" class="flex flex-wrap items-center gap-2">
              <select :disabled="menyimpan" :value="p.role" :aria-label="`Peran ${p.email}`" class="isian !w-auto" @change="gantiPeran(p, $event)">
                <option value="owner">Pemilik</option>
                <option value="manajer">Manajer</option>
              </select>
              <Button :disabled="menyimpan" class="min-h-11 lg:min-h-0" :size="desktop ? 'sm' : 'md'" hierarchy="secondary" @click="reset = { id: p.id, sandi: '' }">Reset kata sandi</Button>
              <Button :disabled="menyimpan" class="min-h-11 lg:min-h-0" :size="desktop ? 'sm' : 'md'" hierarchy="secondary" @click="gantiStatus(p)">{{ p.aktif ? 'Nonaktifkan' : 'Aktifkan' }}</Button>
            </span>
          </div>
          <form v-if="desktop && reset?.id === p.id" class="flex flex-wrap items-end gap-3" @submit.prevent="simpanSandi(p)">
            <Bidang label="Kata sandi sementara baru" hint="Minimal 8 karakter."><input v-model="reset.sandi" type="password" required minlength="8" autocomplete="new-password" class="isian" /></Bidang>
            <Button :disabled="menyimpan" type="submit">Simpan</Button>
            <Button :disabled="menyimpan" type="button" hierarchy="secondary" @click="reset = null">Batal</Button>
          </form>
        </li>
      </DaftarRekaman>

      <form v-if="desktop" class="grid gap-3 border-t pt-4 sm:grid-cols-3" @submit.prevent="tambah">
        <h3 class="font-medium sm:col-span-3">Tambah pengguna</h3>
        <Bidang label="Email" hint="Dipakai untuk masuk."><input v-model="baru.email" type="email" required aria-label="Email pengguna" class="isian" /></Bidang>
        <Bidang label="Kata sandi sementara" hint="Minimal 8 karakter."><input v-model="baru.kata_sandi" type="password" required minlength="8" autocomplete="new-password" aria-label="Kata sandi pengguna" class="isian" /></Bidang>
        <Bidang label="Peran">
          <select v-model="baru.role" aria-label="Peran pengguna baru" class="isian">
            <option value="manajer">Manajer (hanya lihat laporan)</option>
            <option value="owner">Pemilik (laporan dan pengguna)</option>
          </select>
        </Bidang>
        <div class="sm:col-span-3"><Button :disabled="menyimpan" type="submit">Tambah pengguna</Button></div>
      </form>
      <Button v-if="!desktop" data-testid="buka-tambah-pengguna" class="w-full" @click="formulir = true">Tambah pengguna</Button>
    </section>

    <Lembar v-if="!desktop && formulir" judul="Tambah pengguna" cadangan="[data-testid=buka-tambah-pengguna]" @tutup="formulir = false">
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

    <Lembar v-if="!desktop && reset" judul="Reset kata sandi" @tutup="reset = null">
      <form class="flex flex-col gap-4" @submit.prevent="simpanSandi(daftar.find((x) => x.id === reset?.id)!)">
        <Bidang label="Kata sandi sementara baru" hint="Minimal 8 karakter."><input v-model="reset.sandi" type="password" required minlength="8" autocomplete="new-password" class="isian" /></Bidang>
        <Button :disabled="menyimpan" type="submit" size="lg">Simpan</Button>
      </form>
    </Lembar>

    <section class="kartu overflow-x-auto p-4" aria-labelledby="h-hak" data-testid="matriks">
      <h2 id="h-hak" class="mb-1 text-lg font-semibold">Hak akses per peran</h2>
      <p class="mb-3 text-sm text-muted-foreground">Superadmin melihat laporan melalui menu Lihat sebagai. Akses kasir diatur di aplikasi UsahaKu.</p>
      <table v-if="desktop" class="w-full min-w-[32rem] text-sm [&_td]:py-2 [&_th]:py-2">
        <thead>
          <tr class="border-b text-left"><th class="font-medium">Hak</th><th v-for="[k, n] in KOLOM" :key="k" class="text-center font-medium">{{ n }}</th></tr>
        </thead>
        <tbody>
          <tr v-for="h in HAK" :key="h.nama" class="border-b last:border-0">
            <td>{{ h.nama }}</td>
            <td v-for="[k] in KOLOM" :key="k" class="text-center">
              <Check v-if="h[k]" :size="16" class="mx-auto text-emerald-700" aria-label="Boleh" />
              <Minus v-else :size="16" class="mx-auto text-muted-foreground" aria-label="Tidak boleh" />
            </td>
          </tr>
        </tbody>
      </table>
      <ul v-else class="flex flex-col gap-2">
        <li v-for="h in HAK" :key="h.nama" class="flex flex-col gap-1 rounded-lg border px-3 py-2 text-sm">
          <span class="font-medium">{{ h.nama }}</span>
          <span class="text-muted-foreground">{{ KOLOM.filter(([k]) => h[k]).map(([, n]) => n).join(', ') || 'Tidak ada peran' }}</span>
        </li>
      </ul>
    </section>
  </main>
</template>
