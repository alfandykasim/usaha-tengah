-- Paket langganan per tenant (diatur superadmin). maks_kantor NULL = tanpa batas; aktif_sampai NULL = tanpa batas waktu.
-- Batas kantor menolak kantor BARU saja; sinkron kantor yang sudah ada tetap diterima walau paket berakhir.
ALTER TABLE tenants
    ADD COLUMN paket        text NOT NULL DEFAULT 'Gratis',
    ADD COLUMN maks_kantor  int CHECK (maks_kantor IS NULL OR maks_kantor >= 1),
    ADD COLUMN aktif_sampai date;
