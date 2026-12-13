-- Peran baru `manajer`: akun tenant yang hanya melihat laporan (tanpa kelola pengguna).
ALTER TABLE users DROP CONSTRAINT users_role_check;
ALTER TABLE users ADD CONSTRAINT users_role_check CHECK (role IN ('owner', 'manajer', 'superadmin'));
