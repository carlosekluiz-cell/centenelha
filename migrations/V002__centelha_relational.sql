-- V002: CENTELHA relational tables — power plants, DG, concessions, tariffs, reservoirs, solar

CREATE SCHEMA IF NOT EXISTS centelha;

-- Distribution Concessions (53 concessionaires)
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

-- Power plants (from ANEEL SIGA)
CREATE TABLE centelha.power_plants (
    id                  SERIAL PRIMARY KEY,
    aneel_code          VARCHAR(20) UNIQUE NOT NULL,
    name                VARCHAR(500),
    owner               VARCHAR(500),
    owner_cnpj          VARCHAR(18),
    fuel_type           VARCHAR(50),
    capacity_kw         NUMERIC(12,2),
    capacity_granted_kw NUMERIC(12,2),
    status              VARCHAR(50),
    connection_type     VARCHAR(50),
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
CREATE INDEX idx_plants_municipality ON centelha.power_plants(municipality_id);

-- Distributed Generation (3.7M+ records from ANEEL)
CREATE TABLE centelha.distributed_generation (
    id                  SERIAL PRIMARY KEY,
    aneel_code          VARCHAR(30),
    municipality_id     INTEGER REFERENCES shared.municipalities(id),
    concession_id       INTEGER REFERENCES centelha.distribution_concessions(id),
    technology          VARCHAR(50),
    capacity_kw         NUMERIC(10,2),
    consumer_class      VARCHAR(50),
    connection_date     DATE,
    compensation_type   VARCHAR(50),
    num_consumer_units  INTEGER,
    source              VARCHAR(50) DEFAULT 'aneel_dg',
    ingested_at         TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_dg_municipality ON centelha.distributed_generation(municipality_id);
CREATE INDEX idx_dg_concession ON centelha.distributed_generation(concession_id);
CREATE INDEX idx_dg_connection_date ON centelha.distributed_generation(connection_date);
CREATE INDEX idx_dg_technology ON centelha.distributed_generation(technology);
CREATE INDEX idx_dg_class ON centelha.distributed_generation(consumer_class);

-- Tariff Structure (per concession x consumer class)
CREATE TABLE centelha.tariff_structure (
    id                  SERIAL PRIMARY KEY,
    concession_id       INTEGER REFERENCES centelha.distribution_concessions(id),
    effective_date      DATE NOT NULL,
    consumer_class      VARCHAR(50),
    subgroup            VARCHAR(20),
    tariff_energy       NUMERIC(8,5),
    tariff_tusd         NUMERIC(8,5),
    tariff_demand       NUMERIC(8,4),
    tariff_peak         NUMERIC(8,5),
    tariff_offpeak      NUMERIC(8,5),
    bandeira_verde      NUMERIC(8,5),
    bandeira_amarela    NUMERIC(8,5),
    bandeira_vermelha1  NUMERIC(8,5),
    bandeira_vermelha2  NUMERIC(8,5),
    tusd_fio_b          NUMERIC(8,5),
    source              VARCHAR(50) DEFAULT 'aneel',
    ingested_at         TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(concession_id, effective_date, consumer_class, subgroup)
);

-- Reservoirs (for hydro risk module)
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

-- Solar Potential (per municipality)
CREATE TABLE centelha.solar_potential (
    id                      SERIAL PRIMARY KEY,
    municipality_id         INTEGER UNIQUE REFERENCES shared.municipalities(id),
    avg_ghi_kwh_m2_day      NUMERIC(6,3),
    avg_dni_kwh_m2_day      NUMERIC(6,3),
    avg_dhi_kwh_m2_day      NUMERIC(6,3),
    optimal_tilt_degrees    NUMERIC(4,1),
    annual_yield_kwh_kwp    NUMERIC(8,2),
    monthly_ghi             NUMERIC(6,3)[12],
    performance_ratio       NUMERIC(4,3) DEFAULT 0.80,
    source                  VARCHAR(50) DEFAULT 'inpe'
);
