-- Cadangan database harian (7 terakhir) dan catatan email peringatan terakhir per jenis (jeda antar email).
CREATE TABLE cadangan_otomatis (
    id      bigserial PRIMARY KEY,
    dibuat  timestamptz NOT NULL DEFAULT now(),
    ukuran  bigint NOT NULL,
    isi     bytea NOT NULL
);
CREATE TABLE peringatan_terkirim (
    jenis    text PRIMARY KEY,
    terakhir timestamptz NOT NULL
);
