# CENTELHA — Strategic Annex & Implementation Deep-Dive

## Companion to `centelha-energy-platform-spec.tar.gz`

**Version:** 1.0 — March 2026
**Context:** Pulso/Enlace (telecom) and NASCENTE (water/sanitation) are built, coded, and deployment-ready. This annex focuses exclusively on CENTELHA as the next platform to build, leveraging the shared infrastructure already proven in production.

---

## TABLE OF CONTENTS

1. [Data Sources — Validated Access Methods](#1-data-sources--validated-access-methods)
2. [TimescaleDB Architecture — Complete Schema Design](#2-timescaledb-architecture--complete-schema-design)
3. [Competitive Landscape — Detailed Analysis](#3-competitive-landscape--detailed-analysis)
4. [Module Prioritization — Sequencing & Revenue Path](#4-module-prioritization--sequencing--revenue-path)
5. [Cross-Sell Strategy — NASCENTE × Pulso × CENTELHA](#5-cross-sell-strategy--nascente--pulso--centelha)
6. [Unified Platform Architecture — Standalone vs Integrated](#6-unified-platform-architecture--standalone-vs-integrated)
7. [Rust Crate Structure — Shared Workspace Design](#7-rust-crate-structure--shared-workspace-design)
8. [Data Ingestion Pipeline — Technical Specifications](#8-data-ingestion-pipeline--technical-specifications)
9. [Risk Analysis & Mitigations](#9-risk-analysis--mitigations)
10. [Implementation Roadmap — CENTELHA-Only Focus](#10-implementation-roadmap--centelha-only-focus)

---

## 1. DATA SOURCES — VALIDATED ACCESS METHODS

### 1.1 ANEEL Open Data (dadosabertos.aneel.gov.br)

**Platform:** CKAN 2.x with DataStore extension
**API Base:** `https://dadosabertos.aneel.gov.br/api/3/action/`
**Total datasets:** 69 (as of March 2026)
**License:** Open Database License (ODbL)
**Authentication:** None required for read operations

#### Critical Endpoints

| Dataset | CKAN Action | Format | Records | Update Freq | Priority |
|---------|-------------|--------|---------|-------------|----------|
| SIGA (Generation) | `datastore_search` | JSON/CSV | ~10K plants | Monthly | P0 |
| Distributed Generation | `datastore_search` or bulk CSV | CSV | 3.7M+ | Weekly | P0 |
| Tariff Structure | `datastore_search` | JSON/CSV | ~5K records | Per tariff review | P0 |
| DEC/FEC (Outages) | `datastore_search` | JSON/CSV | ~50K records | Monthly | P0 |
| BDGD (Geographic) | Bulk download only | .gdb (Geodatabase) | Per distributor | Annual | P1 |
| Transmission Auctions | `datastore_search` | JSON/CSV | ~500 records | Per auction | P2 |
| Concession Areas | ArcGIS Hub (see below) | Shapefile/GeoJSON | 53 concessions | Rare | P0 |

#### CKAN API Patterns

```bash
# List all datasets
GET /api/3/action/package_list

# Get dataset metadata (includes resource IDs)
GET /api/3/action/package_show?id=siga-sistema-de-informacoes-de-geracao-da-aneel

# Query DataStore (paginated, max 32000 per request)
GET /api/3/action/datastore_search?resource_id={UUID}&limit=32000&offset=0

# SQL query against DataStore
GET /api/3/action/datastore_search_sql?sql=SELECT * FROM "{UUID}" WHERE ...

# Bulk CSV download (faster for large datasets like DG registry)
GET /dataset/{id}/resource/{resource_id}/download/{filename}.csv
```

**Critical note on DG registry:** The ANEEL DG registry underwent migration from SISGD to MMGD in late 2025. The new system (MMGD — Módulo de Micro e Minigeração Distribuída) may have different resource IDs. Validate resource UUIDs before building ingestion pipelines. The dataset has 3.7M+ records; use bulk CSV download, NOT paginated API calls (would require 116+ requests at 32K limit).

#### ArcGIS Hub (Geospatial)

**Portal:** `https://dadosabertos-aneel.opendata.arcgis.com/`
**Formats:** Shapefile, GeoJSON, KML, CSV
**Key layers:** Concession area boundaries (MultiPolygon), substation locations (Point), transmission line routes (LineString)
**Access:** Direct download, no auth required. Also supports ArcGIS REST API for programmatic access.

### 1.2 ONS Open Data (dados.ons.org.br)

**Platform:** CKAN-based portal
**Total datasets:** 80+
**Formats:** CSV, Parquet, XLSX, JSON
**Authentication:** None for standard datasets

#### Key Datasets

| Dataset | Format | Granularity | Update Freq | Notes |
|---------|--------|-------------|-------------|-------|
| Generation by plant | CSV/Parquet | Hourly | Daily (D+1) | Every generator connected to SIN |
| Generation by source | CSV | Semi-hourly | Near real-time | Hydro/thermal/wind/solar/nuclear per subsystem |
| Load (demand) | CSV | Semi-hourly | Near real-time | Per subsystem (SE/CO, S, NE, N) |
| Reservoir levels | CSV | Daily | 3x/day | All major hydro reservoirs |
| ENA (Natural Energy) | CSV | Weekly | Weekly | Inflow to reservoir basins |
| Wind/Solar capacity factor | CSV | Hourly | Daily | Per plant |
| Transmission constraints | CSV | Varies | Weekly | Bottleneck identification |

#### Dedicated REST APIs (beyond CKAN)

ONS maintains separate REST APIs for operational data:

- **Load API:** `https://apicarga.ons.org.br/` — Near-real-time load data per subsystem
- **Generation API:** Similar pattern for real-time generation mix
- **These APIs may require registration** — verify current access policy

**Important:** PLD (Preço de Liquidação de Diferenças) / CMO (Custo Marginal de Operação) data is NOT on ONS. It lives at CCEE (see below). ONS provides the inputs to PLD calculation (reservoir levels, inflows, demand) but not the settlement price itself.

### 1.3 CCEE Open Data (dadosabertos.ccee.org.br)

**Platform:** Dedicated portal with REST APIs
**Total datasets:** 125+
**Migration note:** CCEE completed migration from legacy InfoMercado spreadsheets in mid-2024. Historical data before each dataset's creation date may only exist in discontinued spreadsheets — **archive these immediately**.

#### Critical Datasets

| Dataset | Access | Granularity | Priority |
|---------|--------|-------------|----------|
| PLD (settlement price) | API | Hourly | P0 |
| Generation by source | API | Hourly | P0 |
| Consumption per agent | API | Monthly | P1 |
| Auction results (A-3, A-5, A-6) | API | Per auction | P1 |
| MRE (Energy Reallocation) | API | Monthly | P2 |
| Demand response | API | Per event | P2 |
| Sector accounts (contas setoriais) | API | Monthly | P2 |

**CCEE API endpoint pattern:**
```
https://dadosabertos.ccee.org.br/api/3/action/datastore_search?resource_id={UUID}
```

### 1.4 EPE (epe.gov.br)

**No REST API.** Manual extraction required.

| Dataset | Format | Access | Value |
|---------|--------|--------|-------|
| BEN (National Energy Balance) | XLSX | Direct download | High — structured historical data since 1970 |
| PDE (Ten-Year Plan) | PDF | Direct download | Medium — requires PDF extraction |
| WebMap EPE | WMS/WFS | GIS services | High — geo-referenced infrastructure layers |

**WebMap EPE** exposes WMS services at `https://gisepeprd2.epe.gov.br/` — usable for transmission line routing, substation locations, and energy infrastructure overlay.

### 1.5 Weather & Geospatial

| Source | Data | Format | Access |
|--------|------|--------|--------|
| INMET (inmet.gov.br) | Solar irradiation (GHI), wind speed, temperature | CSV (hourly, 566+ stations) | Bulk annual ZIP files, no API |
| INPE/LABREN | Solar radiation atlas (GHI/DNI/DHI) | GeoTIFF rasters | Direct download |
| MapBiomas (data.mapbiomas.org) | Land use classification (30m res) | GeoTIFF via Google Earth Engine | GEE API or direct download |
| SRTM (INPE mirror) | Terrain elevation | GeoTIFF | Direct download |
| basedosdados.org | Pre-cleaned cross-referenced datasets | BigQuery / CSV | BigQuery API or download |

### 1.6 Data Ingestion Priority Matrix

**Tier 1 — Week 1-2 (highest value, easiest access):**
- ANEEL DG registry (bulk CSV → PostgreSQL)
- ANEEL tariff data (CKAN API → PostgreSQL)
- ANEEL SIGA generation plants (CKAN API → PostgreSQL)
- ANEEL DEC/FEC outage indicators (CKAN API → PostgreSQL)
- ANEEL concession area boundaries (ArcGIS → PostGIS)
- ONS hourly generation by source (CKAN → TimescaleDB)
- ONS load data (CKAN/REST API → TimescaleDB)
- CCEE PLD settlement prices (API → TimescaleDB)

**Tier 2 — Week 3-5 (requires more processing):**
- ONS reservoir levels (CKAN → TimescaleDB)
- CCEE auction results (API → PostgreSQL)
- INMET solar irradiation (bulk CSV → PostgreSQL)
- INPE/LABREN solar atlas rasters (GeoTIFF → PostGIS raster or pre-computed per municipality)
- IBGE municipalities + census (shared with NASCENTE/Pulso)

**Tier 3 — Week 6-8 (supplementary/manual):**
- EPE BEN historical spreadsheets (XLSX → PostgreSQL)
- CCEE legacy InfoMercado archives (XLSX → PostgreSQL)
- MapBiomas land use (GEE → pre-computed suitability per H3 cell)
- Receita Federal CNPJ (shared with Pulso)

---

## 2. TIMESCALEDB ARCHITECTURE — COMPLETE SCHEMA DESIGN

### 2.1 Why TimescaleDB Over ClickHouse

The decision is clear given the existing stack:

| Criterion | TimescaleDB | ClickHouse |
|-----------|-------------|------------|
| PostgreSQL compatibility | Native extension — same DB instance | Separate system, requires FDW |
| JOINs with relational data | Native SQL JOINs, zero overhead | External table engine or replication |
| ACID compliance | Full PostgreSQL ACID | Eventual consistency for updates |
| PostGIS integration | Same instance — spatial+temporal JOINs | No native spatial support |
| Continuous aggregates | Built-in auto-refreshing materialized views | Materialized views (manual refresh) |
| Compression | 2-10x native columnar compression | 10-20x (better, but less critical at our scale) |
| Existing team expertise | PostgreSQL team already built NASCENTE/Pulso | New technology to learn/operate |
| Operational complexity | One database to manage | Additional database to deploy/monitor/backup |
| Mixed workload | Good OLTP+OLAP performance | Excellent OLAP, poor OLTP |

**Bottom line:** TimescaleDB gives us hypertables for time-series, continuous aggregates for pre-computed analytics, and native JOINs with our relational data — all in the same PostgreSQL instance already running NASCENTE and Pulso. ClickHouse would give better raw analytical performance on pure columnar scans but at the cost of operational complexity and broken JOINs.

**Escape hatch:** If pure analytical workloads eventually outgrow TimescaleDB (unlikely before tens of billions of rows), add ClickHouse as a secondary analytical layer via `pg_clickhouse` FDW — queryable transparently from PostgreSQL.

### 2.2 Schema Organization

Four PostgreSQL schemas in one database instance:

```
shared.*      — Users, orgs, municipalities, census, H3, terrain, auth
centelha.*    — Energy-specific tables (hypertables + regular)
nascente.*    — Water/sanitation (already built)
pulso.*       — Telecom/ISP (already built)
```

Cross-schema queries have ZERO performance penalty — schemas are namespace-only in PostgreSQL. A single connection pool serves all products.

### 2.3 TimescaleDB Hypertable Design

#### Core Time-Series Tables (centelha.* schema)

```sql
-- ============================================================
-- HYPERTABLE 1: ONS Generation by Source (semi-hourly)
-- Expected volume: ~350K rows/year per subsystem × 4 subsystems
-- ============================================================
CREATE TABLE centelha.ons_generation (
    ts              TIMESTAMPTZ NOT NULL,
    subsystem       VARCHAR(10)  NOT NULL,   -- SE_CO, S, NE, N
    hydro_mw        NUMERIC(10,2),
    thermal_mw      NUMERIC(10,2),
    wind_mw         NUMERIC(10,2),
    solar_mw        NUMERIC(10,2),
    nuclear_mw      NUMERIC(10,2),
    import_mw       NUMERIC(10,2),
    total_mw        NUMERIC(10,2) GENERATED ALWAYS AS (
        COALESCE(hydro_mw,0) + COALESCE(thermal_mw,0) + COALESCE(wind_mw,0) +
        COALESCE(solar_mw,0) + COALESCE(nuclear_mw,0) + COALESCE(import_mw,0)
    ) STORED,
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);
SELECT create_hypertable('centelha.ons_generation', 'ts',
    chunk_time_interval => INTERVAL '1 month',
    create_default_indexes => TRUE
);
-- Multi-dimensional partitioning by subsystem for query locality
SELECT add_dimension('centelha.ons_generation', 'subsystem', 4);
CREATE INDEX idx_ons_gen_subsystem_ts ON centelha.ons_generation (subsystem, ts DESC);

-- ============================================================
-- HYPERTABLE 2: ONS Load/Demand (semi-hourly)
-- ============================================================
CREATE TABLE centelha.ons_load (
    ts              TIMESTAMPTZ NOT NULL,
    subsystem       VARCHAR(10)  NOT NULL,
    load_mw         NUMERIC(10,2) NOT NULL,
    load_verified_mw NUMERIC(10,2),         -- verified vs preliminary
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);
SELECT create_hypertable('centelha.ons_load', 'ts',
    chunk_time_interval => INTERVAL '1 month'
);
SELECT add_dimension('centelha.ons_load', 'subsystem', 4);

-- ============================================================
-- HYPERTABLE 3: Energy Prices — PLD/CMO (hourly, from CCEE)
-- Expected volume: ~35K rows/year per subsystem
-- ============================================================
CREATE TABLE centelha.energy_prices (
    ts              TIMESTAMPTZ NOT NULL,
    subsystem       VARCHAR(10)  NOT NULL,
    pld_brl_mwh     NUMERIC(8,2),           -- Preço de Liquidação de Diferenças
    cmo_brl_mwh     NUMERIC(8,2),           -- Custo Marginal de Operação
    price_floor     NUMERIC(8,2),           -- piso regulatório
    price_cap       NUMERIC(8,2),           -- teto regulatório
    source          VARCHAR(20) DEFAULT 'ccee',
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);
SELECT create_hypertable('centelha.energy_prices', 'ts',
    chunk_time_interval => INTERVAL '3 months'
);
SELECT add_dimension('centelha.energy_prices', 'subsystem', 4);

-- ============================================================
-- HYPERTABLE 4: Reservoir Levels (daily)
-- ~200 reservoirs × 365 days = ~73K rows/year
-- ============================================================
CREATE TABLE centelha.reservoir_levels (
    ts              TIMESTAMPTZ NOT NULL,
    reservoir_id    INTEGER      NOT NULL REFERENCES centelha.reservoirs(id),
    stored_energy_pct NUMERIC(6,2),         -- % of useful storage
    stored_volume_hm3 NUMERIC(12,2),        -- volume in hm³
    inflow_m3s      NUMERIC(10,2),          -- natural inflow m³/s
    outflow_m3s     NUMERIC(10,2),
    spill_m3s       NUMERIC(10,2),
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);
SELECT create_hypertable('centelha.reservoir_levels', 'ts',
    chunk_time_interval => INTERVAL '6 months'
);

-- ============================================================
-- HYPERTABLE 5: Wind/Solar Capacity Factors (hourly, per plant)
-- For renewable generation forecasting
-- ============================================================
CREATE TABLE centelha.renewable_generation (
    ts              TIMESTAMPTZ NOT NULL,
    plant_id        INTEGER      NOT NULL REFERENCES centelha.power_plants(id),
    generation_mw   NUMERIC(10,2),
    capacity_factor NUMERIC(5,4),           -- 0.0000 to 1.0000
    curtailment_mw  NUMERIC(10,2),          -- curtailed generation
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);
SELECT create_hypertable('centelha.renewable_generation', 'ts',
    chunk_time_interval => INTERVAL '1 month'
);

-- ============================================================
-- HYPERTABLE 6: DEC/FEC Time-Series (monthly per concession)
-- For trend analysis and compliance tracking
-- ============================================================
CREATE TABLE centelha.outage_indicators (
    ts              TIMESTAMPTZ NOT NULL,   -- first of month
    concession_id   INTEGER NOT NULL REFERENCES centelha.distribution_concessions(id),
    dec_hours       NUMERIC(8,2),           -- duration of outages
    fec_count       NUMERIC(8,2),           -- frequency of outages
    dec_target      NUMERIC(8,2),           -- ANEEL target
    fec_target      NUMERIC(8,2),
    consumers_affected INTEGER,
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);
SELECT create_hypertable('centelha.outage_indicators', 'ts',
    chunk_time_interval => INTERVAL '1 year'
);
```

### 2.4 Continuous Aggregates

Pre-compute the analytics that power the dashboard and API:

```sql
-- ============================================================
-- CAGG 1: Daily generation mix per subsystem
-- Powers the "national energy mix" dashboard widget
-- ============================================================
CREATE MATERIALIZED VIEW centelha.gen_daily
WITH (timescaledb.continuous) AS
SELECT
    time_bucket('1 day', ts) AS day,
    subsystem,
    AVG(hydro_mw)   AS avg_hydro_mw,
    AVG(thermal_mw) AS avg_thermal_mw,
    AVG(wind_mw)    AS avg_wind_mw,
    AVG(solar_mw)   AS avg_solar_mw,
    AVG(nuclear_mw) AS avg_nuclear_mw,
    AVG(total_mw)   AS avg_total_mw,
    MAX(total_mw)   AS peak_total_mw,
    MIN(total_mw)   AS min_total_mw
FROM centelha.ons_generation
GROUP BY day, subsystem
WITH NO DATA;

SELECT add_continuous_aggregate_policy('centelha.gen_daily',
    start_offset  => INTERVAL '3 days',
    end_offset    => INTERVAL '1 hour',
    schedule_interval => INTERVAL '1 hour'
);

-- ============================================================
-- CAGG 2: Daily average PLD per subsystem
-- Powers free market intelligence module
-- ============================================================
CREATE MATERIALIZED VIEW centelha.pld_daily
WITH (timescaledb.continuous) AS
SELECT
    time_bucket('1 day', ts) AS day,
    subsystem,
    AVG(pld_brl_mwh)  AS avg_pld,
    MAX(pld_brl_mwh)  AS max_pld,
    MIN(pld_brl_mwh)  AS min_pld,
    AVG(cmo_brl_mwh)  AS avg_cmo
FROM centelha.energy_prices
GROUP BY day, subsystem
WITH NO DATA;

SELECT add_continuous_aggregate_policy('centelha.pld_daily',
    start_offset  => INTERVAL '7 days',
    end_offset    => INTERVAL '1 hour',
    schedule_interval => INTERVAL '1 hour'
);

-- ============================================================
-- CAGG 3: Weekly PLD (hierarchical — on top of daily)
-- For medium-term trend analysis
-- ============================================================
CREATE MATERIALIZED VIEW centelha.pld_weekly
WITH (timescaledb.continuous) AS
SELECT
    time_bucket('1 week', day) AS week,
    subsystem,
    AVG(avg_pld)  AS avg_pld,
    MAX(max_pld)  AS max_pld,
    MIN(min_pld)  AS min_pld
FROM centelha.pld_daily
GROUP BY week, subsystem
WITH NO DATA;

SELECT add_continuous_aggregate_policy('centelha.pld_weekly',
    start_offset  => INTERVAL '4 weeks',
    end_offset    => INTERVAL '1 day',
    schedule_interval => INTERVAL '1 day'
);

-- ============================================================
-- CAGG 4: Monthly reservoir storage (for hydro risk analysis)
-- ============================================================
CREATE MATERIALIZED VIEW centelha.reservoir_monthly
WITH (timescaledb.continuous) AS
SELECT
    time_bucket('1 month', ts) AS month,
    reservoir_id,
    AVG(stored_energy_pct) AS avg_stored_pct,
    MIN(stored_energy_pct) AS min_stored_pct,
    AVG(inflow_m3s)        AS avg_inflow
FROM centelha.reservoir_levels
GROUP BY month, reservoir_id
WITH NO DATA;

SELECT add_continuous_aggregate_policy('centelha.reservoir_monthly',
    start_offset  => INTERVAL '2 months',
    end_offset    => INTERVAL '1 day',
    schedule_interval => INTERVAL '1 day'
);
```

### 2.5 Compression & Retention Policies

```sql
-- Enable compression on hypertables after 30 days
ALTER TABLE centelha.ons_generation SET (
    timescaledb.compress,
    timescaledb.compress_segmentby = 'subsystem',
    timescaledb.compress_orderby = 'ts DESC'
);
SELECT add_compression_policy('centelha.ons_generation', INTERVAL '30 days');

ALTER TABLE centelha.energy_prices SET (
    timescaledb.compress,
    timescaledb.compress_segmentby = 'subsystem',
    timescaledb.compress_orderby = 'ts DESC'
);
SELECT add_compression_policy('centelha.energy_prices', INTERVAL '30 days');

ALTER TABLE centelha.renewable_generation SET (
    timescaledb.compress,
    timescaledb.compress_segmentby = 'plant_id',
    timescaledb.compress_orderby = 'ts DESC'
);
SELECT add_compression_policy('centelha.renewable_generation', INTERVAL '30 days');

-- Retention: keep raw data 5 years, continuous aggregates indefinitely
SELECT add_retention_policy('centelha.ons_generation', INTERVAL '5 years');
SELECT add_retention_policy('centelha.ons_load', INTERVAL '5 years');
SELECT add_retention_policy('centelha.energy_prices', INTERVAL '5 years');
-- CAGGs persist beyond raw data retention — historical analytics survive
```

### 2.6 Relational Tables (centelha.* schema)

```sql
-- ============================================================
-- Power plants (from ANEEL SIGA) — relational, not time-series
-- ============================================================
CREATE TABLE centelha.power_plants (
    id                  SERIAL PRIMARY KEY,
    aneel_code          VARCHAR(20) UNIQUE NOT NULL,
    name                VARCHAR(500),
    owner               VARCHAR(500),
    owner_cnpj          VARCHAR(18),
    fuel_type           VARCHAR(50),       -- solar/wind/hydro/thermal/nuclear/biomass
    capacity_kw         NUMERIC(12,2),
    capacity_granted_kw NUMERIC(12,2),
    status              VARCHAR(50),       -- operação/construção/outorga
    connection_type     VARCHAR(50),       -- SIN/isolado
    municipality_id     INTEGER REFERENCES shared.municipalities(id),
    location            GEOMETRY(Point, 4326),
    commissioning_date  DATE,
    source              VARCHAR(50) DEFAULT 'aneel_siga',
    ingested_at         TIMESTAMPTZ DEFAULT NOW(),
    updated_at          TIMESTAMPTZ DEFAULT NOW()
);
CREATE INDEX idx_plants_fuel ON centelha.power_plants(fuel_type);
CREATE INDEX idx_plants_status ON centelha.power_plants(status);
CREATE INDEX idx_plants_geom ON centelha.power_plants USING GIST(location);

-- ============================================================
-- Distributed Generation (3.7M+ records from ANEEL)
-- ============================================================
CREATE TABLE centelha.distributed_generation (
    id                  SERIAL PRIMARY KEY,
    aneel_code          VARCHAR(30),
    municipality_id     INTEGER REFERENCES shared.municipalities(id),
    concession_id       INTEGER REFERENCES centelha.distribution_concessions(id),
    technology          VARCHAR(50),       -- fotovoltaica/eólica/hídrica/biomassa
    capacity_kw         NUMERIC(10,2),
    consumer_class      VARCHAR(50),       -- residencial/comercial/industrial/rural
    connection_date     DATE,
    compensation_type   VARCHAR(50),       -- autoconsumo/remoto/compartilhado
    num_consumer_units  INTEGER,
    source              VARCHAR(50) DEFAULT 'aneel_dg',
    ingested_at         TIMESTAMPTZ DEFAULT NOW()
);
CREATE INDEX idx_dg_municipality ON centelha.distributed_generation(municipality_id);
CREATE INDEX idx_dg_concession ON centelha.distributed_generation(concession_id);
CREATE INDEX idx_dg_connection_date ON centelha.distributed_generation(connection_date);
CREATE INDEX idx_dg_technology ON centelha.distributed_generation(technology);
CREATE INDEX idx_dg_class ON centelha.distributed_generation(consumer_class);

-- ============================================================
-- Distribution Concessions (53 concessionaires)
-- ============================================================
CREATE TABLE centelha.distribution_concessions (
    id                      SERIAL PRIMARY KEY,
    name                    VARCHAR(255) NOT NULL,
    trading_name            VARCHAR(255),
    cnpj                    VARCHAR(18),
    concession_area         VARCHAR(500),
    states                  TEXT[],
    consumers_total         INTEGER,
    consumers_residential   INTEGER,
    consumers_commercial    INTEGER,
    consumers_industrial    INTEGER,
    network_km              NUMERIC(12,2),
    transformers_count      INTEGER,
    geom                    GEOMETRY(MultiPolygon, 4326),
    source                  VARCHAR(50) DEFAULT 'aneel',
    updated_at              TIMESTAMPTZ DEFAULT NOW()
);
CREATE INDEX idx_concessions_geom ON centelha.distribution_concessions USING GIST(geom);

-- ============================================================
-- Tariff Structure (per concession × consumer class)
-- ============================================================
CREATE TABLE centelha.tariff_structure (
    id                  SERIAL PRIMARY KEY,
    concession_id       INTEGER REFERENCES centelha.distribution_concessions(id),
    effective_date      DATE NOT NULL,
    consumer_class      VARCHAR(50),
    subgroup            VARCHAR(20),       -- B1, B2, B3, A1, A2, A3, A4
    tariff_energy       NUMERIC(8,5),      -- R$/kWh energy component (TE)
    tariff_tusd         NUMERIC(8,5),      -- R$/kWh distribution use charge
    tariff_demand       NUMERIC(8,4),      -- R$/kW demand charge
    tariff_peak         NUMERIC(8,5),      -- ponta
    tariff_offpeak      NUMERIC(8,5),      -- fora ponta
    bandeira_verde      NUMERIC(8,5),
    bandeira_amarela    NUMERIC(8,5),
    bandeira_vermelha1  NUMERIC(8,5),
    bandeira_vermelha2  NUMERIC(8,5),
    tusd_fio_b          NUMERIC(8,5),      -- NEW: Lei 14.300 grid usage fee for DG
    source              VARCHAR(50) DEFAULT 'aneel',
    ingested_at         TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(concession_id, effective_date, consumer_class, subgroup)
);

-- ============================================================
-- Reservoirs (for hydro risk module)
-- ============================================================
CREATE TABLE centelha.reservoirs (
    id                  SERIAL PRIMARY KEY,
    ons_code            VARCHAR(20) UNIQUE,
    name                VARCHAR(255),
    basin               VARCHAR(100),
    subsystem           VARCHAR(10),
    useful_volume_hm3   NUMERIC(12,2),
    max_storage_mwmonth NUMERIC(12,2),
    location            GEOMETRY(Point, 4326),
    source              VARCHAR(50) DEFAULT 'ons'
);

-- ============================================================
-- Solar Potential (per municipality, from INPE/INMET)
-- ============================================================
CREATE TABLE centelha.solar_potential (
    id                      SERIAL PRIMARY KEY,
    municipality_id         INTEGER UNIQUE REFERENCES shared.municipalities(id),
    avg_ghi_kwh_m2_day      NUMERIC(6,3),   -- Global Horizontal Irradiation
    avg_dni_kwh_m2_day      NUMERIC(6,3),   -- Direct Normal Irradiation
    avg_dhi_kwh_m2_day      NUMERIC(6,3),   -- Diffuse Horizontal Irradiation
    optimal_tilt_degrees    NUMERIC(4,1),
    annual_yield_kwh_kwp    NUMERIC(8,2),   -- kWh per kWp installed per year
    monthly_ghi             NUMERIC(6,3)[12],
    performance_ratio       NUMERIC(4,3) DEFAULT 0.80,
    source                  VARCHAR(50) DEFAULT 'inpe'
);

-- ============================================================
-- DG Market Intelligence (COMPUTED — the crown jewel)
-- Refreshed weekly by centelha-core Rust crate
-- ============================================================
CREATE TABLE centelha.dg_market_intelligence (
    id                              SERIAL PRIMARY KEY,
    municipality_id                 INTEGER REFERENCES shared.municipalities(id),
    concession_id                   INTEGER REFERENCES centelha.distribution_concessions(id),
    computed_date                   DATE NOT NULL,
    -- Market size
    installations_total             INTEGER,
    capacity_total_kw               NUMERIC(12,2),
    installations_per_1000_hh       NUMERIC(8,2),   -- per 1000 households
    penetration_pct                 NUMERIC(6,2),
    -- Growth
    growth_rate_mom                 NUMERIC(6,2),    -- month-over-month
    growth_rate_yoy                 NUMERIC(6,2),    -- year-over-year
    installations_last_30d          INTEGER,
    installations_last_90d          INTEGER,
    -- Technology mix
    avg_system_size_kw              NUMERIC(8,2),
    residential_pct                 NUMERIC(6,2),
    commercial_pct                  NUMERIC(6,2),
    industrial_pct                  NUMERIC(6,2),
    rural_pct                       NUMERIC(6,2),
    -- Economics
    local_tariff_avg                NUMERIC(8,5),    -- current avg residential tariff
    simple_payback_years            NUMERIC(4,1),
    lcoe_brl_kwh                    NUMERIC(8,5),    -- levelized cost of energy for DG
    tusd_fio_b_impact_pct           NUMERIC(6,2),    -- Lei 14.300 impact on payback
    -- Opportunity scoring
    market_potential_households     INTEGER,
    market_saturation_pct           NUMERIC(6,2),
    opportunity_score               SMALLINT,        -- 0-100 composite score
    competition_density             SMALLINT,        -- estimated active installers
    -- Metadata
    UNIQUE(municipality_id, computed_date)
);
CREATE INDEX idx_dg_intel_score ON centelha.dg_market_intelligence(opportunity_score DESC);
CREATE INDEX idx_dg_intel_date ON centelha.dg_market_intelligence(computed_date DESC);

-- ============================================================
-- Concession Performance Intelligence (COMPUTED)
-- ============================================================
CREATE TABLE centelha.concession_intelligence (
    id                          SERIAL PRIMARY KEY,
    concession_id               INTEGER REFERENCES centelha.distribution_concessions(id),
    computed_date               DATE NOT NULL,
    -- Quality indicators
    dec_actual                  NUMERIC(8,2),
    fec_actual                  NUMERIC(8,2),
    dec_target                  NUMERIC(8,2),
    fec_target                  NUMERIC(8,2),
    dec_compliance              BOOLEAN,
    fec_compliance              BOOLEAN,
    dec_trend                   VARCHAR(20),    -- improving/stable/deteriorating
    fec_trend                   VARCHAR(20),
    -- DG impact
    dg_installations            INTEGER,
    dg_capacity_mw              NUMERIC(10,2),
    dg_penetration_pct          NUMERIC(6,2),
    dg_growth_rate_yoy          NUMERIC(6,2),
    dg_revenue_impact_pct       NUMERIC(6,2),   -- estimated revenue erosion
    reverse_flow_risk           SMALLINT,       -- 0-100
    -- Financial health
    tariff_adequacy_score       SMALLINT,       -- 0-100
    operational_efficiency_score SMALLINT,
    investment_adequacy_score   SMALLINT,
    -- Composite
    overall_health_score        SMALLINT,       -- 0-100
    risk_score                  SMALLINT,       -- 0-100 (higher = more risk)
    next_tariff_review_date     DATE,
    -- Metadata
    UNIQUE(concession_id, computed_date)
);
```

---

## 3. COMPETITIVE LANDSCAPE — DETAILED ANALYSIS

### 3.1 Direct Competitors

#### Greener (greener.com.br)
- **What they do:** Semi-annual PDF reports on DG market (since ~2013). Strategic Report 2025 covers DG trends, installer surveys. Also runs events and courses.
- **Customers:** ~6,000 industry players respond to their surveys (solar installers, distributors, EPCs)
- **Revenue model:** Report sales + events + education. NOT SaaS.
- **Data sources:** Own surveys + ANEEL DG data (same data CENTELHA uses, but delivered as static PDFs)
- **Pricing:** Reports are gated behind lead-gen forms, likely R$2-10K per report
- **Weakness:** Backward-looking, no real-time data, no API, no AI-driven analytics. Reports are snapshots, not live intelligence.
- **CENTELHA advantage:** Always-on SaaS dashboard vs. semi-annual PDFs. Greener tells you what happened 6 months ago; CENTELHA tells you what's happening NOW and what will happen next.

#### Way2 Technology
- **What they do:** Energy metering/telemetry platform, recently launched curtailment analytics
- **Ownership:** 50% owned by Auren (major energy company post-merger with AES Brasil)
- **Customers:** Large consumers, concessionaires
- **Weakness:** Focused on measurement/contestation, not market intelligence. Captive to Auren ecosystem.
- **CENTELHA advantage:** Independent platform serving all market participants, not locked into one group

### 3.2 Adjacent Players (Not Direct Competitors)

| Player | What They Do | Relationship to CENTELHA |
|--------|-------------|-------------------------|
| Clarke Energia (Energisa) | Digital marketplace connecting free-market consumers with 70-90+ suppliers | Potential customer or partner — doesn't sell intelligence |
| Comerc Energia | Largest free-market manager (17% share, R$4.5B revenue) | Potential enterprise customer — internal analytics only |
| Matrix Energia | Largest independent trader (R$3B revenue) | Potential enterprise customer |
| 2W Ecobank | Energy bank/trader | Potential customer |
| Esfera Energia (Auren) | Commercializer with "Hudson" AI assistant sending WhatsApp insights | Closest to data intelligence, but captive to Auren; acquired 2024 |
| BBCE (Bolsa Brasileira) | Energy exchange offering forward curves and market data | Data source + potential partner for forward curve data |

### 3.3 International Players — Negligible Brazil Presence

| Player | Status | Threat Level |
|--------|--------|-------------|
| Kayrros | Being acquired by Energy Aspects (March 2026). Global satellite analytics, no Brazil electricity intelligence. | Low |
| SparkCognition | Operational AI (predictive maintenance). No confirmed Brazil operations. | Low |
| AutoGrid | Demand response optimization. No Brazil market presence. | Low |
| RatedPower | Solar/wind plant design software (Spain). Site design, not market intelligence. | Low (different segment) |
| Wood Mackenzie | Global energy analytics. Covers Brazil at macro level, not municipality-level intelligence. | Low-Medium |

### 3.4 Exploitable Gaps

1. **Real-time DG market intelligence** — Nobody does this. 10,000+ solar installers need it daily.
2. **PLD/CMO forecasting with ML** — CCEE provides raw data; nobody provides predictions.
3. **Curtailment forecasting** — R$370M+ annual losses, Way2 does basic analytics but not predictive.
4. **Cross-segment intelligence** — No platform spans DG + free market + grid + renewable siting.
5. **SME free-market migration intelligence** — 90M consumer units opening up, zero tools for the wave.
6. **Regtech for energy** — Automated regulatory monitoring (ANEEL resolutions, tariff changes).
7. **Climate-energy nexus** — Hydro inflows → reservoir risk → PLD impact → curtailment probability.

---

## 4. MODULE PRIORITIZATION — SEQUENCING & REVENUE PATH

### 4.1 Scoring Matrix

| Module | Market Size | Willingness to Pay | Pipeline Complexity | Competitive Gap | Speed to Revenue | **SCORE** |
|--------|------------|--------------------|--------------------|-----------------|-----------------|-----------|
| DG Intelligence | 10K+ installers | High (R$200-500/mo) | Low (structured CSV) | Huge (vs Greener PDFs) | Fast (self-serve) | **92** |
| Free Market Intelligence | 85K→90M consumers | Very High (R$500-5K) | Medium (CCEE APIs + ML) | Large | Medium (sales) | **85** |
| Energy-Water Cross (NASCENTE) | ~2,000 utilities | High (bundled) | Low (reuse NASCENTE) | Large | Fast (existing customers) | **78** |
| Concession Intelligence | 131 entities | Very High (R$10K+) | Medium | Medium | Slow (enterprise sales) | **62** |
| Renewable Siting | ~500 developers | High | High (rasters + ML) | Medium (global competitors) | Slow | **55** |
| Grid Planning | ~60 entities | Very High | Very High | Low (PSR dominates) | Very Slow | **40** |

### 4.2 Recommended Sequence

#### Phase 1: DG Intelligence (Weeks 1-8) → SHIP FIRST
- **Target:** 10,000-15,000 solar installer/EPC companies
- **Core value:** Real-time market sizing by municipality, competitive intelligence, lead scoring, payback calculators incorporating Lei 14.300 TUSD Fio B impact
- **Data pipeline:** ANEEL DG registry + tariffs + INMET solar + IBGE demographics → `dg_market_intelligence` computed table
- **Pricing:** R$199/mo (basic), R$499/mo (pro with API), R$999/mo (enterprise with custom reports)
- **Year 1 target:** 1,000-3,000 subscribers → R$2.4-18M ARR

#### Phase 2: Free Market Intelligence (Weeks 6-14, overlapping) → SHIP SECOND
- **Target:** Energy traders, commercializadoras, migration consultants, large consumers considering ACL
- **Core value:** PLD forecasting (ML on reservoir + weather + demand), savings calculator for captive→free migration, contract optimization
- **Data pipeline:** CCEE PLD + ONS generation/load/reservoir → TimescaleDB → ML models
- **Pricing:** R$500/mo (basic alerts), R$2,000/mo (forecasts + API), R$8,000/mo (portfolio optimization)
- **Year 1 target:** 200-500 subscribers → R$1.2-12M ARR

#### Phase 3: Energy-Water Cross Module (Weeks 12-18) → LEVERAGE NASCENTE
- **Target:** NASCENTE's existing water utility customers
- **Core value:** Pump schedule optimization against real ANEEL tariffs, solar DG feasibility for treatment plants, free market migration analysis
- **Data pipeline:** Reuse CENTELHA energy data + NASCENTE water operations data
- **Pricing:** R$2,000-5,000/mo as NASCENTE add-on (20-30% bundle discount)

---

## 5. CROSS-SELL STRATEGY — NASCENTE × PULSO × CENTELHA

### 5.1 The Water-Energy Nexus (STRONGEST)

Water utilities are Brazil's largest municipal energy consumers. The numbers:

- **Electricity = 16.8% of water utility operating expenses** (~R$9.2B/year nationally)
- **Pumping stations = 90%+ of that energy consumption** (24/7 operations)
- Water sector was the **fastest-growing segment in free market energy** for 25 of 36 months (2020-2022)
- **Sanepar (Paraná):** Migrated 74% of consumption (887 units) to free market, saving estimated R$620M over 5 years
- **Aegea:** 75% of consumption negotiated in ACL
- **Iguá:** 70% purchased through free market

**Every NASCENTE customer is a CENTELHA customer.** The pitch: "You're already optimizing your water operations with NASCENTE. Your second-largest cost is electricity. CENTELHA tells you when to pump, whether to install solar, and when to migrate to the free market."

### 5.2 The Telecom-Energy Connection (MODERATE)

ISPs depend on energy infrastructure in two ways:

- **Pole rental costs:** Energy distribution concessionaires own the poles that carry fiber. ISPs pay rental fees that can be 10x higher than what large telcos pay. Understanding concession area dynamics helps ISPs negotiate.
- **Tower/POP power:** Rural towers increasingly use solar for cost reduction. CENTELHA's renewable siting module helps Pulso customers plan off-grid solar for remote POPs.
- **Backup power:** Critical ISP infrastructure needs UPS/generator sizing — energy reliability data (DEC/FEC) from CENTELHA informs this.

### 5.3 Customer Overlap Matrix

| Customer Type | NASCENTE | CENTELHA | Pulso | Cross-Sell Path |
|--------------|----------|----------|-------|-----------------|
| Municipal water utility (SAAE) | PRIMARY | Energy optimization | Internet provider for their area | NASCENTE → CENTELHA energy module |
| Regional water concessionaire | PRIMARY | Free market migration + DG | ISP expansion in their area | NASCENTE → CENTELHA → Pulso data |
| Solar installer | — | PRIMARY | — | Pure CENTELHA |
| Energy trader | — | PRIMARY | — | Pure CENTELHA |
| ISP (small/medium) | — | Tower solar + energy costs | PRIMARY | Pulso → CENTELHA energy |
| Distribution concessionaire | Water in their area | Concession intelligence | ISP pole rental data | CENTELHA → data to NASCENTE/Pulso |
| Infrastructure investor | Water asset valuation | Energy asset valuation | Telecom asset valuation | ALL THREE — unified intelligence |

---

## 6. UNIFIED PLATFORM ARCHITECTURE — STANDALONE VS INTEGRATED

### 6.1 Recommendation: One Platform, Three Brands

**Architecture:** Single shared platform layer (invisible to customers) with three vertical-branded entry points.

**Why not a single mega-brand?**
- Solar installers don't care about water utilities. Water engineers don't care about ISP network planning.
- Each vertical has its own language, sales cycle, and buyer persona.
- Vertical branding allows focused marketing and SEO.

**Why not fully independent products?**
- 60% shared code would be duplicated and diverge over time.
- Cross-sell opportunities die when products can't share data.
- Infrastructure investor customers explicitly want multi-vertical intelligence.

### 6.2 Platform Layer (shared, invisible)

```
┌──────────────────────────────────────────────────────────┐
│                   SHARED PLATFORM LAYER                    │
│                                                            │
│  Auth/RBAC │ Geography (IBGE/H3) │ Billing │ Audit Log    │
│  shared-auth   shared-geo          shared-billing          │
│                                                            │
│  PostgreSQL (shared.* schema)                              │
│  ├── users, organizations, subscriptions                   │
│  ├── municipalities, census_tracts, h3_cells               │
│  ├── srtm_terrain, mapbiomas_landuse                       │
│  └── receita_federal_cnpj                                  │
│                                                            │
│  Next.js 14 │ Design System │ Map Component (Deck.gl)      │
│  FastAPI │ gRPC Gateway │ Redis Cache │ MinIO Storage       │
└──────────────────────────────────────────────────────────┘
         ↑              ↑              ↑
    ┌────┴────┐    ┌───┴────┐    ┌───┴────┐
    │ CENTELHA│    │NASCENTE│    │ PULSO  │
    │ Energy  │    │ Water  │    │Telecom │
    │         │    │        │    │        │
    │centelha │    │nascente│    │ pulso  │
    │  .*     │    │  .*    │    │  .*    │
    │ schema  │    │ schema │    │ schema │
    └─────────┘    └────────┘    └────────┘
```

### 6.3 What the Infrastructure Investor Sees

The ultimate enterprise deal: a single dashboard that shows energy concession health, water utility performance, and telecom coverage — all overlaid on the same geographic map. Nobody else in Brazil can offer this.

---

## 7. RUST CRATE STRUCTURE — SHARED WORKSPACE DESIGN

### 7.1 Flat Workspace Layout

Following the rust-analyzer pattern (200K+ lines, 32+ crates):

```
infraos/                          # Root workspace
├── Cargo.toml                    # Workspace manifest with [workspace.dependencies]
├── Cargo.lock
│
├── crates/
│   ├── shared-models/            # Domain types shared across all products
│   │   └── src/
│   │       ├── geography.rs      # Municipality, CensusTract, H3Cell
│   │       ├── auth.rs           # User, Organization, Role
│   │       └── lib.rs
│   │
│   ├── shared-db/                # Database pool, migrations, query helpers
│   │   └── src/
│   │       ├── pool.rs           # sqlx::PgPool configuration
│   │       ├── migrate.rs        # Refinery or sqlx migrations
│   │       └── lib.rs
│   │
│   ├── shared-ingest/            # Common ETL primitives (CKAN client, CSV parser)
│   │   └── src/
│   │       ├── ckan.rs           # Generic CKAN API v3 client
│   │       ├── csv_loader.rs     # Bulk CSV → COPY INTO
│   │       ├── scheduler.rs      # Cron-like task scheduling
│   │       └── lib.rs
│   │
│   ├── shared-api/               # Common API types, middleware, error handling
│   │   └── src/
│   │       ├── auth_middleware.rs
│   │       ├── error.rs
│   │       └── lib.rs
│   │
│   ├── centelha-core/            # Energy business logic + computed intelligence
│   │   └── src/
│   │       ├── dg_intelligence.rs    # DG market scoring, payback calculator
│   │       ├── concession_health.rs  # Concession performance scoring
│   │       ├── pld_forecast.rs       # PLD prediction model (calls Python ML via gRPC)
│   │       ├── tariff_engine.rs      # Tariff lookup + comparison engine
│   │       ├── migration_calc.rs     # Free market migration savings calculator
│   │       └── lib.rs
│   │
│   ├── centelha-ingest/          # Energy-specific data ingestion
│   │   └── src/
│   │       ├── aneel_siga.rs     # SIGA generation plants
│   │       ├── aneel_dg.rs       # DG registry (3.7M+ records)
│   │       ├── aneel_tariff.rs   # Tariff structure
│   │       ├── aneel_dec_fec.rs  # Outage indicators
│   │       ├── ons_generation.rs # ONS generation time-series
│   │       ├── ons_load.rs       # ONS demand data
│   │       ├── ons_reservoir.rs  # Reservoir levels
│   │       ├── ccee_pld.rs       # PLD settlement prices
│   │       ├── ccee_auction.rs   # Auction results
│   │       ├── inmet_solar.rs    # Solar irradiation from weather stations
│   │       └── lib.rs
│   │
│   ├── centelha-api/             # HTTP/gRPC API layer
│   │   └── src/
│   │       ├── routes/
│   │       │   ├── dg.rs         # /api/v1/dg/...
│   │       │   ├── concessions.rs
│   │       │   ├── prices.rs
│   │       │   ├── tariffs.rs
│   │       │   └── generation.rs
│   │       ├── main.rs
│   │       └── lib.rs
│   │
│   ├── centelha-service/         # gRPC server (heavy compute for Python/Next.js)
│   │   └── src/
│   │       ├── proto/
│   │       │   └── centelha.proto
│   │       └── main.rs
│   │
│   │ # NASCENTE crates (already built)
│   ├── nascente-core/
│   ├── nascente-ingest/
│   ├── nascente-api/
│   │
│   │ # PULSO crates (already built)
│   ├── pulso-core/
│   ├── pulso-ingest/
│   └── pulso-api/
│
├── ml/                           # Python ML models (called via gRPC)
│   ├── pld_forecast/             # XGBoost/LSTM for PLD prediction
│   ├── demand_forecast/          # Load forecasting
│   └── shared/                   # Common ML utilities
│
├── frontend/                     # Next.js 14 (shared across all products)
│   ├── apps/
│   │   ├── centelha/             # Energy-specific pages/components
│   │   ├── nascente/             # Water-specific pages/components
│   │   └── pulso/                # Telecom-specific pages/components
│   └── packages/
│       ├── ui/                   # Shared design system
│       ├── map/                  # Deck.gl/Mapbox shared map component
│       └── auth/                 # Shared auth components
│
└── migrations/                   # SQL migrations (all schemas)
    ├── V001__shared_base.sql
    ├── V002__centelha_relational.sql
    ├── V003__centelha_hypertables.sql
    ├── V004__centelha_caggs.sql
    ├── V005__centelha_compression.sql
    └── ...
```

### 7.2 Workspace Cargo.toml

```toml
[workspace]
members = [
    "crates/shared-models",
    "crates/shared-db",
    "crates/shared-ingest",
    "crates/shared-api",
    "crates/centelha-core",
    "crates/centelha-ingest",
    "crates/centelha-api",
    "crates/centelha-service",
    # nascente-* and pulso-* already exist
]
resolver = "2"

[workspace.dependencies]
# Shared across ALL crates — single version, no duplication
sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "chrono", "rust_decimal", "uuid"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
chrono = { version = "0.4", features = ["serde"] }
rust_decimal = { version = "1", features = ["serde-float"] }
uuid = { version = "1", features = ["v4", "serde"] }
tonic = "0.12"                    # gRPC
prost = "0.13"
reqwest = { version = "0.12", features = ["json"] }
tracing = "0.1"
tracing-subscriber = "0.3"
thiserror = "2"
anyhow = "1"
axum = "0.7"
geo = "0.28"
h3o = "0.6"                       # H3 spatial indexing
csv = "1"
```

---

## 8. DATA INGESTION PIPELINE — TECHNICAL SPECIFICATIONS

### 8.1 ANEEL DG Registry Ingestion (3.7M+ records)

The DG registry is the most critical dataset. Strategy: bulk CSV download + PostgreSQL COPY for initial load, then incremental via CKAN API for daily updates.

```
Flow:
1. GET bulk CSV from ANEEL CKAN (single file, ~500MB compressed)
2. Stream-parse CSV with Rust `csv` crate (zero-copy where possible)
3. Validate + transform: normalize municipality names → municipality_id FK
4. Bulk load via COPY INTO centelha.distributed_generation
5. Compute centelha.dg_market_intelligence aggregates
6. Schedule: daily incremental check via CKAN `datastore_search` with date filter
```

Expected performance: Full reload of 3.7M records in <5 minutes on modest hardware (PostgreSQL COPY is I/O-bound, not compute-bound).

### 8.2 ONS Time-Series Ingestion

```
Flow:
1. CKAN API: GET latest CSV/Parquet from dados.ons.org.br
2. Parse temporal data with chrono (handle BRT timezone → UTC)
3. UPSERT into TimescaleDB hypertables (ON CONFLICT DO UPDATE)
4. Continuous aggregates auto-refresh via policies
5. Schedule: hourly for generation/load, daily for reservoir
```

### 8.3 CCEE PLD Ingestion

```
Flow:
1. CCEE API: GET latest PLD data (hourly granularity)
2. Parse and validate against known subsystems
3. INSERT into centelha.energy_prices hypertable
4. Continuous aggregates compute daily/weekly rollups
5. Schedule: hourly during market hours, daily reconciliation
```

### 8.4 Shared CKAN Client (crates/shared-ingest/src/ckan.rs)

```rust
// Pseudocode for the shared CKAN client
pub struct CkanClient {
    base_url: String,     // e.g., "https://dadosabertos.aneel.gov.br"
    http: reqwest::Client,
}

impl CkanClient {
    pub async fn package_list(&self) -> Result<Vec<String>>;
    pub async fn package_show(&self, id: &str) -> Result<Package>;
    pub async fn datastore_search(
        &self,
        resource_id: &str,
        filters: Option<&serde_json::Value>,
        limit: u32,
        offset: u32,
    ) -> Result<DatastoreResult>;
    pub async fn download_csv(&self, url: &str) -> Result<impl AsyncRead>;
}
```

This client is shared across centelha-ingest, nascente-ingest, and pulso-ingest — all three agencies (ANEEL, ANA, Anatel) use CKAN.

---

## 9. RISK ANALYSIS & MITIGATIONS

### 9.1 Data Risks

| Risk | Probability | Impact | Mitigation |
|------|------------|--------|------------|
| ANEEL DG registry format change (SISGD→MMGD) | Medium | High | Build adapter layer; monitor ANEEL changelogs |
| ONS API rate limiting or auth requirements | Low | Medium | Cache aggressively in Redis; negotiate data partnership |
| CCEE restricting open data access | Low | High | Archive all historical data now; build redundant ingestion |
| INMET data gaps (station downtime) | Medium | Low | Spatial interpolation from neighboring stations |
| Data quality issues (duplicate DG records, wrong coordinates) | High | Medium | Validation pipeline with quarantine table for anomalies |

### 9.2 Market Risks

| Risk | Probability | Impact | Mitigation |
|------|------------|--------|------------|
| Greener pivots to SaaS | Medium | High | Ship fast; build features Greener can't (cross-vertical) |
| Auren/Way2 builds competing platform | Medium | Medium | Independence is the moat — serve ALL market participants |
| Free market opening delayed | Low | Medium | DG module is immune to this; diversified revenue |
| Economic downturn reduces DG investment | Low-Medium | Medium | Intelligence becomes MORE valuable during downturns (efficiency focus) |

### 9.3 Technical Risks

| Risk | Probability | Impact | Mitigation |
|------|------------|--------|------------|
| TimescaleDB performance at scale | Very Low | High | Compression + retention + hierarchical CAGGs; ClickHouse escape hatch |
| ML model accuracy for PLD forecasting | Medium | Medium | Ship with statistical models first; ML is Phase 2 |
| 3.7M DG records query performance | Low | Medium | Proper indexing + materialized views + H3 spatial bucketing |

---

## 10. IMPLEMENTATION ROADMAP — CENTELHA-ONLY FOCUS

### Week 1-2: Data Foundation
- [ ] Set up centelha.* schema + TimescaleDB hypertables + indexes
- [ ] Build centelha-ingest crate scaffolding (reuse shared-ingest CKAN client)
- [ ] Ingest ANEEL DG registry (full 3.7M+ records)
- [ ] Ingest ANEEL tariff structure (all 53 concessions)
- [ ] Ingest ANEEL SIGA power plants
- [ ] Ingest ANEEL concession area boundaries (PostGIS)
- [ ] Ingest ONS generation + load data (backfill 2 years)
- [ ] Ingest CCEE PLD prices (backfill 2 years)

### Week 3-4: DG Intelligence Core
- [ ] Build centelha-core: `dg_intelligence.rs` — compute market penetration per municipality
- [ ] Build centelha-core: `tariff_engine.rs` — tariff lookup across all concession/class combos
- [ ] Build payback calculator (incorporating Lei 14.300 TUSD Fio B)
- [ ] Compute first `dg_market_intelligence` table population
- [ ] Build opportunity scoring algorithm (irradiation × tariff × penetration × competition)
- [ ] Set up automated weekly refresh pipeline

### Week 5-6: DG Intelligence Frontend
- [ ] Municipality-level DG map (Deck.gl heatmap on H3 cells)
- [ ] DG market intelligence dashboard (top opportunities, trends, growth)
- [ ] Payback calculator UI (input: municipality + system size → output: payback, IRR, savings)
- [ ] Competitive landscape view (market share estimation per municipality)
- [ ] Alert system: new high-opportunity municipalities

### Week 7-8: DG Intelligence Polish + Launch
- [ ] API endpoints for DG intelligence (REST, documented with OpenAPI)
- [ ] Onboarding flow for solar installer customers
- [ ] Billing integration (Stripe or Brazilian gateway)
- [ ] Beta launch with 50-100 solar installers
- [ ] Iterate based on feedback

### Week 8-10: Free Market Intelligence - Data
- [ ] Ingest ONS reservoir levels (daily backfill)
- [ ] Ingest CCEE auction results
- [ ] Build PLD time-series analysis (statistical models first)
- [ ] Build free market savings calculator
- [ ] Set up continuous aggregates for PLD daily/weekly/monthly

### Week 10-14: Free Market Intelligence - Product
- [ ] PLD dashboard (real-time price, historical trends, subsystem comparison)
- [ ] Savings calculator: captive tariff → free market comparison
- [ ] Reservoir risk indicator (hydro inflow → PLD impact visualization)
- [ ] Basic PLD forecast (ARIMA/Prophet, before full ML)
- [ ] Contract optimization suggestions

### Week 14-18: Energy-Water Cross Module
- [ ] Connect CENTELHA tariff engine to NASCENTE pump operations
- [ ] Pump schedule optimization against real tariff curves
- [ ] Solar DG feasibility for water treatment plants
- [ ] Free market migration analysis for water utilities
- [ ] Combined water + energy dashboard for utility customers

---

## APPENDIX A: KEY ANEEL CKAN RESOURCE IDs

These need to be validated at build time (they can change):

```
# Validate with:
# curl https://dadosabertos.aneel.gov.br/api/3/action/package_show?id={dataset_name}

# Known dataset names (stable):
siga-sistema-de-informacoes-de-geracao-da-aneel
relacao-de-empreendimentos-de-geracao-distribuida     # DG registry
tarifas-de-energia-eletrica
dec-fec-indicadores-de-continuidade
base-de-dados-geografica-da-distribuidora-bdgd
```

## APPENDIX B: ENVIRONMENT & DEPENDENCIES

```
PostgreSQL 16 + PostGIS 3.4 + TimescaleDB 2.x
Rust 1.76+ (edition 2021)
Python 3.11+ (ML models only)
Node.js 20+ (Next.js 14 frontend)
Redis 7+ (cache layer)
MinIO (S3-compatible for raw file storage)
```

## APPENDIX C: KEY REGULATORY REFERENCES

- **Lei 14.300/2022** — Marco Legal da Micro e Minigeração Distribuída. Introduced TUSD Fio B grid usage fee for new DG installations starting 2025. Critical for payback calculations.
- **Portaria MME 50/2022** — Free market opening timeline
- **MP 1.300/2025** — Mandates full market opening: industrial/commercial low-voltage by Aug 2026, residential by Dec 2027
- **REN ANEEL 1.000/2021** — Consolidated procedures for distribution (PRODIST)
- **REN ANEEL 482/2012** (now superseded by Lei 14.300) — Original net metering rules

---

*This document accompanies `centelha-energy-platform-spec.tar.gz` and should be included in the project repository as `CENTELHA_STRATEGIC_ANNEX.md`.*
