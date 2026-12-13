# Admin (P4, P9)

Pasangan di UsahaKu: `M19`, `M22`. Hanya peran `superadmin`. Berkas ini **internal** (web ↔ server); UsahaKu tidak memakainya.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| GET | `/admin/tenant` | superadmin | Daftar tenant. `P4` |
| POST | `/admin/tenant` | superadmin | Buat tenant dan akun pemilik (email + kata sandi sementara). `P4` |
| GET | `/admin/serial` | superadmin | Daftar serial terdaftar (filter tenant/status). `P4` |
| POST | `/admin/serial` | superadmin | Daftarkan serial ke tenant: `tenant_id`, `serial`, `maks_perangkat` (bawaan 1), `catatan`. Bila penerbitan di web diputuskan (planning bagian 8, nomor 1), body boleh berisi `nama` + `berakhir` sebagai ganti `serial`. `P4` |
| POST | `/admin/serial/:id/cabut` | superadmin | Cabut serial (perangkat terikat tidak bisa aktivasi ulang). `P4` |
| POST | `/admin/impersonate` | superadmin | Body `user_id` (pemilik tenant) → sesi baru sebagai pemilik itu, bertanda `impersonated_by`, berlaku 1 jam. Dicatat. `P9` |
| POST | `/admin/impersonate/berhenti` | sesi impersonate | Kembali ke sesi superadmin. `P9` |
| GET | `/admin/impersonate-log` | superadmin | Riwayat impersonate: siapa, tenant, kapan. `P9` |

## Aturan

- Server hanya menyimpan **hash** serial dan metadatanya (nama di serial, tanggal berakhir); teks serial tidak disimpan setelah didaftarkan.
- Mencabut serial tidak menghapus data yang sudah tersinkron.
- Target impersonate hanya akun `owner`; superadmin tidak bisa meng-impersonate superadmin lain.
- Setiap awal impersonate dicatat otomatis (aktor, tenant, waktu).
