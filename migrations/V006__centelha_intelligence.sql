-- V006: CENTELHA computed intelligence tables

-- DG Market Intelligence (computed weekly by centelha-core)
CREATE TABLE centelha.dg_market_intelligence (
    id                              SERIAL PRIMARY KEY,
    municipality_id                 INTEGER REFERENCES shared.municipalities(id),
    concession_id                   INTEGER REFERENCES centelha.distribution_concessions(id),
    computed_date                   DATE NOT NULL,
    -- Market size
    installations_total             INTEGER,
    capacity_total_kw               NUMERIC(12,2),
    installations_per_1000_hh       NUMERIC(8,2),
    penetration_pct                 NUMERIC(6,2),
    -- Growth
    growth_rate_mom                 NUMERIC(6,2),
    growth_rate_yoy                 NUMERIC(6,2),
    installations_last_30d          INTEGER,
    installations_last_90d          INTEGER,
    -- Technology mix
    avg_system_size_kw              NUMERIC(8,2),
    residential_pct                 NUMERIC(6,2),
    commercial_pct                  NUMERIC(6,2),
    industrial_pct                  NUMERIC(6,2),
    rural_pct                       NUMERIC(6,2),
    -- Economics
    local_tariff_avg                NUMERIC(8,5),
    simple_payback_years            NUMERIC(4,1),
    lcoe_brl_kwh                    NUMERIC(8,5),
    tusd_fio_b_impact_pct           NUMERIC(6,2),
    -- Opportunity scoring
    market_potential_households     INTEGER,
    market_saturation_pct           NUMERIC(6,2),
    opportunity_score               SMALLINT,
    competition_density             SMALLINT,
    -- Constraints
    UNIQUE(municipality_id, computed_date)
);

CREATE INDEX idx_dg_intel_score ON centelha.dg_market_intelligence(opportunity_score DESC);
CREATE INDEX idx_dg_intel_date ON centelha.dg_market_intelligence(computed_date DESC);
CREATE INDEX idx_dg_intel_municipality ON centelha.dg_market_intelligence(municipality_id);

-- Concession Performance Intelligence (computed weekly)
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
    dec_trend                   VARCHAR(20),
    fec_trend                   VARCHAR(20),
    -- DG impact
    dg_installations            INTEGER,
    dg_capacity_mw              NUMERIC(10,2),
    dg_penetration_pct          NUMERIC(6,2),
    dg_growth_rate_yoy          NUMERIC(6,2),
    dg_revenue_impact_pct       NUMERIC(6,2),
    reverse_flow_risk           SMALLINT,
    -- Financial health
    tariff_adequacy_score       SMALLINT,
    operational_efficiency_score SMALLINT,
    investment_adequacy_score   SMALLINT,
    -- Composite
    overall_health_score        SMALLINT,
    risk_score                  SMALLINT,
    next_tariff_review_date     DATE,
    -- Constraints
    UNIQUE(concession_id, computed_date)
);

CREATE INDEX idx_concession_intel_health ON centelha.concession_intelligence(overall_health_score DESC);
CREATE INDEX idx_concession_intel_date ON centelha.concession_intelligence(computed_date DESC);
