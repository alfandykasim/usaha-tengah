-- Pengaturan penyimpanan gambar (S3/WebDAV) milik tiap kantor, dikirim klien UsahaKu (#160).
-- Hanya Center membaca; isi (termasuk kunci akses) dienkripsi AES-256-GCM dengan KUNCI_ENKRIPSI_SINKRON.
CREATE TABLE penyimpanan_gambar (
    kantor_id  uuid PRIMARY KEY REFERENCES kantor (id) ON DELETE CASCADE,
    isi        bytea NOT NULL,
    diperbarui timestamptz NOT NULL DEFAULT now()
);
