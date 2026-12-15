-- Pengaturan SMTP global (satu baris) dan token atur ulang kata sandi lewat email.
CREATE TABLE pengaturan_smtp (
    id         boolean PRIMARY KEY DEFAULT true CHECK (id),
    aktif      boolean NOT NULL DEFAULT false,
    host       text    NOT NULL DEFAULT '',
    port       integer NOT NULL DEFAULT 587 CHECK (port BETWEEN 1 AND 65535),
    mode       text    NOT NULL DEFAULT 'starttls' CHECK (mode IN ('starttls', 'ssl', 'none')),
    username   text    NOT NULL DEFAULT '',
    password   bytea,
    dari_email text    NOT NULL DEFAULT '',
    dari_nama  text    NOT NULL DEFAULT 'UsahaKu',
    url_publik text    NOT NULL DEFAULT ''
);
INSERT INTO pengaturan_smtp DEFAULT VALUES;

-- Hanya hash token yang disimpan; sekali pakai, berlaku singkat.
CREATE TABLE reset_sandi (
    token_hash text PRIMARY KEY,
    user_id    uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    berakhir   timestamptz NOT NULL,
    dibuat     timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX reset_sandi_user ON reset_sandi (user_id);
