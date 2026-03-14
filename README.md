# CENTELHA

AI-Powered Energy Distribution Intelligence Platform for Brazil.

## Architecture

Rust workspace with 8 crates:

- **shared-models** — Domain types (geography, auth, energy)
- **shared-db** — Database pool, migrations, query helpers
- **shared-ingest** — CKAN client, CSV loader, scheduling
- **shared-api** — Axum error handling, pagination, auth middleware
- **centelha-core** — Business logic (DG intelligence, tariff engine, payback calculator, concession health, PLD analysis)
- **centelha-ingest** — Data ingestion from ANEEL, ONS, CCEE, INMET
- **centelha-api** — Axum REST API (HTTP)
- **centelha-service** — gRPC service (tonic)

## Setup

```bash
# Start infrastructure
cp .env.example .env
docker compose up -d

# Run migrations
just migrate

# Check compilation
just check

# Start API server
just serve-api

# Start gRPC service
just serve-grpc
```

## Data Sources

| Source | Data | Priority |
|--------|------|----------|
| ANEEL | DG registry, SIGA plants, tariffs, DEC/FEC | P0 |
| ONS | Generation, load, reservoir levels | P0 |
| CCEE | PLD prices, auction results | P0 |
| INMET | Solar irradiation | P1 |

## API Endpoints

| Endpoint | Description |
|----------|-------------|
| `GET /api/v1/dg/municipalities` | DG market intelligence by municipality |
| `GET /api/v1/dg/opportunities` | Top DG market opportunities |
| `GET /api/v1/dg/payback` | Solar payback calculator |
| `GET /api/v1/concessions` | Distribution concessions |
| `GET /api/v1/tariffs/{id}` | Tariff structure lookup |
| `GET /api/v1/tariffs/compare` | Cross-concession tariff comparison |
| `GET /api/v1/prices/pld` | PLD settlement prices |
| `GET /api/v1/generation` | ONS generation data |
| `GET /api/v1/reservoirs` | Reservoir levels |
| `GET /api/v1/migration/calculate` | Free market migration savings |
| `GET /api/v1/plants` | Power plants (filterable) |

## Database Schemas

- `shared.*` — Users, organizations, municipalities, census tracts, H3 cells
- `centelha.*` — Energy tables (relational + TimescaleDB hypertables)
