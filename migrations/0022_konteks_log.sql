-- Konteks terstruktur tiap log (field tracing, lokasi kode, jejak panic) untuk tampilan detail di menu Sistem.
ALTER TABLE log_sistem ADD COLUMN konteks jsonb NOT NULL DEFAULT '{}';
