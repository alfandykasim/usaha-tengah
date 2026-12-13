FROM node:22-slim AS web
RUN corepack enable
WORKDIR /web
COPY web/package.json web/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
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
RUN --mount=type=ssh cargo build --release --locked

FROM debian:stable-slim
WORKDIR /app
COPY --from=server /src/target/release/usaha-pusat /app/usaha-pusat
COPY --from=web /web/dist /app/web
ENV WEB_DIR=/app/web PORT=3000
EXPOSE 3000
CMD ["/app/usaha-pusat"]
