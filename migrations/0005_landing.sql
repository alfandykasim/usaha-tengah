-- Isi landing page (P17): satu baris, dokumen JSON; kosong = web memakai teks bawaan.
CREATE TABLE landing (
    id          smallint PRIMARY KEY CHECK (id = 1),
    konten      jsonb NOT NULL DEFAULT '{}',
    diubah_pada timestamptz NOT NULL DEFAULT now()
);
INSERT INTO landing (id) VALUES (1);
