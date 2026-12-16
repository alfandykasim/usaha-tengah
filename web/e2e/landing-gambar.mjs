// Membuat ulang gambar Landing page (web/public/landing/*.png): kartu ringkasan dan grafik omzet Dasbor pemilik.
//   BASE=http://localhost:5173 node e2e/landing-gambar.mjs      (atau: pnpm landing:gambar)
// Butuh server pengembangan dengan data contoh (`usaha-pusat seed-dev`, DEV_LOGIN=1): akun pemilik@contoh.id.
// Logo dan nama aplikasi sengaja tidak ikut supaya gambar tetap cocok bila nama aplikasi diganti. Skala 2 agar tajam di layar rapat.
import { chromium } from 'playwright'

const BASE = process.env.BASE ?? 'http://localhost:5173'
const KELUAR = new URL('../public/landing/', import.meta.url).pathname
const browser = await chromium.launch()
// Layar ponsel dibuat tinggi supaya menu bawah yang menempel tidak menutupi grafik.
for (const [berkas, width, height] of [['dasbor', 1100, 1000], ['dasbor-ponsel', 390, 1100]]) {
  const ctx = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2 })
  const r = await ctx.request.post(`${BASE}/api/v1/auth/dev/masuk`, { data: { email: 'pemilik@contoh.id' } })
  if (!r.ok()) throw new Error(`login dev gagal (${r.status()}): aktifkan DEV_LOGIN=1 dan jalankan seed-dev`)
  const p = await ctx.newPage()
  await p.goto(`${BASE}/panel/dasbor`, { waitUntil: 'networkidle' })
  await p.waitForTimeout(500)
  const atas = await p.getByTestId('ringkasan').boundingBox()
  const bawah = await p.getByTestId('tren').boundingBox()
  const tepi = 16
  await p.screenshot({
    path: `${KELUAR}${berkas}.png`,
    clip: { x: atas.x - tepi, y: atas.y - tepi, width: atas.width + 2 * tepi, height: bawah.y + bawah.height - atas.y + 2 * tepi },
  })
  await ctx.close()
}
await browser.close()
console.log('gambar Landing diperbarui di', KELUAR)
