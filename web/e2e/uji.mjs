// Uji end-to-end di browser nyata (Chromium) terhadap server yang sedang jalan.
//   BASE=http://localhost:3100 SUPER_EMAIL=uji@pusat.id SUPER_SANDI=SandiUji12345 node e2e/uji.mjs
// Biasanya dijalankan lewat `scripts/uji-e2e.sh` (compose produksi sementara). Memakai database kosong: tenant dan akun uji dibuat di sini.
import { createHmac } from 'node:crypto'
import { chromium } from 'playwright'

const BASE = process.env.BASE ?? 'http://localhost:3100'
const EMAIL = process.env.SUPER_EMAIL ?? 'uji@pusat.id'
const SANDI = process.env.SUPER_SANDI ?? 'SandiUji12345'
const hasil = []
const jsGalat = []

async function cek(nama, fn) {
  try {
    await fn()
    hasil.push(['LULUS', nama])
  } catch (e) {
    hasil.push(['GAGAL', `${nama} → ${String(e.message).split('\n')[0]}`])
  }
}
const harus = (kondisi, pesan) => {
  if (!kondisi) throw new Error(pesan)
}

const browser = await chromium.launch()
const baru = async (opsi = {}) => {
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 }, ...opsi })
  const p = await ctx.newPage()
  p.on('pageerror', (e) => jsGalat.push(e.message))
  return { ctx, p }
}
// Kode TOTP (RFC 6238) dari kunci base32 yang tampil di halaman untuk satu langkah 30 detik.
const kodeLangkah = (kunci, langkah) => {
  const abjad = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567'
  const bit = [...kunci].map((c) => abjad.indexOf(c).toString(2).padStart(5, '0')).join('')
  const rahasia = Buffer.from(bit.match(/.{8}/g).map((b) => Number.parseInt(b, 2)))
  const n = Buffer.alloc(8)
  n.writeBigUInt64BE(BigInt(langkah))
  const h = createHmac('sha1', rahasia).update(n).digest()
  return String((h.readUInt32BE(h[19] & 15) & 0x7fffffff) % 1e6).padStart(6, '0')
}
const langkahKini = () => Math.floor(Date.now() / 30000)
// Server menolak kode yang sudah dipakai, jadi tiap login memakai langkah baru (menunggu bila perlu).
let langkahTerpakai = 0
let kunci2fa = ''
const kodeBaru = async () => {
  while (langkahKini() + 1 <= langkahTerpakai) await new Promise((r) => setTimeout(r, 1000))
  langkahTerpakai = langkahKini() + 1
  return kodeLangkah(kunci2fa, langkahTerpakai)
}
const login = async (p, email, sandi) => {
  await p.goto(`${BASE}/masuk`)
  await p.getByLabel('Email').fill(email)
  await p.getByLabel('Kata sandi').fill(sandi)
  await p.getByRole('button', { name: 'Masuk', exact: true }).click()
}

// ── Superadmin ──
const { ctx: ctxA, p } = await baru()
await cek('login salah menampilkan toast galat, login benar berhasil', async () => {
  await login(p, EMAIL, 'salah-salah-1')
  await p.getByText('Email atau kata sandi salah').first().waitFor({ timeout: 5000 })
  harus((await p.locator('form [role=alert]').count()) === 0, 'galat login masih tampil di dalam form')
  await p.getByLabel('Kata sandi').fill(SANDI)
  await p.getByRole('button', { name: 'Masuk', exact: true }).click()
  await p.waitForURL('**/panel/**', { timeout: 8000 })
})
await cek('tambah tenant lewat drawer dan isian wajib divalidasi', async () => {
  await p.goto(`${BASE}/panel/tenant`)
  await p.getByRole('button', { name: 'Tambah tenant' }).click()
  await p.getByRole('button', { name: 'Buat tenant' }).click()
  harus(await p.getByLabel('Nama usaha').evaluate((e) => !e.validity.valid), 'isian wajib tidak divalidasi')
  await p.getByLabel('Nama usaha').fill('Toko Uji')
  await p.getByLabel('Email pemilik').fill('pemilik@uji.id')
  await p.getByLabel('Kata sandi sementara').fill('SementaraUji1')
  await p.getByRole('button', { name: 'Buat tenant' }).click()
  await p.getByRole('cell', { name: 'Toko Uji', exact: true }).waitFor({ timeout: 8000 })
})
await cek('detail tenant: tambah kantor dan buat Personal Token', async () => {
  await p.getByRole('button', { name: 'Kelola Toko Uji' }).click()
  await p.getByText('Sinkron', { exact: true }).first().click()
  await p.getByLabel('Nama kantor baru').fill('Kantor Uji')
  await p.getByRole('button', { name: 'Tambah kantor' }).click()
  await p.getByRole('cell', { name: 'Kantor Uji' }).waitFor({ timeout: 8000 })
  await p.getByLabel('Label token').fill('Token uji')
  await p.getByRole('button', { name: 'Buat Personal Token' }).click()
  await p.getByRole('status').first().waitFor({ timeout: 8000 })
})
await cek('pengguna tenant: cari dan reset kata sandi lewat drawer', async () => {
  await p.goto(`${BASE}/panel/admin-pengguna`)
  await p.getByLabel('Cari email atau nama usaha').fill('pemilik@uji.id')
  await p.getByRole('button', { name: 'Reset kata sandi' }).first().click()
  await p.getByTestId('lembar').waitFor({ timeout: 5000 })
  await p.getByLabel('Kata sandi sementara').fill('ResetUji12345')
  await p.getByTestId('lembar').getByRole('button', { name: /Reset/ }).last().click()
  await p.getByRole('status').first().waitFor({ timeout: 8000 })
})
await cek('audit log: filter berchip dan tab Grafik', async () => {
  await p.goto(`${BASE}/panel/audit`)
  await p.getByRole('button', { name: /^Filter/ }).click()
  await p.locator('[data-testid=lembar] [role=combobox]').first().click() // dropdown pencarian IDDS
  await p.getByRole('option').nth(1).click()
  await p.getByRole('button', { name: 'Terapkan' }).click()
  await p.getByTestId('chip-filter').waitFor({ timeout: 5000 })
  await p.goto(`${BASE}/panel/audit?tab=grafik`)
  await p.getByTestId('grafik').waitFor({ timeout: 5000 })
})
await cek('superadmin: Perlu perhatian, tab SMTP, dan halaman Lupa kata sandi tampil', async () => {
  await p.goto(`${BASE}/panel/perhatian`)
  await p.getByRole('heading', { name: 'Perlu perhatian' }).waitFor({ timeout: 8000 })
  await p.goto(`${BASE}/panel/sistem?tab=smtp`)
  await p.getByText('Kirim email uji').first().waitFor({ timeout: 8000 })
  const tamu = await baru()
  await tamu.p.goto(`${BASE}/lupa-sandi`)
  await tamu.p.getByRole('heading', { name: 'Lupa kata sandi' }).waitFor({ timeout: 8000 })
  await tamu.ctx.close()
})
await cek('landing: panah, seret mouse, simpan, dan urutan bertahan', async () => {
  await p.goto(`${BASE}/panel/landing`)
  for (const n of ['A', 'B', 'C']) {
    await p.getByRole('button', { name: 'Tambah fitur' }).click()
    await p.getByLabel('Judul fitur').last().fill(`Fitur ${n}`)
  }
  await p.getByRole('button', { name: 'Turunkan fitur 1' }).click()
  harus((await p.getByLabel('Judul fitur').nth(0).inputValue()) === 'Fitur B', 'panah tidak menukar urutan')
  await p.getByLabel('Seret untuk memindahkan fitur 1').scrollIntoViewIfNeeded()
  await p.evaluate(() => window.scrollBy(0, -250)) // sisakan ruang di bawah agar baris tujuan dan bilah simpan tidak menutupi
  const bb = await p.getByLabel('Seret untuk memindahkan fitur 1').boundingBox()
  const tj = await p.getByLabel('Judul fitur').nth(1).boundingBox()
  await p.mouse.move(bb.x + bb.width / 2, bb.y + bb.height / 2)
  await p.mouse.down()
  await p.mouse.move(bb.x + 5, bb.y + 5, { steps: 3 })
  await p.mouse.move(tj.x + 40, tj.y + 10, { steps: 15 })
  await p.mouse.up()
  await p.waitForTimeout(500)
  harus((await p.getByLabel('Judul fitur').nth(0).inputValue()) === 'Fitur A', 'seret tidak memindahkan baris')
  await p.getByRole('button', { name: 'Simpan landing' }).click()
  await p.getByText('Tersimpan.', { exact: true }).waitFor({ timeout: 8000 })
  await p.reload()
  await p.getByLabel('Judul fitur').first().waitFor()
  harus((await p.getByLabel('Judul fitur').nth(0).inputValue()) === 'Fitur A', 'urutan tidak tersimpan')
})
await cek('landing: isi paket dipindah antarpaket (mouse)', async () => {
  await p.goto(`${BASE}/panel/landing`)
  for (let i = 0; i < 2; i++) await p.getByRole('button', { name: 'Tambah paket' }).click()
  const paket = p.getByTestId('paket')
  for (let i = 0; i < 2; i++) {
    await paket.nth(i).getByLabel('Nama paket').fill(`Paket ${i + 1}`)
    await paket.nth(i).getByLabel('Harga').fill(`Rp ${i}`)
    await paket.nth(i).getByRole('button', { name: 'Tambah isi' }).click()
    await paket.nth(i).getByRole('textbox', { name: 'Isi paket' }).fill(`Isi paket ${i + 1}`)
  }
  const pegangan = paket.nth(0).getByLabel('Seret untuk memindahkan isi paket 1')
  await pegangan.scrollIntoViewIfNeeded()
  const bb = await pegangan.boundingBox()
  const tj = await paket.nth(1).getByRole('textbox', { name: 'Isi paket' }).boundingBox()
  await p.mouse.move(bb.x + bb.width / 2, bb.y + bb.height / 2)
  await p.mouse.down()
  await p.mouse.move(bb.x + 5, bb.y + 5, { steps: 3 })
  await p.mouse.move(tj.x + 30, tj.y + 10, { steps: 15 })
  await p.mouse.up()
  await p.waitForTimeout(500)
  harus((await paket.nth(0).getByRole('textbox', { name: 'Isi paket' }).count()) === 0, 'isi tidak pindah dari paket 1')
  harus((await paket.nth(1).getByRole('textbox', { name: 'Isi paket' }).count()) === 2, 'isi tidak masuk paket 2')
})
await cek('Sistem & log: status server tampil dan cadangan database bisa diunduh', async () => {
  await p.goto(`${BASE}/panel/sistem-log`)
  await p.getByText('Versi server').first().waitFor({ timeout: 8000 })
  const r = await p.request.get(`${BASE}/api/v1/admin/sistem/cadangan`)
  harus(r.status() === 200, `status cadangan ${r.status()}`)
  const isi = await r.body()
  harus(isi.subarray(0, 5).toString() === 'PGDMP', 'bukan berkas pg_dump')
})
await cek('Lihat sebagai pemilik: spanduk lalu Berhenti', async () => {
  await p.goto(`${BASE}/panel/tenant`)
  await p.getByRole('button', { name: /Lihat sebagai pemilik@uji.id/ }).click()
  await p.getByText(/Anda melihat sebagai/).waitFor({ timeout: 8000 })
  await p.getByRole('button', { name: 'Berhenti' }).click()
  await p.waitForURL('**/panel/tenant', { timeout: 8000 })
})
await ctxA.close()

// ── Pemilik ──
const { ctx: ctxP, p: q } = await baru()
await cek('pemilik masuk dengan sandi hasil reset dan Dasbor tampil', async () => {
  await login(q, 'pemilik@uji.id', 'ResetUji12345')
  await q.waitForURL('**/panel/dasbor', { timeout: 8000 })
  await q.getByText('Pemasukan').first().waitFor({ timeout: 8000 })
})
await cek('pemilik mengganti kata sandi', async () => {
  await q.getByRole('button', { name: 'Keamanan akun' }).first().click()
  await q.getByLabel('Kata sandi lama').fill('ResetUji12345')
  await q.getByLabel('Kata sandi baru', { exact: true }).fill('BaruUji123456')
  await q.getByLabel('Ulangi kata sandi baru').fill('BaruUji123456')
  await q.getByRole('button', { name: 'Simpan', exact: true }).click()
  await q.getByText('Kata sandi diganti').first().waitFor({ timeout: 8000 })
})
await cek('pemilik menyalakan verifikasi dua langkah, lalu masuk meminta kode', async () => {
  await q.getByRole('button', { name: 'Siapkan verifikasi dua langkah' }).click()
  kunci2fa = (await q.getByTestId('kunci-2fa').textContent()).replace(/\s/g, '')
  await q.getByLabel('Kode 6 digit').fill(await kodeBaru())
  await q.getByRole('button', { name: 'Aktifkan', exact: true }).click()
  await q.getByRole('button', { name: 'Matikan verifikasi dua langkah' }).waitFor({ timeout: 8000 })
  const { ctx, p: r } = await baru()
  await login(r, 'pemilik@uji.id', 'BaruUji123456')
  await r.getByLabel('Kode verifikasi').waitFor({ timeout: 8000 })
  harus(!r.url().includes('/panel/'), 'masuk tanpa kode')
  const jendela = [-1, 0, 1, 2].map((g) => kodeLangkah(kunci2fa, langkahKini() + g))
  await r.getByLabel('Kode verifikasi').fill(['111111', '222222', '333333'].find((k) => !jendela.includes(k)))
  await r.getByRole('button', { name: 'Verifikasi', exact: true }).click()
  await r.getByText('Kode verifikasi salah').first().waitFor({ timeout: 5000 })
  await r.getByLabel('Kode verifikasi').fill(await kodeBaru())
  await r.getByRole('button', { name: 'Verifikasi', exact: true }).click()
  await r.waitForURL('**/panel/dasbor', { timeout: 8000 })
  await ctx.close()
})
await cek('semua tab Laporan keuangan terbuka tanpa galat', async () => {
  await q.goto(`${BASE}/panel/keuangan`)
  await q.getByRole('tab').first().waitFor()
  const tabs = await q.getByRole('tab').allTextContents()
  harus(tabs.length >= 10, `tab kurang: ${tabs.length}`)
  for (const t of tabs) {
    await q.getByRole('tab', { name: t, exact: true }).click()
    await q.waitForTimeout(400)
    harus(!(await q.getByRole('alert').count()), `galat di tab ${t}`)
  }
})
for (const [slug, teks] of [['penjualan', 'Belum ada penjualan'], ['kas', 'Kas masuk'], ['stok', 'Cari barang'], ['produk', 'Cari barang'], ['pelanggan', 'Cari pelanggan'], ['data', 'Cari isi'], ['laundry', 'Data laundry'], ['keuangan-data', 'Data keuangan'], ['kantor', 'Daftar kantor'], ['pengguna', 'Daftar pengguna'], ['pengaturan', 'Nama usaha'], ['aplikasi', 'Tampilan'], ['panduan', 'Masuk']]) {
  await cek(`halaman ${slug} tampil tanpa galat`, async () => {
    await q.goto(`${BASE}/panel/${slug}`)
    await q.getByText(teks).first().waitFor({ timeout: 8000 })
    harus(!(await q.getByRole('alert').count()), 'ada alert')
  })
}
await cek('Penjualan: Terapkan filter periode mengubah chip dan URL (filter di URL)', async () => {
  await q.goto(`${BASE}/panel/penjualan`)
  await q.getByRole('button', { name: /^Filter/ }).click()
  await q.getByRole('button', { name: '7 hari' }).click()
  await q.getByRole('button', { name: 'Terapkan' }).click()
  await q.getByText('Periode: 7 hari').first().waitFor({ timeout: 5000 })
  harus(q.url().includes('dari='), 'periode tidak masuk ke URL')
})
await cek('Dasbor: filter 7 hari, chip, Bersihkan semua; tab di URL bertahan setelah muat ulang', async () => {
  await q.goto(`${BASE}/panel/dasbor`)
  await q.getByRole('button', { name: /^Filter/ }).click()
  await q.getByRole('button', { name: '7 hari' }).click()
  await q.getByRole('button', { name: 'Terapkan' }).click()
  await q.getByText(/Periode: 7 hari/).waitFor({ timeout: 5000 })
  await q.getByRole('button', { name: 'Bersihkan semua' }).click()
  await q.getByText('Periode: Bulan ini').waitFor({ timeout: 5000 })
  await q.goto(`${BASE}/panel/keuangan?tab=laundry`)
  await q.getByText('Omzet laundry').first().waitFor({ timeout: 8000 })
  await q.reload()
  await q.getByText('Omzet laundry').first().waitFor({ timeout: 8000 })
})
// Pemilih kolom hanya tampil pada tabel berisi data dan >5 kolom; database uji kosong, jadi diuji di tes unit (AdminCrud.test.ts).
await ctxP.close()

// ── Ponsel dan sentuhan ──
const { ctx: ctxM, p: m } = await baru({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true })
await cek('ponsel: menu bawah dan Dasbor tampil', async () => {
  await login(m, 'pemilik@uji.id', 'BaruUji123456')
  await m.getByLabel('Kode verifikasi').fill(await kodeBaru())
  await m.getByRole('button', { name: 'Verifikasi', exact: true }).click()
  await m.waitForURL('**/panel/dasbor', { timeout: 8000 })
  await m.getByText('Lainnya').first().waitFor({ timeout: 8000 })
  await m.getByText('Lainnya').first().click()
  await m.getByText('Laporan keuangan').first().waitFor({ timeout: 5000 })
})
await ctxM.close()
const { ctx: ctxT, p: t } = await baru({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true })
await cek('ponsel: seret sentuh memindahkan fitur di Landing page', async () => {
  await login(t, EMAIL, SANDI)
  await t.waitForURL('**/panel/**', { timeout: 8000 })
  await t.goto(`${BASE}/panel/landing`)
  await t.getByTestId('bagian-fitur').click()
  await t.getByTestId('lembar').waitFor()
  const nilai = () => t.getByLabel('Judul fitur').evaluateAll((es) => es.map((e) => e.value))
  for (const n of ['X', 'Y']) {
    await t.getByRole('button', { name: 'Tambah fitur' }).click()
    await t.getByLabel('Judul fitur').last().fill(`Fitur ${n}`)
  }
  const awal = await nilai()
  harus(awal.length >= 2, 'butuh dua fitur')
  const h1 = await t.getByLabel('Seret untuk memindahkan fitur 1').boundingBox()
  const h2 = await t.getByLabel('Seret untuk memindahkan fitur 2').boundingBox()
  const cdp = await ctxT.newCDPSession(t)
  const a = { x: h1.x + h1.width / 2, y: h1.y + h1.height / 2 }
  const tj = { x: h2.x + h2.width / 2, y: h2.y + h2.height / 2 }
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [a] })
  for (let i = 1; i <= 8; i++) await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x: a.x, y: a.y + ((tj.y - a.y) * i) / 8 }] })
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
  await t.waitForTimeout(500)
  const akhir = await nilai()
  harus(akhir[0] === awal[1] && akhir[1] === awal[0], `urutan tidak berubah: ${awal} → ${akhir}`)
})
await ctxT.close()
await browser.close()

for (const [status, nama] of hasil) console.log(status.padEnd(6), nama)
console.log(jsGalat.length ? `GALAT JS: ${jsGalat.join(' | ')}` : 'tanpa galat JavaScript di halaman')
const gagal = hasil.filter(([s]) => s === 'GAGAL').length + (jsGalat.length ? 1 : 0)
console.log(gagal ? `${gagal} GAGAL` : `semua ${hasil.length} uji lulus`)
process.exit(gagal ? 1 : 0)
