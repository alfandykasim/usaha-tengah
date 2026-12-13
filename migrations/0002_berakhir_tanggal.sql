-- Serial UK1 hanya memuat tanggal berakhir (YYYY-MM-DD), bukan waktu.
ALTER TABLE serial_terdaftar ALTER COLUMN berakhir TYPE date USING berakhir::date;
