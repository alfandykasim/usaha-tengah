FROM node:22-slim AS web
RUN corepack enable
WORKDIR /web
COPY web/package.json web/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
COPY web/ ./
RUN pnpm build

FROM rust:1-slim AS server
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY server/ server/
COPY migrations/ migrations/
RUN cargo build --release --locked

FROM debian:stable-slim
WORKDIR /app
COPY --from=server /src/target/release/usaha-pusat /app/usaha-pusat
COPY --from=web /web/dist /app/web
ENV WEB_DIR=/app/web PORT=3000
EXPOSE 3000
CMD ["/app/usaha-pusat"]
