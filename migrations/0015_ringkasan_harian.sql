-- Ringkasan harian lewat email (butuh SMTP aktif). Satu email per akun per hari (tanggal WIB).
ALTER TABLE pengaturan_smtp ADD COLUMN notifikasi boolean NOT NULL DEFAULT false;
CREATE TABLE notifikasi_terkirim (
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    tanggal date NOT NULL,
    PRIMARY KEY (user_id, tanggal)
);
