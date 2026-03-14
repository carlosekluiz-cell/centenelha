-- V004: CENTELHA continuous aggregates

-- CAGG 1: Daily generation mix per subsystem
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

-- CAGG 2: Daily average PLD per subsystem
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

-- CAGG 3: Weekly PLD (hierarchical — on top of daily)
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

-- CAGG 4: Monthly reservoir storage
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
    start_offset  => INTERVAL '3 months',
    end_offset    => INTERVAL '1 day',
    schedule_interval => INTERVAL '1 day'
);
