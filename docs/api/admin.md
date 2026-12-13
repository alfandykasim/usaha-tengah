# Admin (P4, P9)

Pasangan di UsahaKu: `M22`. Hanya peran `superadmin`.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/admin/tenant` | superadmin | Daftar tenant. `P4` |
| POST | `/admin/tenant` | superadmin | Buat tenant (nama, email pemilik → undangan Supabase Auth). `P4` |
| GET | `/admin/serial-key` | superadmin | Daftar key (filter tenant/status). `P4` |
| POST | `/admin/serial-key` | superadmin | Buat key: tenant, `maks_perangkat` (bawaan 1), catatan. `P4` |
| POST | `/admin/serial-key/:id/cabut` | superadmin | Cabut key (perangkat terikat tidak bisa aktivasi ulang). `P4` |
| GET | `/admin/impersonate-log` | superadmin | Riwayat impersonate: siapa, tenant, kapan. `P9` |

## Aturan

- Format key: `UK-XXXX-XXXX-XXXX` (acak kriptografis, tanpa huruf mirip `0/O`, `1/I`). Key disimpan **ter-hash**; teks aslinya hanya ditampilkan sekali saat dibuat.
- Setiap permintaan yang membawa `X-Impersonate-Tenant` dicatat otomatis (aktor, tenant, path, waktu).
- Mencabut key tidak menghapus data yang sudah tersinkron.
