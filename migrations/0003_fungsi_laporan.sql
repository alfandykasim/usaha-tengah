-- Data sinkron datang dari perangkat (jsonb bebas). Fungsi ini membaca nilai tanpa melempar galat,
-- agar satu baris rusak tidak menggagalkan laporan satu tenant.
CREATE FUNCTION angka(teks text) RETURNS bigint
LANGUAGE sql IMMUTABLE AS $$
    SELECT CASE WHEN teks ~ '^-?[0-9]{1,15}$' THEN teks::bigint END
$$;

CREATE FUNCTION tanggal(teks text) RETURNS date
LANGUAGE plpgsql IMMUTABLE AS $$
BEGIN
    RETURN teks::date;
EXCEPTION WHEN others THEN
    RETURN NULL;
END
$$;
