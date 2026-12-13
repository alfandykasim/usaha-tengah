ALTER TABLE tenants ADD COLUMN secret_sinkron bytea;

CREATE TABLE token_sinkron (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    kantor_id uuid NOT NULL REFERENCES kantor (id) ON DELETE CASCADE,
    nama text NOT NULL,
    hash text UNIQUE NOT NULL,
    dibuat_pada timestamptz NOT NULL DEFAULT now(),
    dicabut_pada timestamptz
);
CREATE INDEX token_sinkron_kantor ON token_sinkron (kantor_id);
