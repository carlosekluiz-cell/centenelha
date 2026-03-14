-- V001: Shared base schema — geography, auth, extensions
-- CENTELHA uses shared.* schema for cross-platform data

CREATE SCHEMA IF NOT EXISTS shared;

-- Extensions
CREATE EXTENSION IF NOT EXISTS postgis;
CREATE EXTENSION IF NOT EXISTS timescaledb;
CREATE EXTENSION IF NOT EXISTS pg_trgm;
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Users
CREATE TABLE IF NOT EXISTS shared.users (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email           VARCHAR(255) UNIQUE NOT NULL,
    name            VARCHAR(255) NOT NULL,
    password_hash   VARCHAR(255),
    organization_id UUID,
    role            VARCHAR(50) NOT NULL DEFAULT 'viewer',
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Organizations
CREATE TABLE IF NOT EXISTS shared.organizations (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name        VARCHAR(255) NOT NULL,
    cnpj        VARCHAR(18),
    plan        VARCHAR(50) NOT NULL DEFAULT 'basic',
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE shared.users
    ADD CONSTRAINT fk_users_org FOREIGN KEY (organization_id)
    REFERENCES shared.organizations(id) ON DELETE SET NULL;

-- Municipalities (IBGE)
CREATE TABLE IF NOT EXISTS shared.municipalities (
    id              SERIAL PRIMARY KEY,
    ibge_code       VARCHAR(7) UNIQUE NOT NULL,
    name            VARCHAR(255) NOT NULL,
    state           VARCHAR(50) NOT NULL,
    state_abbr      VARCHAR(2) NOT NULL,
    mesoregion      VARCHAR(255),
    microregion     VARCHAR(255),
    population      INTEGER,
    households      INTEGER,
    area_km2        NUMERIC(12,2),
    latitude        NUMERIC(10,7),
    longitude       NUMERIC(10,7),
    geom            GEOMETRY(MultiPolygon, 4326),
    updated_at      TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_municipalities_ibge ON shared.municipalities(ibge_code);
CREATE INDEX IF NOT EXISTS idx_municipalities_state ON shared.municipalities(state_abbr);
CREATE INDEX IF NOT EXISTS idx_municipalities_name_trgm ON shared.municipalities USING GIN (name gin_trgm_ops);
CREATE INDEX IF NOT EXISTS idx_municipalities_geom ON shared.municipalities USING GIST(geom);

-- Census tracts
CREATE TABLE IF NOT EXISTS shared.census_tracts (
    id              SERIAL PRIMARY KEY,
    ibge_code       VARCHAR(15) UNIQUE NOT NULL,
    municipality_id INTEGER REFERENCES shared.municipalities(id),
    tract_type      VARCHAR(50),
    population      INTEGER,
    households      INTEGER,
    income_avg      NUMERIC(10,2),
    geom            GEOMETRY(MultiPolygon, 4326)
);

CREATE INDEX IF NOT EXISTS idx_census_municipality ON shared.census_tracts(municipality_id);

-- H3 cells
CREATE TABLE IF NOT EXISTS shared.h3_cells (
    id              BIGSERIAL PRIMARY KEY,
    h3_index        VARCHAR(16) UNIQUE NOT NULL,
    resolution      SMALLINT NOT NULL,
    municipality_id INTEGER REFERENCES shared.municipalities(id),
    latitude        NUMERIC(10,7) NOT NULL,
    longitude       NUMERIC(10,7) NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_h3_resolution ON shared.h3_cells(resolution);
CREATE INDEX IF NOT EXISTS idx_h3_municipality ON shared.h3_cells(municipality_id);
