# syntax=docker/dockerfile:1
# Production image (SPEC-030): Rust backend + built frontend assets,
# non-root runtime, Cloud Run contract (0.0.0.0:$PORT, SIGTERM graceful).

FROM node:26-slim@sha256:0266f6c9d930c7e62881a56f737231ea23fc02b0e96703da0784a09032f71389 AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY vite.config.ts tsconfig.json ./
COPY public ./public
# Vite embeds VITE_REVERB_* from .env.example defaults at build time.
COPY .env.example ./.env.example
RUN cp .env.example .env && npm run build

FROM rust:1.100-slim@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY database ./database
COPY build.rs ./
COPY resources/views ./resources/views
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && mkdir -p /out \
    && cp /app/target/release/laravel-rust-saas-kit /out/app

FROM cgr.dev/chainguard/glibc-dynamic:latest@sha256:4f076ea9e26eb05353ab8aa0af7c43f0f6086152a52dc30b212dbdd7147565c3 AS runtime
WORKDIR /app
COPY --from=builder /out/app /usr/local/bin/app
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=builder /usr/share/zoneinfo /usr/share/zoneinfo
COPY --from=frontend /app/public/build ./public/build
COPY resources/views ./resources/views
COPY --chown=65532:65532 docker/empty-storage/ ./storage/
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/app"]
