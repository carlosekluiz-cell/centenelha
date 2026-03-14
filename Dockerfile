FROM rust:1.83-bookworm AS builder

RUN apt-get update && apt-get install -y protobuf-compiler && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY proto/ proto/

RUN cargo build --release --workspace

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/centelha-api /usr/local/bin/
COPY --from=builder /app/target/release/centelha-service /usr/local/bin/
COPY migrations/ /app/migrations/

WORKDIR /app
ENV RUST_LOG=info

EXPOSE 8080 50053

CMD ["centelha-api"]
