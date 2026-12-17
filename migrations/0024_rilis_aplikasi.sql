-- Installer aplikasi UsahaKu per platform dan versi, diunggah superadmin; isinya di folder PEMBARUAN_DIR.
CREATE TABLE rilis_aplikasi (
    id           bigserial PRIMARY KEY,
    versi        text NOT NULL,
    platform     text NOT NULL,
    nama_berkas  text NOT NULL,
    ukuran       bigint NOT NULL,
    sha256       text NOT NULL,
    tanda_tangan text NOT NULL DEFAULT '',
    catatan      text NOT NULL DEFAULT '',
    dibuat       timestamptz NOT NULL DEFAULT now(),
    UNIQUE (versi, platform)
);
