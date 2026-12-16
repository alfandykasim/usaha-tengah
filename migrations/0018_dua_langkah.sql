-- Verifikasi dua langkah (TOTP, RFC 6238) untuk login web. Rahasia dienkripsi dengan KUNCI_ENKRIPSI_SINKRON.
-- totp_langkah: langkah waktu terakhir yang dipakai, supaya satu kode tidak bisa dipakai dua kali.
ALTER TABLE users
    ADD COLUMN totp_rahasia bytea,
    ADD COLUMN totp_aktif   boolean NOT NULL DEFAULT false,
    ADD COLUMN totp_langkah bigint  NOT NULL DEFAULT 0,
    ADD CONSTRAINT totp_aktif_punya_rahasia CHECK (NOT totp_aktif OR totp_rahasia IS NOT NULL);

-- Kata sandi sudah benar, menunggu kode. Yang disimpan hanya hash token; hash_sandi membatalkan tantangan
-- bila kata sandi berubah sebelum kode dimasukkan.
CREATE TABLE tantangan_login (
    id_hash     text PRIMARY KEY,
    user_id     uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    hash_sandi  text NOT NULL,
    kedaluwarsa timestamptz NOT NULL,
    percobaan   int NOT NULL DEFAULT 0
);
CREATE INDEX tantangan_login_user ON tantangan_login (user_id);
