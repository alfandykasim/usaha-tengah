# Profil tenant (P24)

Endpoint internal di bawah `/api/v1`. Server menentukan tenant aktif dari cookie sesi pemilik yang masuk langsung: usaha pertama akun, atau yang dipilih lewat `?usaha=<id>` (`P56`; di luar keanggotaan akun = `403`).

| Metode | Path | Hasil |
| :--- | :--- | :--- |
| GET | `/tenant/profil` | `200` berisi nama usaha dan kontak yang tersimpan. |
| PUT | `/tenant/profil` | `200` berisi profil setelah disimpan. PUT mengganti seluruh profil. |
| GET | `/usaha/ekspor` | Pemilik saja (bukan manajer/impersonate; `?usaha=` untuk akun banyak usaha). Unduhan `data-<nama-usaha>.json`: `{format:"usahaku-ekspor-v1", dibuat, usaha{id,nama}, kantor[], data{<tabel>: [{kantor_id,id,data}]}}`, baris terhapus tidak ikut. Audit `usaha.ekspor`. |

Bentuk isi PUT dan objek `data` pada respons:

```json
{
  "nama": "Toko Contoh",
  "email_kontak": "toko@contoh.id",
  "telepon": "+62 812-3456-7890"
}
```

- **Nama usaha** wajib, 1–120 karakter setelah spasi tepi dipangkas.
- **Email kontak** opsional, maksimal 254 byte, dengan satu `@` dan kedua bagian terisi. Email ini disimpan di profil usaha. Alamat masuk akun tetap sama.
- **Nomor telepon** opsional, maksimal 40 byte, berisi 5–20 angka. Spasi, tanda kurung, tanda hubung, dan satu tanda `+` di depan diterima.
- Isi kontak kosong, `null`, atau tidak dikirim akan menghapus kontak pada PUT. Tenant yang sudah ada mulai dengan kontak `null`.
- Server menolak atribut asing seperti `tenant_id` dengan `400` `PERMINTAAN_SALAH`. Isian tidak valid mendapat `422` `DATA_TIDAK_VALID`.
- Sesi tidak sah atau kedaluwarsa mendapat `401`. Manajer, superadmin, dan sesi **Lihat sebagai** mendapat `403`.
- Perubahan dicatat sebagai `tenant.profil_ubah` dengan ID tenant dan tanpa nilai kontak. Mengirim profil yang sama berulang kali tidak membuat catatan tambahan.
