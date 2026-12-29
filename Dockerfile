# Static musl build -> distroless/static (~10 MB final image)
FROM rust:1-slim AS builder
# rust:slim has no C toolchain; libsql builds bundled sqlite C code.
RUN apt-get update && apt-get install -y --no-install-recommends musl-tools \
    && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-unknown-linux-musl
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
# BUILD_TIME is baked into the binary via env!() and surfaced at /status
RUN BUILD_TIME="$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    cargo build --release --locked --target x86_64-unknown-linux-musl

FROM gcr.io/distroless/static-debian12:nonroot
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/rust-web-api /rust-web-api
EXPOSE 8080
ENTRYPOINT ["/rust-web-api"]
