-- Rilis bisa menunjuk ke URL unduhan luar (GitLab Releases, R2, dll.); kosong = berkas di PEMBARUAN_DIR.
ALTER TABLE rilis_aplikasi ADD COLUMN url_luar text NOT NULL DEFAULT '';
