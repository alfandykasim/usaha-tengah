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
await p.getByRole('button', { name: 'Keamanan akun' }).first().click()
await p.waitForTimeout(600)
await p.evaluate(() => document.activeElement?.blur())
await p.screenshot({ path: `${KELUAR}ganti-sandi.png`, clip: { x: 0, y: 0, width: 1440, height: 520 } })
// Langkah pindai QR: QR dan kunci disamarkan supaya gambar Panduan tidak ikut terpindai. Batal tidak mengaktifkan 2FA.
await p.getByTestId('mulai-2fa').click()
const setel = p.getByTestId('setel-2fa')
await setel.waitFor()
await p.getByTestId('dua-langkah').screenshot({ path: `${KELUAR}dua-langkah.png`, mask: [setel.getByRole('img'), p.getByTestId('kunci-2fa')], maskColor: '#d1d5db' })
await setel.getByRole('button', { name: 'Batal' }).click()
await p.goto(`${BASE}/panel/perhatian-usaha`, { waitUntil: 'networkidle' })
await p.waitForTimeout(500)
await p.screenshot({ path: `${KELUAR}perhatian.png` })

p = await baru('admin@contoh.id', 800)
// Hanya tenant data contoh: database dev bisa berisi tenant uji (dengan email sungguhan) yang tidak pantas masuk Panduan.
await p.route('**/api/v1/admin/tenant', async (r) => {
  const res = await r.fetch()
  const json = await res.json()
  json.data = json.data.filter((t) => t.pemilik.some((o) => o.email.endsWith('@contoh.id')))
  await r.fulfill({ response: res, json })
})
await p.goto(`${BASE}/panel/tenant`, { waitUntil: 'networkidle' })
await p.waitForTimeout(500)
await p.screenshot({ path: `${KELUAR}superadmin.png` })
await p.goto(`${BASE}/panel/sistem?tab=aplikasi`, { waitUntil: 'networkidle' })
await p.waitForTimeout(500)
await p.screenshot({ path: `${KELUAR}aplikasi.png` })
await p.goto(`${BASE}/panel/tenant`, { waitUntil: 'networkidle' })
await p.getByRole('button', { name: /Lihat sebagai pemilik@contoh.id/ }).first().click()
await p.waitForTimeout(1500)
await p.screenshot({ path: `${KELUAR}lihat-sebagai.png` })

await browser.close()
console.log('gambar Panduan diperbarui di', KELUAR)
