# CENTELHA — AI-Powered Energy Distribution Intelligence Platform for Brazil

## "Inteligência para cada kilowatt"

---

## THE OPPORTUNITY

Brazil's electricity sector is the largest in Latin America. R$100+ billion in investments expected by 2029. Three simultaneous disruptions:

1. **Distributed generation explosion**: 3.7+ million solar installations as of mid-2025, 99% solar PV, growing exponentially since ANEEL net metering (2012). Law 14.300/2022 changed the rules — massive market restructuring.

2. **Free market expansion (Mercado Livre)**: Consumers above 500kW can choose their energy provider. Threshold dropping progressively. Eventually ALL consumers will have choice. R$200B+ market opening up.

3. **Grid modernization**: R$11.3 billion in transmission auctions (2025-2026 alone). R$4 billion/year in distribution network investment. Smart grids, battery storage, digital substations.

The 53 distribution concessionaires (Enel, CPFL, Energisa, Equatorial, Neoenergia, Light, CEMIG, COPEL, etc.) are scrambling to adapt. They need intelligence tools. The 3.7 million distributed generators need optimization tools. The free market participants need trading intelligence.

**Nobody serves them with a data-first AI platform built on Brazilian open data.**

---

## DATA FOUNDATION — ALL PUBLIC, ALL FREE

### ANEEL Open Data (dadosabertos.aneel.gov.br)
- **SIGA** (Generation Information System): Every power plant in Brazil — location, capacity, fuel, status, owner, grid connection. Real-time registry.
- **BIG** (Generation Bank): Historical generation data per plant.
- **Distributed Generation Registry**: Every single DG installation — location, capacity, installation date, technology, connection type, consumer class. 3.7+ million records and growing daily.
- **Tariff data**: Every distribution concession's tariff structure — residential, commercial, industrial, peak/off-peak, demand charges, flags (bandeira). Updated at each tariff review.
- **DEC/FEC** (outage indicators): Duration and frequency of power interruptions per concession area, per feeder, per transformer. Monthly.
- **Compensation**: Energy credit balances for DG installations.
- **Concession areas**: Geographic boundaries of all 53 distribution concessions.
- **Transmission auctions**: All planned and contracted transmission expansion.
- **PRODIST**: Technical procedures for distribution — voltage levels, power quality, connection standards.

### ONS Open Data (ons.org.br)
- **Real-time generation**: Hourly generation by source (hydro, thermal, wind, solar, nuclear) per subsystem (SE/CO, S, NE, N).
- **Load data**: Hourly demand per subsystem.
- **Reservoir levels**: Daily storage for all major hydro reservoirs.
- **PLD/CMO**: Weekly/hourly marginal cost of energy (the price signal for the free market).
- **SIN data**: National Interconnected System topology, capacities, constraints.

### CCEE Open Data (ccee.org.br)
- **Free market data**: Contracted quantities, settlement prices, bilateral contracts.
- **Auction results**: All energy auction results (A-3, A-5, A-6, reserve, existing).
- **MRE**: Energy Reallocation Mechanism data for hydro generators.

### EPE (Energy Research Company)
- **PDE**: Ten-Year Energy Expansion Plan (demand projections, planned capacity).
- **BEN**: National Energy Balance (comprehensive annual energy statistics).
- **Webmap**: Geo-referenced database of all energy infrastructure.

### Other Sources
- **IBGE**: Demographics (same as NASCENTE/PULSO — shared infrastructure).
- **INMET**: Solar irradiation, wind speed (for DG potential assessment).
- **INPE/MapBiomas**: Land use (for solar farm suitability).
- **SRTM**: Terrain (for wind potential, transmission routing).
- **Receita Federal CNPJ**: Corporate structure of energy companies.
- **basedosdados.org**: Pre-cleaned cross-referenced datasets.

---

## PLATFORM MODULES

### Module 1: Distribution Concession Intelligence
**For:** Distribution companies (concessionaires), regulators, investors

Track every distribution concession in Brazil:
- Technical performance: DEC/FEC (outage indicators) ranked and benchmarked
- Financial performance: tariff adequacy, revenue, OPEX, CAPEX, investment per consumer
- DG penetration: how much distributed generation exists in each concession, growth rate, revenue impact
- Regulatory compliance: ANEEL quality targets vs actual performance
- Concession valuation: DCF models for concession renewal/transfer bidding

**Key intelligence:**
"Concession X has DEC 3x above ANEEL target, DG penetration growing 40%/year eroding revenue base, tariff review due in 2026. Risk: concession termination. Opportunity: acquisition at discount."

### Module 2: Distributed Generation Intelligence
**For:** Solar installers, EPCs, DG aggregators, financiers

Every DG installation in Brazil, analyzed:
- Market penetration by municipality (installations per 1000 households)
- Growth rate by region, technology, consumer class
- Saturated vs underserved markets (where to sell next?)
- Payback calculator per municipality (using local tariff + irradiation + consumption pattern)
- Competitive landscape: which installers operate where, market share estimation
- Revenue impact on distribution companies (how much net metering costs each concession)

**Key intelligence:**
"Municipality X has 2% DG penetration, 4.5 kWh/m²/day irradiation, tariff R$0.92/kWh — payback 3.2 years. Nearest competitor installer is 150km away. Market potential: 12,000 households."

### Module 3: Free Market Intelligence
**For:** Energy traders, large consumers, commercializadoras

The Mercado Livre is expanding. Every consumer above 500kW can choose.
- PLD/CMO price forecasting (ML on historical + hydro reservoir + weather)
- Contract analysis: optimal contracting strategy (short vs long, bilateral vs pool)
- Consumer migration potential: which industrial/commercial consumers should migrate to free market
- Savings calculator: "If you migrate, save R$X/year based on your consumption profile"
- Risk analysis: price volatility, hydrological risk, regulatory risk

**Key intelligence:**
"Industrial consumer Y (CNPJ from Receita Federal, energy-intensive CNAE codes) spends ~R$2M/year on electricity at captive tariff. Free market price currently 30% lower. Estimated annual savings: R$600K."

### Module 4: Grid Planning Intelligence
**For:** Transmission companies, EPE, MME, ANEEL

- Transmission bottleneck identification from ONS data
- Substation capacity utilization from ANEEL data
- DG impact on grid (reverse flow, voltage issues) per feeder/transformer
- Optimal battery storage placement (where DG peaks cause problems)
- Transmission expansion ROI analysis (cost vs congestion relief)

### Module 5: Energy Optimization for Water Utilities (CROSS-SELL WITH NASCENTE!)
**For:** Water and sanitation operators (same customers as NASCENTE!)

Water utilities are the largest energy consumers in municipalities. This module specifically serves them:
- Pump schedule optimization against REAL ANEEL tariffs (already in NASCENTE, enhanced)
- Solar DG feasibility for water/sewage treatment plants
- Free market migration analysis for large water utilities
- Battery storage analysis for peak shaving at pump stations
- Combined water + energy optimization

**This is the bridge between NASCENTE and CENTELHA. Same customer, complementary value.**

### Module 6: Renewable Energy Siting
**For:** Solar/wind developers, investors, landowners

- Solar irradiation map (from INPE/INMET) per municipality
- Wind potential map (INMET + terrain from SRTM)
- Grid connection availability (proximity to substations with capacity)
- Land use suitability (MapBiomas — avoid forest, indigenous, conservation)
- Environmental licensing complexity (ICMBio/IBAMA zones)
- Revenue projection (PLD forecasts + auction prices)

---

## TECHNOLOGY STACK (Shared Architecture with NASCENTE/PULSO)

```
┌─────────────────────────────────────────────────────────┐
│                     CENTELHA PLATFORM                     │
├──────────┬──────────────────────────────────────────────┤
│ Next.js  │  Deck.gl/Mapbox  │  Side Panel  │  Reports   │
│ 14       │  Map-first UI    │  380px       │  WeasyPrint│
├──────────┼──────────────────────────────────────────────┤
│ FastAPI  │  REST + gRPC client to Rust                   │
├──────────┼──────────────────────────────────────────────┤
│ ML       │  XGBoost: PLD forecasting, demand prediction  │
│ Models   │  LSTM: price time series, consumption patterns│
│          │  GNN: grid topology optimization              │
├──────────┼──────────────────────────────────────────────┤
│ Rust     │  centelha-grid     (power flow, load flow)    │
│ Compute  │  centelha-solar    (irradiation, PV sizing)   │
│          │  centelha-market   (PLD models, portfolio)    │
│          │  centelha-spatial  (H3, grid topology)        │
│          │  centelha-bulk     (ANEEL/ONS batch process)  │
│          │  centelha-service  (gRPC server)              │
├──────────┼──────────────────────────────────────────────┤
│ Data     │  PostgreSQL 16 + PostGIS 3.4                  │
│ Layer    │  TimescaleDB (PLD, generation, load series)   │
│          │  Redis (cache)  │  MinIO (raw files)          │
└──────────┴──────────────────────────────────────────────┘
```

### Shared Infrastructure with NASCENTE/PULSO:
- Same PostgreSQL instance (different schemas)
- Same IBGE municipalities, census tracts, H3 cells
- Same SRTM terrain data
- Same ANEEL energy data (already ingested for NASCENTE pump optimization)
- Same frontend framework, design system, auth system
- ~60% code reuse from NASCENTE/PULSO

---

## DATABASE — KEY TABLES (in addition to shared tables)

```sql
-- Every power plant in Brazil (from ANEEL SIGA)
CREATE TABLE power_plants (
    id SERIAL PRIMARY KEY,
    aneel_code VARCHAR(20) UNIQUE,
    name VARCHAR(500),
    owner VARCHAR(500),
    owner_cnpj VARCHAR(18),
    fuel_type VARCHAR(50),           -- solar/wind/hydro/thermal/nuclear/biomass
    capacity_kw NUMERIC(12,2),
    capacity_granted_kw NUMERIC(12,2),
    status VARCHAR(50),              -- operação/construção/outorga
    connection_type VARCHAR(50),     -- SIN/isolado
    municipality_id INTEGER REFERENCES municipalities(id),
    location GEOMETRY(Point, 4326),
    commissioning_date DATE,
    source VARCHAR(50) DEFAULT 'aneel_siga'
);

-- Every DG installation (3.7M+ records from ANEEL)
CREATE TABLE distributed_generation (
    id SERIAL PRIMARY KEY,
    aneel_code VARCHAR(30),
    municipality_id INTEGER REFERENCES municipalities(id),
    concession_id INTEGER REFERENCES distribution_concessions(id),
    technology VARCHAR(50),          -- fotovoltaica/eólica/hídrica/biomassa
    capacity_kw NUMERIC(10,2),
    consumer_class VARCHAR(50),      -- residencial/comercial/industrial/rural
    connection_date DATE,
    compensation_type VARCHAR(50),   -- autoconsumo/remoto/compartilhado
    num_consumer_units INTEGER,
    source VARCHAR(50) DEFAULT 'aneel_dg'
);

-- Distribution concessions (53 concessionaires)
CREATE TABLE distribution_concessions (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255),
    trading_name VARCHAR(255),
    cnpj VARCHAR(18),
    concession_area VARCHAR(500),
    states TEXT[],
    consumers_total INTEGER,
    consumers_residential INTEGER,
    consumers_commercial INTEGER,
    consumers_industrial INTEGER,
    network_km NUMERIC(12,2),
    transformers_count INTEGER,
    dec_actual NUMERIC(8,2),         -- duration of outages (hours)
    fec_actual NUMERIC(8,2),         -- frequency of outages
    dec_target NUMERIC(8,2),
    fec_target NUMERIC(8,2),
    dec_compliance BOOLEAN,
    fec_compliance BOOLEAN,
    geom GEOMETRY(MultiPolygon, 4326),
    source VARCHAR(50) DEFAULT 'aneel'
);

-- Tariff structure per concession
CREATE TABLE tariff_structure (
    id SERIAL PRIMARY KEY,
    concession_id INTEGER REFERENCES distribution_concessions(id),
    effective_date DATE,
    consumer_class VARCHAR(50),
    subgroup VARCHAR(20),            -- B1, B2, B3, A1, A2, A3, A4
    tariff_energy NUMERIC(8,5),      -- R$/kWh energy component
    tariff_tusd NUMERIC(8,5),        -- R$/kWh distribution charge
    tariff_demand NUMERIC(8,4),      -- R$/kW demand charge
    tariff_peak NUMERIC(8,5),        -- peak rate (ponta)
    tariff_offpeak NUMERIC(8,5),     -- off-peak rate (fora ponta)
    bandeira_verde NUMERIC(8,5),
    bandeira_amarela NUMERIC(8,5),
    bandeira_vermelha1 NUMERIC(8,5),
    bandeira_vermelha2 NUMERIC(8,5),
    source VARCHAR(50) DEFAULT 'aneel'
);

-- ONS hourly generation/load (TimescaleDB hypertable)
CREATE TABLE ons_generation (
    timestamp TIMESTAMPTZ NOT NULL,
    subsystem VARCHAR(10),           -- SE_CO, S, NE, N
    hydro_mw NUMERIC(10,2),
    thermal_mw NUMERIC(10,2),
    wind_mw NUMERIC(10,2),
    solar_mw NUMERIC(10,2),
    nuclear_mw NUMERIC(10,2),
    import_mw NUMERIC(10,2),
    load_mw NUMERIC(10,2),
    pld_brl_mwh NUMERIC(8,2)
);
SELECT create_hypertable('ons_generation', 'timestamp');

-- Free market prices (PLD/CMO)
CREATE TABLE energy_prices (
    timestamp TIMESTAMPTZ NOT NULL,
    subsystem VARCHAR(10),
    pld_brl_mwh NUMERIC(8,2),
    cmo_brl_mwh NUMERIC(8,2),
    source VARCHAR(50) DEFAULT 'ccee'
);
SELECT create_hypertable('energy_prices', 'timestamp');

-- Solar irradiation per municipality (from INPE/INMET)
CREATE TABLE solar_potential (
    id SERIAL PRIMARY KEY,
    municipality_id INTEGER REFERENCES municipalities(id),
    avg_ghi_kwh_m2_day NUMERIC(6,3), -- Global Horizontal Irradiation
    avg_dni_kwh_m2_day NUMERIC(6,3), -- Direct Normal Irradiation
    avg_dhi_kwh_m2_day NUMERIC(6,3), -- Diffuse Horizontal Irradiation
    optimal_tilt_degrees NUMERIC(4,1),
    annual_yield_kwh_kwp NUMERIC(8,2), -- kWh generated per kWp installed per year
    monthly_ghi NUMERIC(6,3)[12],     -- per month
    source VARCHAR(50) DEFAULT 'inpe'
);

-- DG market intelligence (computed)
CREATE TABLE dg_market_intelligence (
    id SERIAL PRIMARY KEY,
    municipality_id INTEGER REFERENCES municipalities(id),
    computed_date DATE,
    installations_total INTEGER,
    capacity_total_kw NUMERIC(12,2),
    installations_per_1000_households NUMERIC(8,2),
    penetration_pct NUMERIC(6,2),
    growth_rate_yoy NUMERIC(6,2),    -- year-over-year growth %
    avg_system_size_kw NUMERIC(8,2),
    residential_pct NUMERIC(6,2),
    commercial_pct NUMERIC(6,2),
    local_tariff NUMERIC(8,5),
    payback_years NUMERIC(4,1),      -- simple payback for typical residential
    market_potential_households INTEGER, -- estimated untapped market
    market_saturation_pct NUMERIC(6,2),
    opportunity_score SMALLINT,
    UNIQUE(municipality_id, computed_date)
);

-- Concession performance intelligence (computed)
CREATE TABLE concession_intelligence (
    id SERIAL PRIMARY KEY,
    concession_id INTEGER REFERENCES distribution_concessions(id),
    computed_date DATE,
    dec_trend VARCHAR(20),
    fec_trend VARCHAR(20),
    dg_penetration_pct NUMERIC(6,2),
    dg_revenue_impact_pct NUMERIC(6,2), -- % revenue erosion from DG
    tariff_adequacy_score SMALLINT,
    operational_efficiency_score SMALLINT,
    investment_adequacy_score SMALLINT,
    overall_health_score SMALLINT,
    risk_score SMALLINT,
    UNIQUE(concession_id, computed_date)
);
```

---

## PRICING

| Tier | Price | Target |
|------|-------|--------|
| Gratuito | R$0 | 1 concession overview, limited DG data |
| Solar Pro | R$800/mês | Solar installers — DG market intelligence, payback calculator |
| Energia | R$3,000/mês | Energy companies — full DG + tariff + competition |
| Mercado Livre | R$8,000/mês | Traders — PLD forecasts + free market intelligence |
| Enterprise | Sob consulta | Concessionaires — full platform + API + white-label |

---

## REVENUE PROJECTIONS

- Year 1: R$1.5-4M ARR (solar installers + small traders)
- Year 3: R$15-40M ARR (concessionaires + large traders + investors)
- Year 5: R$40-100M ARR (platform dominance + international expansion)

---

## CROSS-SELL SYNERGIES

| NASCENTE Customer | CENTELHA Upsell |
|---|---|
| Water utility with R$3M/year energy bill | Solar DG feasibility + free market migration + pump optimization |
| Concession bidder (M&A module) | Distribution concession intelligence (same bidders!) |
| Municipal SAAE | Combined water + energy dashboard |

| CENTELHA Customer | NASCENTE Upsell |
|---|---|
| Distribution concessionaire | Water utility clients need sanitation intelligence |
| Solar installer in municipality | Municipality also needs water loss analysis |
| Energy investor | Also invests in water/sanitation infrastructure |

| PULSO Customer | CENTELHA Upsell |
|---|---|
| ISP expanding network | Needs power availability data for tower sites |
| Rural connectivity planner | Solar power sizing for off-grid towers |

**The three platforms share 60% of the code, 80% of the data, and 40% of the customers.**

---

## WHY THIS WINS

1. **3.7 million DG records** — ANEEL publishes every single installation. Nobody has built intelligence on top of this data at scale.

2. **Tariff complexity** — 53 concessions × multiple consumer classes × peak/off-peak × bandeira = thousands of tariff combinations. An AI that instantly calculates optimal DG sizing or free market migration for any consumer anywhere in Brazil is massively valuable.

3. **R$100B+ market** — electricity investment expected by 2029. Distribution alone is R$4B/year. DG market growing 40%+ per year.

4. **Regulatory disruption** — Law 14.300/2022 changed DG economics. Free market expanding. Companies need intelligence to navigate.

5. **Same architecture** — Rust compute core, PostgreSQL/PostGIS, FastAPI, Next.js/Deck.gl. Team that builds NASCENTE can build CENTELHA in parallel with 60% code reuse.

---

## BUILD TIMELINE

| Phase | Weeks | Deliverable |
|---|---|---|
| 1. Data Foundation | 1-4 | ANEEL SIGA + DG + tariffs + ONS + CCEE loaded |
| 2. DG Intelligence | 4-8 | Market penetration, payback calculator, opportunity scores |
| 3. Concession Intelligence | 6-10 | DEC/FEC benchmarking, DG impact, health scores |
| 4. Free Market Module | 8-14 | PLD forecasting, migration calculator |
| 5. Solar Siting | 10-14 | Irradiation + grid + land use analysis |
| 6. Frontend | 12-18 | Map dashboard, reports |
| 7. Energy-Water Cross Module | 14-18 | Pump optimization + DG feasibility for water utilities |

**18 weeks (4.5 months) to MVP with real data.**
