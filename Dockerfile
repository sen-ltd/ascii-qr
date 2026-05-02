# syntax=docker/dockerfile:1.6

# ---------- Builder ----------
FROM rust:1.85-alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /build

# Cache deps layer.
COPY Cargo.toml Cargo.lock* ./
RUN mkdir -p src && echo 'fn main(){}' > src/main.rs \
 && cargo build --release \
 && rm -rf src

# Real source.
COPY src ./src
COPY tests ./tests

RUN touch src/main.rs && cargo build --release && cargo test --release

# ---------- Runtime ----------
FROM alpine:3.20

RUN adduser -D -u 1000 qr
WORKDIR /work
USER qr

COPY --from=builder /build/target/release/ascii-qr /usr/local/bin/ascii-qr

ENTRYPOINT ["/usr/local/bin/ascii-qr"]
CMD ["--help"]
