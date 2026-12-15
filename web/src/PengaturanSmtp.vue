<script setup lang="ts">
import { Alert, Button } from '@idds/vue'
import { onMounted, ref } from 'vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'

interface Smtp { aktif: boolean; notifikasi: boolean; host: string; port: number; mode: string; username: string; ada_kata_sandi: boolean; dari_email: string; dari_nama: string; url_publik: string; enkripsi: boolean }
const emit = defineEmits<{ keluar: [] }>()
const f = ref<Smtp>()
const kataSandi = ref('')
const hapusSandi = ref(false)
const ke = ref('')
const sibuk = ref(false)
const galat = ref('')
const info = ref('')
const hasilUji = ref<{ terkirim: boolean; pesan: string }>()
const PORT_MODE: Record<string, number> = { starttls: 587, ssl: 465, none: 25 }

const tangani = (e: unknown) => ((e as { status?: number }).status === 401 ? emit('keluar') : (galat.value = (e as Error).message))
async function muat() {
  try { f.value = await api<Smtp>('/admin/smtp') } catch (e) { tangani(e) }
}
async function simpan() {
  if (!f.value || sibuk.value) return
  sibuk.value = true
  galat.value = info.value = ''
  const { ada_kata_sandi: _a, enkripsi: _e, ...isi } = f.value
  try {
    await api('/admin/smtp', { method: 'PUT', body: JSON.stringify({ ...isi, kata_sandi: hapusSandi.value ? '' : kataSandi.value || undefined }) })
    info.value = 'Pengaturan SMTP tersimpan.'
    kataSandi.value = ''
    hapusSandi.value = false
    await muat()
  } catch (e) { tangani(e) } finally { sibuk.value = false }
}
async function uji() {
  if (sibuk.value) return
  sibuk.value = true
  galat.value = ''
  hasilUji.value = undefined
  try { hasilUji.value = await api('/admin/smtp/uji', { method: 'POST', body: JSON.stringify({ ke: ke.value }) }) } catch (e) { tangani(e) } finally { sibuk.value = false }
}
onMounted(muat)
</script>

<template>
  <p v-if="!f && !galat" class="text-sm text-muted-foreground">Memuat pengaturan SMTP…</p>
  <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
  <form v-if="f" class="kartu flex flex-col gap-5 p-5" data-testid="form-smtp" @submit.prevent="simpan">
    <div>
      <h2 class="text-lg font-semibold">Email (SMTP)</h2>
      <p class="mt-1 text-sm text-muted-foreground">Dipakai untuk mengirim email atur ulang kata sandi. Berlaku untuk semua tenant.</p>
    </div>
    <label class="flex min-h-11 items-center gap-2 text-sm font-medium"><input v-model="f.aktif" type="checkbox" /> Aktifkan pengiriman email</label>
    <label class="flex min-h-11 items-start gap-2 text-sm"><input v-model="f.notifikasi" type="checkbox" class="mt-1" :disabled="!f.aktif" data-testid="notifikasi-harian" /><span><span class="font-medium">Kirim ringkasan harian (sekitar 07.00 WIB)</span><span class="block text-muted-foreground">Pemilik: barang menipis dan kantor yang belum mengirim data &gt; 24 jam. Superadmin: daftar Perlu perhatian. Tanpa isi, tidak ada email.</span></span></label>
    <div class="grid gap-4 sm:grid-cols-2">
      <Bidang label="Host SMTP" hint="Contoh: smtp.gmail.com"><input v-model="f.host" class="isian" maxlength="253" autocomplete="off" /></Bidang>
      <Bidang label="Keamanan koneksi">
        <select v-model="f.mode" class="isian" aria-label="Keamanan koneksi" @change="f && (f.port = PORT_MODE[f.mode] ?? f.port)">
          <option value="starttls">STARTTLS (port 587)</option>
          <option value="ssl">SSL/TLS (port 465)</option>
          <option value="none">Tanpa enkripsi (port 25, hanya jaringan tepercaya)</option>
        </select>
      </Bidang>
      <Bidang label="Port"><input v-model.number="f.port" type="number" min="1" max="65535" class="isian" required /></Bidang>
      <Bidang label="Nama pengguna"><input v-model="f.username" class="isian" maxlength="254" autocomplete="off" /></Bidang>
      <Bidang label="Kata sandi" :hint="f.ada_kata_sandi ? 'Sudah tersimpan terenkripsi. Kosongkan untuk tidak mengubah.' : 'Disimpan terenkripsi; tidak pernah ditampilkan kembali.'">
        <input v-model="kataSandi" type="password" class="isian" autocomplete="new-password" :disabled="hapusSandi || !f.enkripsi" />
      </Bidang>
      <div v-if="f.ada_kata_sandi" class="flex items-end"><label class="flex min-h-11 items-center gap-2 text-sm"><input v-model="hapusSandi" type="checkbox" /> Hapus kata sandi tersimpan</label></div>
      <Bidang label="Email pengirim" hint="Alamat 'Dari' pada email."><input v-model="f.dari_email" type="email" class="isian" maxlength="254" /></Bidang>
      <Bidang label="Nama pengirim"><input v-model="f.dari_nama" class="isian" maxlength="100" /></Bidang>
      <Bidang label="Alamat web aplikasi" hint="Dipakai pada tautan di email, mis. https://usaha.contoh.id" class="sm:col-span-2"><input v-model="f.url_publik" type="url" class="isian" maxlength="300" /></Bidang>
    </div>
    <p v-if="!f.enkripsi" class="text-sm text-amber-900">Atur KUNCI_ENKRIPSI_SINKRON di server agar kata sandi SMTP bisa disimpan di database.</p>
    <p v-if="info" role="status" class="text-sm text-green-800">{{ info }}</p>
    <div><Button type="submit" :disabled="sibuk">{{ sibuk ? 'Menyimpan…' : 'Simpan' }}</Button></div>
  </form>
  <form v-if="f" class="kartu flex flex-col gap-4 p-5" data-testid="form-uji-smtp" @submit.prevent="uji">
    <div>
      <h2 class="text-lg font-semibold">Kirim email uji</h2>
      <p class="mt-1 text-sm text-muted-foreground">Simpan pengaturan dulu, lalu kirim ke alamat Anda untuk memastikan SMTP berfungsi.</p>
    </div>
    <div class="flex flex-wrap items-end gap-3">
      <Bidang label="Kirim ke" class="min-w-0 flex-1"><input v-model="ke" type="email" required class="isian" /></Bidang>
      <Button type="submit" hierarchy="secondary" :disabled="sibuk">Kirim email uji</Button>
    </div>
    <Alert v-if="hasilUji" :role="hasilUji.terkirim ? 'status' : 'alert'" :variant="hasilUji.terkirim ? 'success' : 'critical'" :message="hasilUji.pesan" />
  </form>
</template>
