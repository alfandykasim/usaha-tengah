-- Kode cadangan verifikasi dua langkah: sekali pakai, untuk masuk saat ponsel autentikator hilang.
-- Yang disimpan hanya hash SHA-256 tiap kode; kode dipakai = dihapus dari larik.
ALTER TABLE users ADD COLUMN kode_cadangan text[] NOT NULL DEFAULT '{}';
