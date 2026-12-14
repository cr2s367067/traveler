# syntax=docker/dockerfile:1
FROM rust:1.99.1-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates ./crates
COPY migrations ./migrations
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p traveler-mcp \
    && cp target/release/traveler-mcp target/release/traveler-import /usr/local/bin/

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /usr/local/bin/traveler-mcp /usr/local/bin/traveler-import /usr/local/bin/
WORKDIR /app
ENV PROMPTS_DIR=/app/prompts \
    MCP_BIND=0.0.0.0:8090 \
    RUST_LOG=info
EXPOSE 8090
CMD ["traveler-mcp", "--transport", "http"]
