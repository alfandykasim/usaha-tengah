-- Log peringatan dan galat server, supaya superadmin bisa memantau production dari web (bertahan saat restart).
CREATE TABLE log_sistem (
    id      bigserial PRIMARY KEY,
    waktu   timestamptz NOT NULL DEFAULT now(),
    tingkat text NOT NULL,
    sumber  text NOT NULL,
    pesan   text NOT NULL
);
CREATE INDEX log_sistem_waktu ON log_sistem (waktu DESC);
