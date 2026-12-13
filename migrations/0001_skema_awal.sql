CREATE TABLE users (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    email         text NOT NULL UNIQUE,
    password_hash text NOT NULL,
    role          text NOT NULL CHECK (role IN ('owner', 'superadmin')),
    aktif         boolean NOT NULL DEFAULT true,
    dibuat_pada   timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE tenants (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    nama        text NOT NULL,
    aktif       boolean NOT NULL DEFAULT true,
    dibuat_pada timestamptz NOT NULL DEFAULT now()
);

-- Pemilik tenant; superadmin tidak terikat tenant.
CREATE TABLE tenant_anggota (
    user_id   uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    tenant_id uuid NOT NULL REFERENCES tenants (id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, tenant_id)
);

CREATE TABLE sesi (
    id_hash         text PRIMARY KEY,
    user_id         uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kedaluwarsa     timestamptz NOT NULL,
    impersonated_by uuid REFERENCES users (id) ON DELETE CASCADE,
    dibuat_pada     timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX sesi_user_id ON sesi (user_id);

CREATE TABLE kantor (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id   uuid NOT NULL REFERENCES tenants (id) ON DELETE CASCADE,
    nama        text NOT NULL,
    dibuat_pada timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX kantor_tenant_id ON kantor (tenant_id);

CREATE TABLE serial_terdaftar (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       uuid NOT NULL REFERENCES tenants (id) ON DELETE CASCADE,
    hash_serial     text NOT NULL UNIQUE,
    nama_di_serial  text NOT NULL,
    berakhir        timestamptz,
    maks_perangkat  integer NOT NULL DEFAULT 1 CHECK (maks_perangkat > 0),
    status          text NOT NULL DEFAULT 'aktif' CHECK (status IN ('aktif', 'dicabut')),
    catatan         text
);
CREATE INDEX serial_terdaftar_tenant_id ON serial_terdaftar (tenant_id);

CREATE TABLE perangkat (
    id                uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    serial_id         uuid NOT NULL REFERENCES serial_terdaftar (id) ON DELETE CASCADE,
    kantor_id         uuid NOT NULL REFERENCES kantor (id) ON DELETE CASCADE,
    device_id         text NOT NULL,
    nama              text NOT NULL,
    platform          text NOT NULL CHECK (platform IN ('windows', 'linux', 'android')),
    token_hash        text NOT NULL UNIQUE,
    terakhir_terlihat timestamptz,
    -- device sama + serial sama memakai satu slot (docs/api/lisensi.md)
    UNIQUE (serial_id, device_id)
);

-- Kunci baris di pusat: (kantor_id, tabel, row_id); row_id disimpan sebagai teks (docs/api/sinkron.md).
CREATE TABLE data_sinkron (
    kantor_id     uuid NOT NULL REFERENCES kantor (id) ON DELETE CASCADE,
    tabel         text NOT NULL,
    row_id        text NOT NULL,
    updated_at    timestamptz NOT NULL,
    dihapus       boolean NOT NULL DEFAULT false,
    data          jsonb NOT NULL,
    diterima_pada timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (kantor_id, tabel, row_id)
);

CREATE TABLE status_sinkron (
    kantor_id        uuid PRIMARY KEY REFERENCES kantor (id) ON DELETE CASCADE,
    terakhir_sinkron timestamptz,
    skema_versi      integer
);

CREATE TABLE impersonate_log (
    id        bigserial PRIMARY KEY,
    aktor     uuid NOT NULL REFERENCES users (id),
    tenant_id uuid NOT NULL REFERENCES tenants (id),
    waktu     timestamptz NOT NULL DEFAULT now()
);
