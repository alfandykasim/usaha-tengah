<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Button } from '@idds/vue'
import Bidang from './Bidang.vue'
import { api } from '@/lib/api'
import { useLayout } from '@/lib/layout'

// Verifikasi dua langkah (TOTP): status dari /auth/saya; mulai → pindai QR → konfirmasi dengan kode.
const emit = defineEmits<{ keluar: [] }>()
const { desktop } = useLayout()
const aktif = ref<boolean | null>(null)
const setel = ref<{ rahasia: string; qr_svg: string } | null>(null)
const kode = ref('')
const mengirim = ref(false)
// Kode cadangan hanya terlihat sekali, tepat setelah dibuat; server menyimpan hash-nya saja.
const cadangan = ref<string[]>([])
const sisa = ref(0)

const gambarQr = computed(() =>
  setel.value ? `data:image/svg+xml;charset=utf-8,${encodeURIComponent(setel.value.qr_svg)}` : '',
)
// Kunci diketik manual bila kamera tidak bisa memindai; dikelompokkan 4 huruf supaya mudah dibaca.
const kunciTeks = computed(() => setel.value?.rahasia.match(/.{1,4}/g)?.join(' ') ?? '')

onMounted(async () => {
  try {
    const saya = await api<{ dua_langkah: boolean; kode_cadangan_sisa?: number }>('/auth/saya')
    aktif.value = saya.dua_langkah
    sisa.value = saya.kode_cadangan_sisa ?? 0
  } catch (e) {
    if ((e as { status?: number }).status === 401) emit('keluar')
  }
})

async function kirim(f: () => Promise<void>) {
  if (mengirim.value) return
  mengirim.value = true
  try {
    await f()
  } catch (e) {
    // Galat lain sudah tampil sebagai toast (api).
    if ((e as { status?: number }).status === 401) emit('keluar')
  } finally {
    mengirim.value = false
  }
}

const mulai = () =>
  kirim(async () => {
    setel.value = await api('/auth/2fa/mulai', { method: 'POST', sukses: false })
    kode.value = ''
  })

const aktifkan = () =>
  kirim(async () => {
    try {
      const hasil = await api<{ kode_cadangan: string[] }>('/auth/2fa/aktifkan', {
        method: 'POST',
        body: JSON.stringify({ kode: kode.value }),
        sukses: 'Verifikasi dua langkah aktif. Sesi di perangkat lain diakhiri.',
      })
      cadangan.value = hasil.kode_cadangan
      sisa.value = hasil.kode_cadangan.length
    } finally {
      kode.value = ''
    }
    aktif.value = true
    setel.value = null
  })

const cadanganBaru = () =>
  kirim(async () => {
    try {
      const hasil = await api<{ kode_cadangan: string[] }>('/auth/2fa/kode-cadangan', {
        method: 'POST',
        body: JSON.stringify({ kode: kode.value }),
        sukses: 'Kode cadangan baru dibuat. Kode lama tidak berlaku lagi.',
      })
      cadangan.value = hasil.kode_cadangan
      sisa.value = hasil.kode_cadangan.length
    } finally {
      kode.value = ''
    }
  })

function unduhCadangan() {
  const a = document.createElement('a')
  a.href = URL.createObjectURL(new Blob([`Kode cadangan verifikasi dua langkah (sekali pakai)\n\n${cadangan.value.join('\n')}\n`], { type: 'text/plain' }))
  a.download = 'kode-cadangan-2fa.txt'
  a.click()
  URL.revokeObjectURL(a.href)
}

const matikan = () =>
  kirim(async () => {
    try {
      await api('/auth/2fa/nonaktifkan', {
        method: 'POST',
        body: JSON.stringify({ kode: kode.value }),
        sukses: 'Verifikasi dua langkah dimatikan.',
      })
    } finally {
      kode.value = ''
    }
    aktif.value = false
  })
</script>

<template>
  <section class="kartu flex flex-col gap-3 p-5" aria-labelledby="judul-2fa" data-testid="dua-langkah">
    <div class="flex flex-wrap items-center gap-2">
      <h2 id="judul-2fa" class="text-lg font-semibold">Verifikasi dua langkah</h2>
      <span v-if="aktif !== null" role="status" :class="['rounded-full px-2 py-0.5 text-xs font-medium', aktif ? 'bg-emerald-100 text-emerald-800' : 'bg-muted text-muted-foreground']">{{ aktif ? 'Aktif' : 'Belum aktif' }}</span>
    </div>
    <p class="text-sm text-muted-foreground">Selain kata sandi, masuk juga meminta kode 6 digit dari aplikasi autentikator di ponsel (Google Authenticator, Microsoft Authenticator, Aegis, dan sejenisnya). Akun tetap aman walau kata sandi diketahui orang lain.</p>

    <div v-if="cadangan.length" class="flex flex-col gap-3 rounded border border-amber-300 bg-amber-50 p-4" data-testid="kode-cadangan">
      <p class="text-sm"><strong>Simpan kode cadangan ini sekarang</strong> (cetak atau simpan di tempat aman). Bila ponsel hilang, masukkan salah satunya di langkah kode saat masuk. Tiap kode hanya bisa dipakai sekali dan tidak akan ditampilkan lagi.</p>
      <ul class="grid grid-cols-2 gap-1 font-mono text-sm sm:grid-cols-5" role="list">
        <li v-for="k in cadangan" :key="k">{{ k }}</li>
      </ul>
      <div class="flex flex-wrap gap-2">
        <Button type="button" hierarchy="secondary" size="sm" @click="unduhCadangan">Unduh .txt</Button>
        <Button type="button" size="sm" data-testid="tutup-cadangan" @click="cadangan = []">Sudah saya simpan</Button>
      </div>
    </div>

    <form v-if="aktif" class="flex flex-col gap-3" @submit.prevent="matikan">
      <p class="text-sm" data-testid="sisa-cadangan">Sisa kode cadangan: <strong>{{ sisa }}</strong><span v-if="sisa <= 3" class="text-amber-700"> — buat kode baru sebelum habis.</span></p>
      <Bidang label="Kode dari aplikasi autentikator" hint="Diperlukan untuk mematikan verifikasi dua langkah atau membuat kode cadangan baru.">
        <input v-model="kode" inputmode="numeric" autocomplete="one-time-code" pattern="[0-9 ]{6,7}" maxlength="7" required aria-label="Kode untuk mematikan" class="isian tracking-widest" />
      </Bidang>
      <div :class="desktop ? 'flex gap-2' : 'flex flex-col gap-2'">
        <Button type="button" :disabled="mengirim || !kode" :size="desktop ? 'md' : 'lg'" data-testid="buat-cadangan" @click="cadanganBaru">Buat kode cadangan baru</Button>
        <Button type="submit" hierarchy="secondary" :disabled="mengirim" :size="desktop ? 'md' : 'lg'">Matikan verifikasi dua langkah</Button>
      </div>
    </form>

    <form v-else-if="setel" class="flex flex-col gap-3" data-testid="setel-2fa" @submit.prevent="aktifkan">
      <ol class="list-decimal pl-5 text-sm leading-relaxed">
        <li>Di aplikasi autentikator, pilih tambah akun lalu pindai kode QR ini.</li>
        <li>Masukkan kode 6 digit yang muncul di aplikasi, lalu tekan <strong>Aktifkan</strong>.</li>
      </ol>
      <img :src="gambarQr" alt="Kode QR untuk aplikasi autentikator" width="200" height="200" class="rounded border bg-white p-2" />
      <p class="text-sm">Tidak bisa memindai? Ketik kunci ini: <code data-testid="kunci-2fa" class="break-all rounded bg-muted px-1 font-mono">{{ kunciTeks }}</code></p>
      <Bidang label="Kode 6 digit">
        <input v-model="kode" inputmode="numeric" autocomplete="one-time-code" pattern="[0-9 ]{6,7}" maxlength="7" required aria-label="Kode 6 digit" class="isian tracking-widest" />
      </Bidang>
      <div :class="desktop ? 'flex gap-2' : 'flex flex-col gap-2'">
        <Button type="submit" :disabled="mengirim" :size="desktop ? 'md' : 'lg'">Aktifkan</Button>
        <Button type="button" hierarchy="secondary" :disabled="mengirim" :size="desktop ? 'md' : 'lg'" @click="setel = null">Batal</Button>
      </div>
    </form>

    <div v-else-if="aktif === false"><Button :disabled="mengirim" :size="desktop ? 'md' : 'lg'" data-testid="mulai-2fa" @click="mulai">Siapkan verifikasi dua langkah</Button></div>
  </section>
</template>
