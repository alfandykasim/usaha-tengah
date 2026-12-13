-- Jejak tiap batch sinkron untuk Superadmin (jumlah diterima, dilewati, ditolak). Tanpa isi data.
CREATE TABLE riwayat_sinkron (
    id bigserial PRIMARY KEY,
    kantor_id uuid NOT NULL REFERENCES kantor (id) ON DELETE CASCADE,
    waktu timestamptz NOT NULL DEFAULT now(),
    tabel text NOT NULL,
    diterima integer NOT NULL,
    dilewati integer NOT NULL,
    ditolak integer NOT NULL,
    skema_versi integer
);
CREATE INDEX riwayat_sinkron_kantor ON riwayat_sinkron (kantor_id, id DESC);
