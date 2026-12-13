# Login web (P3)

Internal (web ↔ server); UsahaKu tidak memakainya. Login dibuat sendiri: hash argon2, sesi di tabel Postgres, cookie HttpOnly.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| POST | `/auth/login` | Publik (rate limit ketat) | Body `email` + `kata_sandi`; sukses → cookie sesi + isi seperti `/auth/saya`. `P3` |
| POST | `/auth/logout` | Sesi | Menghapus sesi. `P3` |
| GET | `/auth/saya` | Sesi | Pengguna aktif: `id`, `email`, `role`, `tenant`, `impersonated_by`. `P3` |

## Aturan

- Kata sandi disimpan sebagai hash **argon2**; teks aslinya tidak pernah disimpan atau dicatat di log.
- Email tidak ada atau kata sandi salah → galat yang sama, `KREDENSIAL_SALAH` (`401`), agar tidak membocorkan akun mana yang ada.
- Percobaan login dibatasi per email: **5 kali gagal dalam 15 menit** → `429` `TERLALU_SERING`; selama terkunci, kata sandi yang benar pun ditolak. Penghitung ada di memori server (hilang saat restart). Selain itu **per alamat IP: 20 permintaan login per menit** (semua percobaan, berhasil atau tidak) → `429` `TERLALU_SERING`, supaya satu alamat tidak bisa menebak banyak akun.
- Cookie: `HttpOnly`, `Secure` di produksi, `SameSite` ketat; sesi berlaku **7 hari**, cookie bernama `sesi`. Sesi disimpan sebagai hash di server sehingga bisa dicabut.
- `/auth/saya` memuat `impersonated_by` bila sesi adalah sesi impersonate, supaya web menampilkan spanduk "Anda melihat sebagai …".
- Tahap awal tanpa email (undangan, lupa kata sandi): akun pemilik dibuat superadmin (lihat `docs/api/admin.md`).
- Body login tidak terbaca → `400` `PERMINTAAN_SALAH`; email/kata sandi kosong atau kata sandi lebih dari 1024 karakter → `422` `DATA_TIDAK_VALID`. Tanpa sesi atau sesi kedaluwarsa/dicabut/akun nonaktif → `401` `SESI_TIDAK_VALID`.
- Akun nonaktif dan email tak dikenal mendapat `KREDENSIAL_SALAH` yang sama dengan kata sandi salah.
- **Akun superadmin pertama** dibuat dari server: `printf '%s\n' "$KATA_SANDI" | usaha-pusat buat-superadmin email@contoh.id` (kata sandi minimal 8 karakter, dibaca dari stdin).
