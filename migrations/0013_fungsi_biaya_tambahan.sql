-- Jumlah biaya tambahan nota kasir: kolom `fees` berisi teks JSON `[{"name":..,"amount":..}]` dari perangkat.
-- Teks rusak dihitung 0 agar satu baris tidak menggagalkan laporan pajak (sama seperti `angka` dan `tanggal`).
CREATE FUNCTION jumlah_biaya(teks text) RETURNS bigint
LANGUAGE plpgsql IMMUTABLE AS $$
BEGIN
    IF teks IS NULL OR teks = '' THEN RETURN 0; END IF;
    RETURN COALESCE((SELECT sum((j->>'amount')::numeric)::bigint FROM jsonb_array_elements(teks::jsonb) j), 0);
EXCEPTION WHEN others THEN
    RETURN 0;
END
$$;
