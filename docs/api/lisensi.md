# Lisensi & aktivasi (P5)

Pasangan di UsahaKu: `M19`.

| Metode | Path | Izin | Keterangan |
| :--- | :--- | :--- | :--- |
| POST | `/aktivasi` | Publik (rate limit ketat) | Menukar serial key dengan token perangkat. `P5` |
| GET | `/lisensi/status` | Perangkat | Status key, sisa slot, kantor terikat. `P5` |
| POST | `/lisensi/lepas` | Perangkat | Melepas perangkat ini dari key (slot kosong lagi). `P5` |

## POST /aktivasi

Permintaan:
```json
{
  "serial_key": "UK-XXXX-XXXX-XXXX",
  "device_id": "uuid-dibuat-aplikasi-sekali",
  "nama_perangkat": "Kasir Depan",
  "platform": "windows|linux|android",
  "kantor_id": "uuid (opsional: gabung ke kantor yang sudah ada)",
  "kantor_nama": "Cabang Pusat (dipakai bila kantor_id kosong → kantor baru)"
}
```
Respons `201`:
```json
{ "data": {
  "token_perangkat": "<jwt>",
  "tenant": { "id": "uuid", "nama": "Warung Maju" },
  "kantor": { "id": "uuid", "nama": "Cabang Pusat" },
  "slot": { "dipakai": 1, "maks": 1 }
} }
```
Galat: `KEY_TIDAK_VALID` (404), `KEY_DICABUT` (403), `SLOT_PENUH` (409), `KANTOR_BUKAN_MILIK_TENANT` (403).

## Aturan

- **Bawaan 1 key = 1 perangkat.** Penjual mengatur `maks_perangkat` per key (lebih dari 1 = key kelompok) di admin.
- `device_id` yang sama mengaktivasi ulang dengan key yang sama → mengembalikan token baru, **tidak** memakai slot kedua.
- Key mengikat perangkat ke **tenant**; data tersinkron mengikuti **kantor** (database), bukan key.
- Token perangkat berlaku panjang (≥ 90 hari) dan diperbarui otomatis oleh `/lisensi/status`. Bila server tidak terjangkau, **aplikasi tetap berjalan penuh** (offline-first); keputusan batas waktu tanpa verifikasi belum ditetapkan (lihat planning, bagian Keputusan terbuka).
