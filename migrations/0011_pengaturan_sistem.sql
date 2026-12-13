CREATE TABLE pengaturan_sistem (
    id boolean PRIMARY KEY DEFAULT true CHECK (id),
    skema_min bigint,
    skema_maks bigint,
    penerbit bytea,
    CHECK ((skema_min IS NULL) = (skema_maks IS NULL)),
    CHECK (skema_min >= 1 AND skema_maks >= skema_min)
);
INSERT INTO pengaturan_sistem DEFAULT VALUES;
