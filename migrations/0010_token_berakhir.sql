-- Token lama tetap tanpa batas (NULL); token baru wajib punya batas dari penerbitan.
ALTER TABLE token_sinkron ADD COLUMN berakhir timestamptz;
