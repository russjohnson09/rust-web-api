# Static musl build -> distroless/static. Loco needs config/ at runtime.
FROM rust:1-slim AS builder
# rust:slim has no C toolchain; bundled C deps need musl-tools.
RUN apt-get update && apt-get install -y --no-install-recommends musl-tools \
    && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-unknown-linux-musl
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY migration ./migration
COPY src ./src
# Page markdown is embedded at compile time via include_dir!.
COPY content ./content
RUN BUILD_TIME="$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    cargo build --release --locked --bin rust_web_api-cli --target x86_64-unknown-linux-musl

FROM gcr.io/distroless/static-debian12:nonroot
WORKDIR /app
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/rust_web_api-cli /app/rust_web_api-cli
COPY config ./config
ENV LOCO_ENV=production
EXPOSE 8080
ENTRYPOINT ["/app/rust_web_api-cli", "start"]
