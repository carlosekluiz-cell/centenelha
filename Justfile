# CENTELHA - AI-Powered Energy Distribution Intelligence Platform

set dotenv-load

default:
    @just --list

# Start infrastructure (PostgreSQL + TimescaleDB, Redis, MinIO)
infra:
    docker compose up -d

# Stop infrastructure
infra-down:
    docker compose down

# Run database migrations
migrate:
    for f in migrations/V*.sql; do \
        echo "Running $f..."; \
        psql "$DATABASE_URL" -f "$f"; \
    done

# Run full data ingestion pipeline
ingest:
    cargo run --release -p centelha-service -- ingest

# Start Axum HTTP API server
serve-api:
    cargo run --release -p centelha-api

# Start gRPC service
serve-grpc:
    cargo run --release -p centelha-service

# Compute DG market intelligence
compute-dg:
    cargo run --release -p centelha-service -- compute-dg

# Compute concession health scores
compute-concessions:
    cargo run --release -p centelha-service -- compute-concessions

# Check all crates compile
check:
    cargo check --workspace

# Build all crates in release mode
build:
    cargo build --release --workspace

# Run tests
test:
    cargo test --workspace

# Format code
fmt:
    cargo fmt --all

# Run clippy lints
lint:
    cargo clippy --workspace -- -D warnings

# Clean build artifacts
clean:
    cargo clean
