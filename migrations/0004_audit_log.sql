-- Catatan aksi penting (siapa melakukan apa). Tidak pernah memuat kata sandi, token, atau teks serial.
CREATE TABLE audit_log (
    id     bigserial PRIMARY KEY,
    waktu  timestamptz NOT NULL DEFAULT now(),
    aktor  uuid REFERENCES users (id) ON DELETE SET NULL,
    aksi   text NOT NULL,
    target text,
    detail jsonb NOT NULL DEFAULT '{}',
    ip     text
);
CREATE INDEX audit_log_aksi ON audit_log (aksi, id DESC);
