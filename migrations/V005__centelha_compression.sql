-- V005: CENTELHA compression and retention policies

-- Compression on ons_generation
ALTER TABLE centelha.ons_generation SET (
    timescaledb.compress,
    timescaledb.compress_segmentby = 'subsystem',
    timescaledb.compress_orderby = 'ts DESC'
);
SELECT add_compression_policy('centelha.ons_generation', INTERVAL '30 days');

-- Compression on energy_prices
ALTER TABLE centelha.energy_prices SET (
    timescaledb.compress,
    timescaledb.compress_segmentby = 'subsystem',
    timescaledb.compress_orderby = 'ts DESC'
);
SELECT add_compression_policy('centelha.energy_prices', INTERVAL '30 days');

-- Compression on renewable_generation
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
