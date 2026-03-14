-- V003: CENTELHA hypertables — time-series tables with TimescaleDB

-- HYPERTABLE 1: ONS Generation by Source (semi-hourly)
CREATE TABLE centelha.ons_generation (
    ts              TIMESTAMPTZ NOT NULL,
    subsystem       VARCHAR(10)  NOT NULL,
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
SELECT add_dimension('centelha.ons_generation', 'subsystem', 4);
CREATE INDEX idx_ons_gen_subsystem_ts ON centelha.ons_generation (subsystem, ts DESC);

-- HYPERTABLE 2: ONS Load/Demand (semi-hourly)
CREATE TABLE centelha.ons_load (
    ts              TIMESTAMPTZ NOT NULL,
    subsystem       VARCHAR(10)  NOT NULL,
    load_mw         NUMERIC(10,2) NOT NULL,
    load_verified_mw NUMERIC(10,2),
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);

SELECT create_hypertable('centelha.ons_load', 'ts',
    chunk_time_interval => INTERVAL '1 month'
);
SELECT add_dimension('centelha.ons_load', 'subsystem', 4);
CREATE INDEX idx_ons_load_subsystem_ts ON centelha.ons_load (subsystem, ts DESC);

-- HYPERTABLE 3: Energy Prices — PLD/CMO (hourly, from CCEE)
CREATE TABLE centelha.energy_prices (
    ts              TIMESTAMPTZ NOT NULL,
    subsystem       VARCHAR(10)  NOT NULL,
    pld_brl_mwh     NUMERIC(8,2),
    cmo_brl_mwh     NUMERIC(8,2),
    price_floor     NUMERIC(8,2),
    price_cap       NUMERIC(8,2),
    source          VARCHAR(20) DEFAULT 'ccee',
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);

SELECT create_hypertable('centelha.energy_prices', 'ts',
    chunk_time_interval => INTERVAL '3 months'
);
SELECT add_dimension('centelha.energy_prices', 'subsystem', 4);
CREATE INDEX idx_prices_subsystem_ts ON centelha.energy_prices (subsystem, ts DESC);

-- HYPERTABLE 4: Reservoir Levels (daily)
CREATE TABLE centelha.reservoir_levels (
    ts              TIMESTAMPTZ NOT NULL,
    reservoir_id    INTEGER      NOT NULL REFERENCES centelha.reservoirs(id),
    stored_energy_pct NUMERIC(6,2),
    stored_volume_hm3 NUMERIC(12,2),
    inflow_m3s      NUMERIC(10,2),
    outflow_m3s     NUMERIC(10,2),
    spill_m3s       NUMERIC(10,2),
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);

SELECT create_hypertable('centelha.reservoir_levels', 'ts',
    chunk_time_interval => INTERVAL '6 months'
);
CREATE INDEX idx_reservoir_levels_id_ts ON centelha.reservoir_levels (reservoir_id, ts DESC);

-- HYPERTABLE 5: Renewable Generation (hourly, per plant)
CREATE TABLE centelha.renewable_generation (
    ts              TIMESTAMPTZ NOT NULL,
    plant_id        INTEGER      NOT NULL REFERENCES centelha.power_plants(id),
    generation_mw   NUMERIC(10,2),
    capacity_factor NUMERIC(5,4),
    curtailment_mw  NUMERIC(10,2),
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);

SELECT create_hypertable('centelha.renewable_generation', 'ts',
    chunk_time_interval => INTERVAL '1 month'
);
CREATE INDEX idx_renewable_gen_plant_ts ON centelha.renewable_generation (plant_id, ts DESC);

-- HYPERTABLE 6: DEC/FEC Outage Indicators (monthly per concession)
CREATE TABLE centelha.outage_indicators (
    ts              TIMESTAMPTZ NOT NULL,
    concession_id   INTEGER NOT NULL REFERENCES centelha.distribution_concessions(id),
    dec_hours       NUMERIC(8,2),
    fec_count       NUMERIC(8,2),
    dec_target      NUMERIC(8,2),
    fec_target      NUMERIC(8,2),
    consumers_affected INTEGER,
    ingested_at     TIMESTAMPTZ DEFAULT NOW()
);

SELECT create_hypertable('centelha.outage_indicators', 'ts',
    chunk_time_interval => INTERVAL '1 year'
);
CREATE INDEX idx_outage_concession_ts ON centelha.outage_indicators (concession_id, ts DESC);
