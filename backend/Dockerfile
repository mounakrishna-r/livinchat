# Multi-stage build for the Rust backend
FROM rust:1.75-slim AS builder
WORKDIR /app

# Install build dependencies
RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Cache dependencies
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release || true

# Build the actual binary
COPY src ./src
RUN cargo build --release

FROM debian:12-slim AS runtime
WORKDIR /app
RUN useradd -m appuser \
    && apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/livinchat-server /app/server
ENV PORT=3001
ENV RUST_LOG=info
EXPOSE 3001
USER appuser
CMD ["/app/server"]
