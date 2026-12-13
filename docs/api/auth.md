# Login web (P3)

Internal (web ↔ server); UsahaKu tidak memakainya. Login dibuat sendiri: hash argon2, sesi di tabel Postgres, cookie HttpOnly.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| POST | `/auth/login` | Publik (rate limit ketat) | Body `email` + `kata_sandi`; sukses → cookie sesi. `P3` |
| POST | `/auth/logout` | Sesi | Menghapus sesi. `P3` |
| GET | `/auth/saya` | Sesi | Pengguna aktif: `id`, `email`, `role`, `tenant`, `impersonated_by`. `P3` |

## Aturan

- Kata sandi disimpan sebagai hash **argon2**; teks aslinya tidak pernah disimpan atau dicatat di log.
- Email tidak ada atau kata sandi salah → galat yang sama, `KREDENSIAL_SALAH` (`401`), agar tidak membocorkan akun mana yang ada.
- Percobaan login dibatasi (`429`); angkanya ditetapkan di `P3`.
- Cookie: `HttpOnly`, `Secure` di produksi, `SameSite` ketat; masa berlaku sesi ditetapkan di `P3`. Sesi disimpan sebagai hash di server sehingga bisa dicabut.
- `/auth/saya` memuat `impersonated_by` bila sesi adalah sesi impersonate, supaya web menampilkan spanduk "Anda melihat sebagai …".
- Tahap awal tanpa email (undangan, lupa kata sandi): akun pemilik dibuat superadmin (lihat `docs/api/admin.md`).
