# Identitas aplikasi (nama, deskripsi, logo)

Tampil di halaman Masuk, Landing page, sidebar, judul tab, deskripsi halaman, dan ikon tab. Bawaan: nama `UsahaKu`, tanpa deskripsi, tanpa logo. Diubah superadmin di **Pengaturan sistem → Aplikasi**.

| Metode | Path | Akses | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/aplikasi` | Publik | `{ nama, deskripsi, logo_url }`; `logo_url` null bila belum ada logo, selain itu `/api/v1/aplikasi/logo?v=<versi>` (versi mengubah URL saat logo berganti sehingga cache peramban ikut diperbarui) |
| GET | `/aplikasi/logo` | Publik | Isi gambar dengan `Content-Type` sesuai jenis, `X-Content-Type-Options: nosniff`, dan `Content-Security-Policy: default-src 'none'; sandbox` (SVG yang dibuka langsung tidak bisa menjalankan skrip). `404` bila tidak ada logo |
| PUT | `/admin/aplikasi` | Superadmin | Body `{ nama, deskripsi }`. Nama wajib, maks 60 karakter; deskripsi maks 200; selain itu `422 DATA_TIDAK_VALID`. Audit `aplikasi.ubah` |
| POST | `/admin/aplikasi/logo` | Superadmin | Badan = isi gambar mentah (bukan JSON/multipart). Jenis ditentukan dari isi: PNG, JPEG, WebP, atau SVG, selain itu `422 LOGO_TIDAK_VALID`; maks 512 KB, lebih → `413 LOGO_TERLALU_BESAR`. Audit `aplikasi.logo_ubah` |
| DELETE | `/admin/aplikasi/logo` | Superadmin | Menghapus logo. Audit `aplikasi.logo_hapus` |

Logo disimpan di database (tabel `pengaturan_aplikasi`, migrasi 0017), jadi ikut cadangan database.
