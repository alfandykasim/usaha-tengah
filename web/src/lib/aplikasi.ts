import { reactive } from 'vue'
import { api } from './api'

// Identitas aplikasi (nama, deskripsi, logo) dari server; bisa diubah superadmin di Pengaturan sistem → Aplikasi.
export const aplikasi = reactive({
  nama: 'UsahaKu',
  deskripsi: '',
  logoUrl: null as string | null,
})

function terapkanKeDokumen() {
  document.title = aplikasi.nama
  let meta = document.querySelector<HTMLMetaElement>('meta[name=description]')
  if (!meta) {
    meta = document.createElement('meta')
    meta.name = 'description'
    document.head.append(meta)
  }
  meta.content = aplikasi.deskripsi
  const ikon = document.querySelector<HTMLLinkElement>('link[rel~=icon]')
  if (ikon) {
    ikon.dataset.asli ??= ikon.href
    ikon.href = aplikasi.logoUrl ?? ikon.dataset.asli
  }
}

export async function muatAplikasi() {
  try {
    const d = await api<{
      nama: string
      deskripsi: string
      logo_url: string | null
    }>('/aplikasi')
    Object.assign(aplikasi, {
      nama: d.nama,
      deskripsi: d.deskripsi,
      logoUrl: d.logo_url,
    })
    terapkanKeDokumen()
  } catch {
    // Server belum siap: tetap memakai nama bawaan.
  }
}
