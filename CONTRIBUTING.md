# Panduan Kontribusi (CONTRIBUTING.md) — UsahaCentrall

Alur wajib: **Issue → branch → commit → Merge Request (MR) → merge → catat**. Remote GitLab. Berlaku untuk manusia maupun agen AI.

## 1. Branch

| Branch | Peran | Aturan |
| :--- | :--- | :--- |
| `main` | Satu-satunya branch utama; target MR; rilis di-tag `vX.Y.Z` dari sini | Jangan commit langsung (kecuali commit awal repo). |

Nama branch (dari `main` terbaru):

- `feat/<no-issue>-<id>-<slug>` — fitur, mis. `feat/3-p4-serial-key`
- `fix/<no-issue>-<slug>` — perbaikan bug
- `docs/<no-issue>-<slug>` — dokumen/kontrak saja
- `refactor/<no-issue>-<slug>`, `chore/<no-issue>-<slug>`, `hotfix/<no-issue>-<slug>`

```mermaid
flowchart LR
    I["Issue (ID ROADMAP)"] --> B["Branch dari main"]
    B --> C["Kode + tes + kontrak API"]
    C --> M["MR ke main"]
    M -->|revisi| C
    M -->|lulus| D["Merge → Issue tertutup"]
    D -->|siap rilis| R["Tag vX.Y.Z"]
```

## 2. Issue

Template: `.gitlab/issue_templates/Fitur.md`, `Bug.md`. Issue dibuat **sebelum** file diubah. 1 Issue = 1 butir ROADMAP. Judul: `<ID> — <nama>`. Kriteria selesai berupa daftar cek yang bisa dibuktikan.

**Perubahan lintas repo:** bila menyentuh kontrak, buat Issue pasangan di [UsahaKu](https://gitlab.com/alfandy/usahaku) dan saling sebut dengan referensi lintas proyek GitLab (`alfandy/usahaku#<no>` di sini, `alfandy/usaha-tengah#<no>` di sana) di deskripsi Issue dan MR. Kontrak disetujui di repo ini dulu, baru UsahaKu mengikuti.

## 3. Commit (Conventional Commits, bahasa Indonesia)

```
<jenis>(<modul>): <ringkasan>
```

- Jenis: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`
- Modul: `lisensi`, `sinkron`, `laporan`, `admin`, `auth`, `db`, `web`, `server`, `deploy`, `kontrak`, `protokol`
- Contoh: `feat(lisensi): aktivasi perangkat dengan serial key (P5)`

## 4. Merge Request

Template: `.gitlab/merge_request_templates/Default.md`.

```bash
glab mr create --target-branch main --title "feat(lisensi): ..." --description "Closes #3"
```

- Target `main`; deskripsi wajib `Closes #<no-issue>`.
- Revisi di **branch yang sama**; tulis komentar laporan revisi di MR.
- Rilis: tag `vX.Y.Z` dari `main`.

## 5. Dokumen yang ikut diperbarui (di MR yang sama)

| Perubahan | Perbarui |
| :--- | :--- |
| Fitur/perbaikan apa pun | `CHANGELOG.md` (`## Belum dirilis`) |
| Tambah/ubah endpoint | `docs/api/<modul>.md` (+ indeks di `API-CONTRACT.md` bila modul baru) |
| Perubahan tabel | Berkas migrasi SQL + `dokumen/planning.md` bagian skema |
| Butir ROADMAP selesai | Centang di `ROADMAP.md` |
| Perubahan yang merusak kontrak | Naikkan versi API dan beri tahu repo UsahaKu lewat Issue pasangan |

## 6. Checklist sebelum minta review

- [ ] Branch dari `main`, MR ke `main`, ada `Closes #<no>`.
- [ ] `cargo test` dan `cargo clippy -- -D warnings` lulus (setelah `P1`); tes web bila menyentuh `web/`.
- [ ] Kontrak API (`docs/api/`) cocok dengan kode.
- [ ] Tidak ada rahasia di commit (`.env` tidak ikut).
- [ ] Dokumen di bagian 5 sudah diperbarui.
