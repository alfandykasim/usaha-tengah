# syntax=docker/dockerfile:1
# Image produksi satu-satunya: web (Vite) dibangun di stage Node, server (Rust) di stage Rust, runtime hanya berisi
# biner + hasil build web. Dibangun lewat `docker/build.sh` (butuh ssh-agent untuk repo privat usahaku-protocol).

FROM node:22-slim AS web
RUN corepack enable
WORKDIR /web
COPY web/package.json web/pnpm-lock.yaml ./
RUN --mount=type=cache,target=/root/.local/share/pnpm/store pnpm install --frozen-lockfile
COPY web/ ./
RUN pnpm build

FROM rust:1-slim AS server
# usahaku-protocol ada di repo GitLab privat: diambil lewat SSH agent (docker build --ssh default).
RUN apt-get update && apt-get install -y --no-install-recommends git openssh-client \
    && rm -rf /var/lib/apt/lists/* \
    && mkdir -p ~/.ssh && ssh-keyscan gitlab.com >> ~/.ssh/known_hosts
ENV CARGO_NET_GIT_FETCH_WITH_CLI=true
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY server/ server/
COPY migrations/ migrations/
RUN --mount=type=ssh \
    --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked \
    && cp target/release/usaha-pusat /usr/local/bin/usaha-pusat

FROM debian:stable-slim
# ca-certificates: koneksi TLS ke database terkelola (mis. Neon, sslmode=require). postgresql-client: pg_dump untuk
# unduh cadangan dari menu Sistem & log (versi Debian stable = 17, sama dengan Postgres produksi). Berjalan sebagai pengguna biasa.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates postgresql-client \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --uid 10001 usaha \
    && mkdir -p /data/pembaruan /data/konfigurasi && chown usaha /data/pembaruan /data/konfigurasi
WORKDIR /app
COPY --from=server /usr/local/bin/usaha-pusat /app/usaha-pusat
COPY docker/entrypoint.sh /app/entrypoint.sh
COPY --from=web /web/dist /app/web
# /data/pembaruan: installer UsahaKu yang diunggah superadmin (pasang sebagai volume agar tidak hilang saat image diganti).
# /data/konfigurasi: alamat database yang disimpan pemasang pertama kali (pasang sebagai volume).
ENV WEB_DIR=/app/web PORT=3000 PEMBARUAN_DIR=/data/pembaruan KONFIGURASI_DIR=/data/konfigurasi
EXPOSE 3000
# Mulai sebagai root hanya untuk memperbaiki kepemilikan volume; entrypoint lalu menurunkan hak ke `usaha`.
ENTRYPOINT ["/app/entrypoint.sh"]
CMD ["/app/usaha-pusat"]
