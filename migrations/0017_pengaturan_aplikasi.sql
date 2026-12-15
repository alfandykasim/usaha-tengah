-- Identitas aplikasi yang tampil di web (satu baris): nama, deskripsi, dan logo (gambar kecil di database).
CREATE TABLE pengaturan_aplikasi (
    id        boolean PRIMARY KEY DEFAULT true CHECK (id),
    nama      text NOT NULL DEFAULT 'UsahaKu',
    deskripsi text NOT NULL DEFAULT '',
    logo      bytea,
    logo_tipe text,
    diubah    timestamptz NOT NULL DEFAULT now()
);
INSERT INTO pengaturan_aplikasi DEFAULT VALUES;
