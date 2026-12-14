// Membuat ulang gambar Panduan (web/public/panduan/*.png) dari tampilan terbaru.
//   BASE=http://localhost:5173 node e2e/panduan-gambar.mjs      (atau: pnpm panduan:gambar)
// Butuh server pengembangan dengan data contoh (`usaha-pusat seed-dev`, DEV_LOGIN=1): akun admin@contoh.id dan pemilik@contoh.id.
// Jalankan setiap tampilan berubah supaya Panduan tidak memperlihatkan layar lama. Halaman Masuk dipotong di atas blok masuk khusus dev.
import { chromium } from 'playwright'

const BASE = process.env.BASE ?? 'http://localhost:5173'
const KELUAR = new URL('../public/panduan/', import.meta.url).pathname
const browser = await chromium.launch()
const baru = async (email, tinggi = 900) => {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: tinggi } })
  if (email) {
    const r = await ctx.request.post(`${BASE}/api/v1/auth/dev/masuk`, { data: { email } })
    if (!r.ok()) throw new Error(`login dev ${email} gagal (${r.status()}): aktifkan DEV_LOGIN=1 dan jalankan seed-dev`)
  }
  return ctx.newPage()
}

let p = await baru(null, 640)
await p.goto(`${BASE}/masuk`, { waitUntil: 'networkidle' })
await p.screenshot({ path: `${KELUAR}masuk.png`, clip: { x: 0, y: 0, width: 1440, height: 575 } })

p = await baru('pemilik@contoh.id', 1000)
await p.goto(`${BASE}/panel/dasbor`, { waitUntil: 'networkidle' })
await p.waitForTimeout(500)
await p.screenshot({ path: `${KELUAR}laporan.png` })
await p.getByRole('button', { name: 'Ganti kata sandi' }).first().click()
await p.waitForTimeout(600)
await p.evaluate(() => document.activeElement?.blur())
await p.screenshot({ path: `${KELUAR}ganti-sandi.png`, clip: { x: 0, y: 0, width: 1440, height: 520 } })

p = await baru('admin@contoh.id', 800)
await p.goto(`${BASE}/panel/tenant`, { waitUntil: 'networkidle' })
await p.waitForTimeout(500)
await p.screenshot({ path: `${KELUAR}superadmin.png` })
await p.getByRole('button', { name: /Lihat sebagai pemilik@contoh.id/ }).first().click()
await p.waitForTimeout(1500)
await p.screenshot({ path: `${KELUAR}lihat-sebagai.png` })

await browser.close()
console.log('gambar Panduan diperbarui di', KELUAR)
