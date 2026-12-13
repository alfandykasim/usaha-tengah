# Admin (P4, P9)

Pasangan di UsahaKu: `M22`. Hanya peran `superadmin`.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/admin/tenant` | superadmin | Daftar tenant. `P4` |
| POST | `/admin/tenant` | superadmin | Buat tenant dan akun pemilik (email + kata sandi sementara). `P4` |
| GET | `/admin/serial-key` | superadmin | Daftar key (filter tenant/status). `P4` |
| POST | `/admin/serial-key` | superadmin | Buat key: tenant, `maks_perangkat` (bawaan 1), catatan. `P4` |
| POST | `/admin/serial-key/:id/cabut` | superadmin | Cabut key (perangkat terikat tidak bisa aktivasi ulang). `P4` |
| GET | `/admin/impersonate-log` | superadmin | Riwayat impersonate: siapa, tenant, kapan. `P9` |

## Aturan

- Format key: `UK-XXXX-XXXX-XXXX` (acak kriptografis, tanpa huruf mirip `0/O`, `1/I`). Key disimpan **ter-hash**; teks aslinya hanya ditampilkan sekali saat dibuat.
- **Impersonate** memakai fitur admin Better Auth: superadmin memilih pemilik sebuah tenant dan mendapat sesi sebagai pemilik itu (bertanda `impersonatedBy`, bawaan 1 jam), lalu bisa berhenti kapan saja. Setiap awal impersonate dicatat (aktor, tenant, waktu). Rute mulai/berhenti dikelola Better Auth di `/api/auth/*`; endpoint di atas hanya menyediakan log.
- Berkas ini **internal** (web ↔ server); UsahaKu tidak memakainya.
- Mencabut key tidak menghapus data yang sudah tersinkron.
