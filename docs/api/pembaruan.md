# Pembaruan aplikasi

Superadmin mengunggah installer UsahaKu per platform dan versi (menu **Pembaruan aplikasi**). Aplikasi UsahaKu yang tersambung ke server ini mengecek versi terbaru dan mengunduhnya dari sini, tanpa lewat GitLab. Pasangan di UsahaKu: `alfandy/usahaku#141`.

Berkas disimpan di folder `PEMBARUAN_DIR` (bawaan `data/pembaruan`; image Docker memakai volume `/data/pembaruan`), metadata di tabel `rilis_aplikasi` (migrasi 0024). Folder itu **tidak** ikut cadangan database; cadangkan volumenya bila perlu.

**Platform** (kunci): `linux-x86_64`, `windows-x86_64`, `darwin-x86_64`, `darwin-aarch64`, `android`. Versi harus `X.Y.Z` (tanpa akhiran `-beta`).

| Metode | Path | Akses | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/pembaruan/{target}/{arch}/{versi_sekarang}` | Publik | Format "dynamic update server" Tauri. Ada versi lebih baru untuk platform itu → `200 { version, notes, pub_date, url, signature, sha256 }` (bukan dibungkus `data`); selain itu `204`. `target` = `linux` / `windows` / `darwin` / `android` (untuk `android`, `arch` diabaikan). Versi dengan akhiran (`0.7.17-beta.1`) dibandingkan angka depannya; versi tak terbaca → `400`. `url` memakai `PUBLIC_URL` (atau header Host bila kosong); rilis link luar → `url` = link itu apa adanya, `sha256` kosong |
| GET | `/pembaruan/berkas/{id}/{nama}` | Publik | Unduh installer (aliran, `Content-Disposition: attachment`). Nama harus sama dengan nama tersimpan, selain itu `404`. Rilis link luar → `302` ke link itu |
| GET | `/admin/pembaruan` | Superadmin | Daftar rilis, versi terbaru dulu: `[{ id, versi, platform, nama, ukuran, sha256, catatan, dibuat, luar, url }]`; `luar: true` → `url` = link luar, `ukuran` 0 |
| POST | `/admin/pembaruan?versi=&platform=&nama=&tanda_tangan=&catatan=` | Superadmin | Badan = isi installer mentah (`application/octet-stream`), maks 400 MB (`413 BERKAS_TERLALU_BESAR`). `nama`: huruf, angka, `.` `-` `_`. `tanda_tangan` (isi berkas `.sig` dari build) **wajib** kecuali `android`. Versi + platform yang sama diganti. Respons `{ id, sha256, ukuran }`. Data salah → `422 DATA_TIDAK_VALID`. Audit `pembaruan.unggah` |
| POST | `/admin/pembaruan/tautan` | Superadmin | JSON `{ versi, platform, url, tanda_tangan, catatan }`: rilis yang berkasnya di tempat lain (GitLab Releases, R2, …). `url` wajib `https://` dan harus langsung mengunduh berkas (link berbagi Google Drive tidak cocok). Aturan `tanda_tangan` sama dengan unggah. Versi + platform yang sama diganti (berkas lama di disk dihapus). Respons `{ id }`. Audit `pembaruan.tautan` |
| DELETE | `/admin/pembaruan/{id}` | Superadmin | Menghapus rilis dan berkasnya. Audit `pembaruan.hapus` |

Tanda tangan dan kunci publik memakai pasangan kunci updater Tauri yang sama dengan rilis GitLab; aplikasi menolak installer yang tanda tangannya tidak cocok dengan kunci publik di dalamnya.
