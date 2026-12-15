-- Nama kantor unik per tenant (tanpa membedakan huruf besar/kecil dan spasi pinggir).
-- Nama ganda yang sudah ada diberi nomor urut (kantor tertua tetap memakai nama aslinya).
UPDATE kantor k SET nama = k.nama || ' (' || d.n || ')'
FROM (SELECT id, row_number() OVER (PARTITION BY tenant_id, lower(btrim(nama)) ORDER BY dibuat_pada, id) AS n FROM kantor) d
WHERE d.id = k.id AND d.n > 1;
-- Kantor nonaktif tidak menerima sinkron (data lama tetap tersimpan dan terbaca).
ALTER TABLE kantor ADD COLUMN aktif boolean NOT NULL DEFAULT true;
CREATE UNIQUE INDEX kantor_nama_unik ON kantor (tenant_id, lower(btrim(nama)));
