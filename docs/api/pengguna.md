# Pengguna tenant (P23)

Endpoint internal web di bawah `/api/v1`. Semua operasi membutuhkan cookie sesi pemilik (**`owner`**) yang masuk langsung. Server memilih tenant aktif dari keanggotaan pemilik: usaha pertama (urut id), atau usaha yang dipilih lewat query `?usaha=<id>` (`P56`). `usaha` yang bukan keanggotaan akun atau bukan UUID mendapat `403` `DILARANG`; tidak pernah jatuh ke usaha lain. Berlaku untuk semua path di bawah. Manajer, superadmin, dan sesi **Lihat sebagai** mendapat `403` `DILARANG`. Sesi yang hilang, kedaluwarsa, atau dicabut mendapat `401`.

| Metode | Path | Hasil |
| :--- | :--- | :--- |
| GET | `/pengguna` | `200`, daftar akun tenant, termasuk akun nonaktif. Setiap item berisi `id`, `email`, `role`, `aktif`, dan `dibuat_pada` (UTC). |
| POST | `/pengguna` | `201`, membuat akun aktif dengan `email`, `kata_sandi`, dan `role`. Respons berisi `id`, `email`, `role`, dan `aktif`. |
| PATCH | `/pengguna/{id}` | `200`, memperbarui minimal salah satu dari `role`, `aktif` (boolean), atau `kata_sandi`. Respons berisi `id`. |

- `role` menerima `owner` (Pemilik) atau `manajer` (Manajer). Email pada POST dinormalisasi dan harus unik. Kata sandi menerima 8–1024 byte.
- PATCH mengakhiri sesi akun yang diubah. Profil akun sendiri memakai alur [ganti kata sandi](auth.md).
- Target PATCH di luar tenant, akun lintas tenant, atau ID yang tidak ditemukan mendapat `404`. PATCH ke akun sendiri mendapat `409` `TIDAK_BISA_UBAH_DIRI`. Email duplikat mendapat `409` `EMAIL_SUDAH_ADA`.
- JSON yang tidak bisa dibaca mendapat `400`. Nilai peran, email, atau panjang kata sandi yang tidak valid, atau PATCH tanpa perubahan, mendapat `422`.
- Audit mencatat `pengguna.buat` dan `pengguna.ubah` tanpa menyimpan kata sandi.
- Kasir memakai akun lokal di UsahaKu. Matriks hak akses di web bersifat informatif.
