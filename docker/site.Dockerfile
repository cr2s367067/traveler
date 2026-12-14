# syntax=docker/dockerfile:1
# The site: built web app + the read-only API that serves it (feature 004).
FROM oven/bun:1.3 AS web
WORKDIR /web
COPY web/package.json web/bun.lock ./
RUN bun install --frozen-lockfile
COPY web/ ./
RUN bun run build

FROM rust:1.99.1-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates ./crates
COPY migrations ./migrations
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p traveler-api \
    && cp target/release/traveler-api /usr/local/bin/

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /usr/local/bin/traveler-api /usr/local/bin/
COPY --from=web /web/dist /app/web
ENV API_BIND=0.0.0.0:5173 \
    WEB_DIR=/app/web \
    RUST_LOG=info
EXPOSE 5173
CMD ["traveler-api"]
