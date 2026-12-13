-- Satu kantor hanya boleh menerima kiriman dari satu sumber database sampai Superadmin melepas ikatan.
CREATE TABLE ikatan_sinkron (
    kantor_id uuid PRIMARY KEY REFERENCES kantor (id) ON DELETE CASCADE,
    sumber_hash text NOT NULL,
    mesin text NOT NULL,
    terhubung_pada timestamptz NOT NULL DEFAULT now(),
    terakhir_pada timestamptz NOT NULL DEFAULT now()
);
