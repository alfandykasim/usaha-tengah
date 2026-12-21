# Rancangan — Antrean OCR plat parkir di Center

Issue #175 · pasangan `alfandy/usahaku#306` (rancangan sisi aplikasi: `dokumen/rancangan-ocr-parkir-online.md` di repo UsahaKu) · **status: usulan, belum disepakati dan belum dikerjakan.** Kontrak endpoint: [docs/api/ocr-plat.md](../docs/api/ocr-plat.md) (draf).

Penanda: **[FAKTA]** dari kode atau dokumen repo ini (dibaca 21 Des 2026). **[USUL]** usulan, belum final. **[TERBUKA]** perlu diputuskan pemilik.

---

## 1. Tujuan dan ruang lingkup

UsahaKu mengizinkan kendaraan masuk parkir **tanpa plat**. Perangkat memotret kendaraan, dan Center membaca plat dari foto itu di latar belakang lewat antrean, lalu perangkat mengambil hasilnya dan mengisi plat. OCR di perangkat tetap ada sebagai cadangan.

Ruang lingkup Center: tabel antrean, tiga endpoint (daftarkan, tanya hasil, status), pekerja pembaca, adaptor mesin baca, pengaturan dan kuota per usaha, dan pembaruan kebijakan privasi.

Di luar ruang lingkup: menyimpan atau menyajikan foto, menampilkan foto parkir di web, membaca foto keluar, dan mengganti mesin OCR di perangkat.

## 2. Fakta di Center yang membentuk rancangan

1. **[FAKTA]** Sinkron ke Center **satu arah** (`docs/api/sinkron.md`: "kantor → pusat"). Hanya `POST /sinkron/push` dan `GET /sinkron/status`; tidak ada endpoint tarik. Jadi hasil OCR tidak bisa dikembalikan lewat sinkron; perlu endpoint baru yang **dipolling perangkat**.
2. **[FAKTA]** Center sudah membaca penyimpanan gambar kantor (`server/src/media.rs`, tabel `penyimpanan_gambar`, migrasi 0026): S3 (AWS SigV4) dan WebDAV, isi dienkripsi AES-256-GCM dengan `KUNCI_ENKRIPSI_SINKRON`, hanya `https`, IP tujuan diperiksa lalu dikunci, tanpa redirect, batas waktu 10 detik, kunci akses **baca saja**. Awalan yang dibaca baru `produk/`; batas objek 400 KB.
3. **[FAKTA]** Kebijakan `docs/api/media.md`: "Center tidak menerima, menyalin, atau menyimpan gambar." `docs/kebijakan-privasi.md` belum menyebut foto.
4. **[FAKTA]** Auth perangkat laporan: `Authorization: Bearer <personal_token>` + `X-Secret-Key` (`/api/v2/sinkron/*`); hanya serial `aktif` dan belum kedaluwarsa. `kantor_id` selalu diambil dari token, bukan dari isi permintaan.
5. **[FAKTA]** Amplop respons: sukses `{ "data": … }`, galat `{ "error": { "kode", "pesan" } }`, `kode` huruf besar bergaris bawah.
6. **[FAKTA]** Aturan portabilitas (`dokumen/planning.md` 3.1): hanya Postgres standar, tanpa SDK vendor, **satu image Docker**, konfigurasi lewat variabel lingkungan. Hosting bisa tier gratis (3.2), jadi **CPU dan memori terbatas**.
7. **[FAKTA]** Tugas latar sudah ada di `server/src/otomatis.rs` (cadangan harian dan peringatan). Pembatas laju hanya per IP untuk rute publik (`batas.rs`). `paket.rs` hanya membatasi jumlah kantor.
8. **[FAKTA]** `server/Cargo.toml` memasang `usahaku-protocol` **0.5.0**; UsahaKu sudah 0.7.x. Tag `protocol-v0.6.0` dan `v0.7.0` belum ada.
9. **[FAKTA]** Aturan "Center lebih dulu": fitur yang bergantung pada Center tidak dirilis di desktop sebelum Center siap dan dideploy (`docs/api/tabel-sinkron.md`).

## 3. Komponen yang diusulkan

```
Perangkat ──POST antrean──► [endpoint] ──► tabel ocr_plat_antrean (status antri)
                                              ▲                │
                                              │ ambil satu     │ SELECT … FOR UPDATE SKIP LOCKED
                                              │                ▼
                                          [pekerja] ──► pembaca objek (media.rs, awalan parkir/) ──► foto di MEMORI
                                              │                                                         │
                                              │◄───────────── adaptor mesin baca (nonaktif | http) ◄────┘
                                              ▼
                                  simpan tebakan + keyakinan, buang foto
Perangkat ──GET hasil────► [endpoint] ──► baca hasil kantor itu saja
```

## 4. Skema database

**[USUL]** Migrasi `0027_ocr_plat.sql` (nama dan nomor menyesuaikan saat dikerjakan):

```sql
-- Antrean pembacaan plat dari foto parkir (#175). Foto TIDAK disimpan di sini; hanya hasil teks.
CREATE TABLE ocr_plat_antrean (
    kantor_id    uuid        NOT NULL REFERENCES kantor (id) ON DELETE CASCADE,
    karcis_id    text        NOT NULL,                 -- id karcis dari aplikasi (UUID teks)
    kunci_objek  text        NOT NULL,                 -- parkir/<karcis>-masuk-<sidik>.img
    status       text        NOT NULL DEFAULT 'antri'
                 CHECK (status IN ('antri', 'dibaca', 'selesai', 'gagal')),
    tebakan      text,                                 -- plat terbaca (rapi), kosong bila gagal
    keyakinan    smallint    CHECK (keyakinan BETWEEN 0 AND 100),
    mesin        text,                                 -- nama dan versi mesin (audit akurasi)
    percobaan    smallint    NOT NULL DEFAULT 0,
    galat        text,                                 -- kode singkat, tanpa isi foto atau alamat
    jadwal       timestamptz NOT NULL DEFAULT now(),   -- paling cepat diproses (untuk jeda ulang)
    dibuat       timestamptz NOT NULL DEFAULT now(),
    diperbarui   timestamptz NOT NULL DEFAULT now(),
    kedaluwarsa  timestamptz NOT NULL,                 -- baris dihapus setelah ini
    PRIMARY KEY (kantor_id, karcis_id)
);
CREATE INDEX ocr_plat_antrean_siap ON ocr_plat_antrean (jadwal) WHERE status = 'antri';
CREATE INDEX ocr_plat_antrean_hasil ON ocr_plat_antrean (kantor_id, diperbarui);

-- Pemakaian bulanan per kantor untuk kuota.
CREATE TABLE ocr_plat_pemakaian (
    kantor_id uuid NOT NULL REFERENCES kantor (id) ON DELETE CASCADE,
    bulan     date NOT NULL,                           -- tanggal 1 bulan itu
    jumlah    integer NOT NULL DEFAULT 0,
    PRIMARY KEY (kantor_id, bulan)
);
```

Pengaturan per tenant: **[USUL]** kolom `tenants.ocr_plat_aktif boolean NOT NULL DEFAULT false` dan `ocr_plat_kuota_bulanan integer` (kosong = tanpa batas). Diubah superadmin (`docs/api/admin.md`).

`kedaluwarsa` **[USUL]**: `selesai`/`gagal` + 7 hari; `antri` yang tak kunjung diproses + 24 jam (lalu jadi `gagal`).

## 5. Pekerja

**[USUL]** Tugas latar di proses yang sama (pola `otomatis.rs`), hidup hanya bila `OCR_MESIN` bukan `nonaktif`.

1. **Ambil:** `UPDATE … SET status='dibaca', percobaan=percobaan+1 WHERE (kantor_id, karcis_id) = (SELECT … WHERE status='antri' AND jadwal<=now() ORDER BY jadwal FOR UPDATE SKIP LOCKED LIMIT 1) RETURNING …`. Postgres standar, aman untuk banyak pekerja.
2. **Baca objek:** pakai pembaca `media.rs`; kunci objek divalidasi ketat (`^parkir/[A-Za-z0-9_-]{1,80}-masuk-[0-9a-f]{16}\.img$`); awalan `parkir/` dibuka **hanya untuk pekerja** dan tetap tidak disajikan ke web; objek ≤400 KB; isi berupa data URL, dipastikan JPEG/PNG/WebP (bukan SVG); didekode **di memori**.
3. **Baca plat:** panggil adaptor mesin (bagian 6); rapikan hasil ke bentuk plat Indonesia dengan aturan yang sama seperti aplikasi (`DM 1234 XY`); simpan `tebakan`, `keyakinan`, `mesin`; status `selesai`. Foto dibuang dari memori.
4. **Gagal:** foto belum ada (`404`), penyimpanan tak terjangkau, atau mesin galat → kembali `antri` dengan `jadwal` mundur (mis. 15 dtk, 1 mnt, 5 mnt); setelah 4 percobaan → `gagal` dengan `galat` berupa kode (`FOTO_TIDAK_ADA`, `PENYIMPANAN_GALAT`, `MESIN_GALAT`, `PLAT_TIDAK_TERBACA`).
5. **Pekerjaan tersangkut:** baris `dibaca` yang `diperbarui`-nya lebih dari 2 menit dikembalikan ke `antri` (pekerja mati di tengah jalan).
6. **Kuota:** dicek saat mendaftarkan (bagian 7), dan pemakaian dihitung saat selesai dibaca.
7. **Konkurensi:** `OCR_PEKERJA` (bawaan 1). Satu foto sekali jalan; tidak menumpuk di memori.

## 6. Mesin baca (adaptor)

**[USUL]** Satu antarmuka `MesinPlat` (`baca(&[u8]) → Tebakan { plat, keyakinan, mesin }`) dengan implementasi yang dipilih lewat variabel lingkungan, supaya image utama tetap ringan (fakta 6):

| `OCR_MESIN` | Perilaku |
| :--- | :--- |
| `nonaktif` (bawaan) | Fitur mati: endpoint menjawab `OCR_TIDAK_AKTIF`, pekerja tidak jalan. |
| `http` | Kirim gambar ke layanan yang alamatnya di `OCR_URL` (mesin terpisah buatan sendiri atau API pihak ketiga), kunci di `OCR_KUNCI`; terima `{ plat, keyakinan }`. Alamat tujuan diperiksa seperti pembaca penyimpanan (https, IP dikunci). |
| `tesseract` | **Opsional**, lewat fitur Cargo, tidak masuk image utama. Dasar pembanding saat uji. |

Pilihan mesin sebenarnya (pustaka pengenal plat sumber terbuka, atau API berbayar) **ditentukan dari uji akurasi** (tahap S0 di bawah). Tidak ada nama pustaka atau penyedia yang dikunci di dokumen ini.

| Variabel | Arti | Bawaan |
| :--- | :--- | :--- |
| `OCR_MESIN` | `nonaktif`, `http`, `tesseract` | `nonaktif` |
| `OCR_URL`, `OCR_KUNCI` | alamat dan kunci mesin `http` | kosong |
| `OCR_PEKERJA` | jumlah pekerja serentak | `1` |
| `OCR_BATAS_DETIK` | batas waktu satu pembacaan | `20` |

Tambahkan ke `.env.example`.

## 7. Endpoint (ringkas; rincian di [docs/api/ocr-plat.md](../docs/api/ocr-plat.md))

| Metode | Path | Fungsi |
| :--- | :--- | :--- |
| GET | `/api/v2/ocr/plat/status` | Apakah fitur aktif untuk kantor ini, kuota sisa |
| POST | `/api/v2/ocr/plat/antrean` | Daftarkan pekerjaan untuk satu karcis (idempoten) |
| GET | `/api/v2/ocr/plat/hasil` | Ambil hasil yang berubah sejak waktu tertentu |

Auth: Personal Token + Secret Key, sama dengan `/api/v2/sinkron/*`. `kantor_id` dari token. **Batas laju per kantor** (baru; pembatas yang ada hanya per IP) mis. 30 pendaftaran per menit, karena satu antrean ramai bisa mendaftarkan banyak foto.

## 8. Kuota dan paket

**[USUL]** Dua lapis: (1) sakelar `tenants.ocr_plat_aktif` (mati bawaan, superadmin yang menyalakan), (2) kuota bulanan opsional per tenant dengan hitungan di `ocr_plat_pemakaian`. Melewati kuota: pendaftaran ditolak `429 KUOTA_OCR_HABIS`; aplikasi jatuh ke OCR di perangkat. **[TERBUKA]** apakah kuota ikut paket langganan (`paket.rs`) atau diatur manual oleh superadmin.

## 9. Privasi dan keamanan

1. Foto dibaca **di memori dan dibuang**; tidak ada kolom, berkas, cadangan, atau log yang memuat isi foto atau alamat penyimpanan.
2. Perlu pembaruan: `docs/api/media.md` ("Center tidak menerima, menyalin, atau menyimpan gambar") ditambah pengecualian bertulis: *pembacaan sementara foto parkir di memori untuk OCR, atas persetujuan pemilik usaha, tanpa penyimpanan*. `docs/kebijakan-privasi.md` ditambah bagian foto kendaraan dan plat.
3. Fitur **mati bawaan** dan hanya untuk usaha yang mengatur penyimpanan gambar dan menyalakannya.
4. Kunci objek divalidasi ketat (anti traversal), awalan `parkir/` hanya untuk pekerja, hasil hanya bisa dibaca kantor pemilik pekerjaan (anti lintas tenant).
5. Hasil `selesai`/`gagal` dihapus otomatis setelah `kedaluwarsa`.
6. Alamat mesin `http` melewati penjagaan yang sama seperti pembaca penyimpanan.
7. **[TERBUKA]** Bila mesin adalah API pihak ketiga: foto keluar dari server sendiri; butuh persetujuan jelas dari pemilik dan pernyataan di kebijakan privasi.

## 10. Prasyarat dan urutan rilis

1. **Penyamaan protokol:** beri tag `protocol-v0.6.0` dan `v0.7.0` di UsahaKu, naikkan pin Center dari 0.5.0, jalankan tes, deploy. Menyentuh juga Issue pasangan `alfandy/usahaku#295` (parkiran ikut sinkron) dan `#281` (jurnal manual); registri `docs/api/tabel-sinkron.md` perlu dibenahi (kini tercatat 0.4.0 dan 52 tabel).
2. **Fitur OCR plat di Center** (dokumen ini), dideploy **sebelum** desktop.
3. Desktop UsahaKu merilis versi yang memakai endpoint ini. Perangkat lama tidak terpengaruh.
4. Bila Center belum menjalankan fitur ini, aplikasi mendapat `OCR_TIDAK_AKTIF` / `404` pada `/status` dan memakai OCR perangkat.

## 11. Tes yang diperlukan

- Tenant A tidak bisa mendaftarkan, melihat, atau membaca hasil pekerjaan tenant B (aturan keamanan Center).
- Idempoten: mendaftarkan karcis yang sama dua kali menghasilkan satu pekerjaan.
- Kunci objek jahat (`../`, awalan lain, sidik salah) ditolak sebelum menyentuh penyimpanan.
- Serial dicabut atau kedaluwarsa → `403`; token salah → `401`.
- Kuota habis → `429`; sakelar mati → `OCR_TIDAK_AKTIF`.
- Pekerja: foto belum ada → ulang dengan jeda lalu `gagal`; pekerja mati di tengah → pekerjaan kembali `antri`; dua pekerja tidak mengambil baris yang sama.
- Tidak ada isi foto di basis data dan log (uji dengan mesin tiruan).
- Hasil kedaluwarsa dihapus.

## 12. Tahap kerja

**[USUL]** Nomor Issue dibuat saat dikerjakan. Ukuran: S kecil, M sedang, L besar.

| Tahap | Isi | Ukuran |
| :--- | :--- | :--- |
| S0 | Uji akurasi mesin dengan 50 sampai 100 foto asli (bersama UsahaKu T0). **Menentukan layak tidaknya** | M |
| S1 | Penyamaan protokol 0.5.0 → 0.7.x dan perbaikan registri tabel sinkron | M |
| S2 | Migrasi, endpoint, pekerja, adaptor `nonaktif`/`http`, batas laju, kuota, `.env.example` | L |
| S3 | Admin: sakelar dan kuota di menu tenant; kebijakan privasi dan `media.md` diperbarui | M |
| S4 | Tes bagian 11, deploy, uji dari ujung ke ujung bersama aplikasi | M |

## 13. Keputusan terbuka

| # | Pertanyaan | Usulan awal |
| :--- | :--- | :--- |
| 1 | Mesin baca: pustaka sendiri (mesin terpisah) atau API berbayar? | Dari hasil S0 |
| 2 | Pengecualian pada kebijakan "tidak menyimpan gambar" untuk pembacaan sementara di memori: disetujui? | Ya, dengan teks tertulis di kebijakan |
| 3 | Kuota ikut paket langganan atau diatur manual? | Manual dulu |
| 4 | Masa simpan hasil teks | 7 hari |
| 5 | Siapa menanggung biaya mesin (server atau API)? | Belum dibahas |
| 6 | Hanya usaha yang mengatur penyimpanan gambar yang mendapat fitur ini? | Ya |
