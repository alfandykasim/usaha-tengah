// `pnpm dev` dari root repo: menyiapkan .env, menyalakan Postgres lokal (Docker), mengisi data contoh, lalu menjalankan
// server Rust (port 3000, migrasi otomatis) dan web Vite (port 5173, hot reload); bila port terpakai, otomatis memakai port kosong berikutnya bersamaan. Ctrl+C menghentikan keduanya.
// Hanya untuk pengembangan; produksi memakai docker/ (lihat docker/README.md).
import { spawn, spawnSync } from 'node:child_process'
import { copyFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs'
import net from 'node:net'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const ENV = join(ROOT, '.env')
const log = (m) => console.log(`\x1b[36m[dev]\x1b[0m ${m}`)
const gagal = (m) => {
  console.error(`\x1b[31m[dev]\x1b[0m ${m}`)
  process.exit(1)
}

// 1. .env: salin dari contoh bila belum ada, dengan bawaan dev (database lokal, login cepat tanpa kata sandi).
if (!existsSync(ENV)) {
  copyFileSync(join(ROOT, '.env.example'), ENV)
  let teks = readFileSync(ENV, 'utf8')
  teks = teks.replace(/^DATABASE_URL=.*$/m, 'DATABASE_URL=postgresql://usaha:usaha@localhost:5432/usaha').replace(/^DEV_LOGIN=.*$/m, 'DEV_LOGIN=1')
  writeFileSync(ENV, teks)
  log('.env dibuat dari .env.example (database lokal, DEV_LOGIN=1)')
}
const env = Object.fromEntries(
  readFileSync(ENV, 'utf8')
    .split('\n')
    .filter((l) => /^[A-Z_]+=/.test(l))
    .map((l) => [l.slice(0, l.indexOf('=')), l.slice(l.indexOf('=') + 1).trim()]),
)
if (!env.DATABASE_URL) gagal('DATABASE_URL di .env kosong.')

// 2. Postgres: bila DATABASE_URL menunjuk mesin ini, pastikan container `usaha-db` berjalan di port itu.
const url = new URL(env.DATABASE_URL)
const lokal = ['localhost', '127.0.0.1'].includes(url.hostname)
const port = Number(url.port || 5432)
const bisaSambung = () =>
  new Promise((ok) => {
    const s = net.connect(port, url.hostname)
    s.once('connect', () => (s.destroy(), ok(true)))
    s.once('error', () => ok(false))
  })
const docker = (...a) => spawnSync('docker', a, { encoding: 'utf8' })
if (lokal && !(await bisaSambung())) {
  if (docker('version').status !== 0) gagal(`Database di port ${port} tidak menyala dan Docker tidak tersedia. Nyalakan Postgres sendiri atau pasang Docker.`)
  const ada = docker('ps', '-a', '--filter', 'name=^usaha-db$', '--format', '{{.Names}}').stdout.trim()
  if (ada) {
    log('menyalakan container usaha-db…')
    const r = docker('start', 'usaha-db')
    if (r.status !== 0) gagal(`Gagal menyalakan usaha-db: ${r.stderr}`)
  } else {
    log(`membuat container usaha-db (postgres:17, port ${port})…`)
    const r = docker('run', '-d', '--name', 'usaha-db', '-p', `${port}:5432`, '-e', `POSTGRES_USER=${decodeURIComponent(url.username)}`, '-e', `POSTGRES_PASSWORD=${decodeURIComponent(url.password)}`, '-e', `POSTGRES_DB=${url.pathname.slice(1)}`, 'postgres:17')
    if (r.status !== 0) gagal(`Gagal membuat usaha-db: ${r.stderr}\nBila port ${port} dipakai proyek lain, ubah port di DATABASE_URL (.env).`)
  }
  for (let i = 0; i < 40 && !(await bisaSambung()); i++) await new Promise((r) => setTimeout(r, 1000))
  if (!(await bisaSambung())) gagal(`Database belum menerima koneksi di port ${port}.`)
  await new Promise((r) => setTimeout(r, 2000)) // Postgres menerima TCP sebelum siap menerima login
}

// 3. Dependensi web (dilewati bila root `pnpm install` sudah menjalankannya) dan data contoh (aman diulang).
if (!existsSync(join(ROOT, 'web', 'node_modules'))) {
  log('memasang dependensi web…')
  if (spawnSync('pnpm', ['--dir', 'web', 'install'], { cwd: ROOT, stdio: 'inherit' }).status !== 0) gagal('pnpm install web gagal.')
}
if (!process.env.SSH_AUTH_SOCK) log('peringatan: ssh-agent tidak aktif; cargo butuh akses ke repo usahaku (dependensi usahaku-protocol) saat pertama kali mengunduh.')
log('mengisi data contoh (seed-dev)…')
const seed = spawnSync('cargo', ['run', '--locked', '-q', '-p', 'usaha-pusat', '--', 'seed-dev'], { cwd: ROOT, stdio: 'inherit' })
if (seed.status !== 0) log('seed-dev gagal (lanjut tanpa data contoh).')

// 4. Port bebas: bila 3000 (server) atau 5173 (web) terpakai, pakai yang kosong berikutnya (+1, +2, …).
const kosong = (p) =>
  new Promise((ok) => {
    const s = net.createServer()
    s.once('error', () => ok(false))
    s.once('listening', () => s.close(() => ok(true)))
    s.listen(p, '0.0.0.0')
  })
const cariPort = async (awal, bukan = -1) => {
  for (let p = awal; p < awal + 50; p++) if (p !== bukan && (await kosong(p))) return p
  gagal(`Tidak ada port kosong dari ${awal} sampai ${awal + 49}.`)
}
const portServer = await cariPort(Number(env.PORT || process.env.PORT) || 3000)
const portWeb = await cariPort(5173, portServer)
if (portServer !== (Number(env.PORT) || 3000)) log(`port server ${env.PORT || 3000} terpakai, memakai ${portServer}`)
if (portWeb !== 5173) log(`port web 5173 terpakai, memakai ${portWeb}`)
process.env.PORT = String(portServer)
process.env.API_TARGET = `http://localhost:${portServer}`

// 5. Server dan web bersamaan, log diberi awalan; Ctrl+C menghentikan keduanya.
const anak = []
const jalankan = (nama, warna, cmd, args) => {
  // detached = grup proses sendiri, supaya menghentikan `cargo run`/`pnpm dev` ikut mematikan anak-anaknya (server, vite).
  const p = spawn(cmd, args, { cwd: ROOT, env: process.env, detached: true })
  anak.push(p)
  const awalan = `\x1b[${warna}m[${nama}]\x1b[0m `
  for (const s of [p.stdout, p.stderr]) s.on('data', (d) => process.stdout.write(d.toString().replace(/^(?=.)/gm, awalan)))
  p.on('exit', (kode) => {
    if (!berhenti) {
      log(`${nama} berhenti (kode ${kode}); menghentikan yang lain.`)
      akhiri(kode ?? 1)
    }
  })
}
let berhenti = false
const akhiri = (kode = 0) => {
  berhenti = true
  for (const p of anak) {
    try {
      process.kill(-p.pid, 'SIGTERM')
    } catch {}
  }
  setTimeout(() => process.exit(kode), 500)
}
process.on('SIGINT', () => akhiri())
process.on('SIGTERM', () => akhiri())
jalankan('server', '33', 'cargo', ['run', '--locked', '-p', 'usaha-pusat'])
jalankan('web', '35', 'pnpm', ['--dir', 'web', 'dev', '--port', String(portWeb), '--strictPort'])
setTimeout(() => log(`web: http://localhost:${portWeb} · server: http://localhost:${portServer} · login cepat: tombol "Masuk sebagai …" (DEV_LOGIN=1)`), 3000)
