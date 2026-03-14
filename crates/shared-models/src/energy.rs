use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PowerPlant {
    pub id: i32,
    pub aneel_code: String,
    pub name: Option<String>,
    pub owner: Option<String>,
    pub owner_cnpj: Option<String>,
    pub fuel_type: Option<String>,
    pub capacity_kw: Option<Decimal>,
    pub capacity_granted_kw: Option<Decimal>,
    pub status: Option<String>,
    pub connection_type: Option<String>,
    pub municipality_id: Option<i32>,
    pub commissioning_date: Option<NaiveDate>,
    pub source: Option<String>,
    pub ingested_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DistributedGeneration {
    pub id: i32,
    pub aneel_code: Option<String>,
    pub municipality_id: Option<i32>,
    pub concession_id: Option<i32>,
    pub technology: Option<String>,
    pub capacity_kw: Option<Decimal>,
    pub consumer_class: Option<String>,
    pub connection_date: Option<NaiveDate>,
    pub compensation_type: Option<String>,
    pub num_consumer_units: Option<i32>,
    pub source: Option<String>,
    pub ingested_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DistributionConcession {
    pub id: i32,
    pub name: String,
    pub trading_name: Option<String>,
    pub cnpj: Option<String>,
    pub concession_area: Option<String>,
    pub states: Option<Vec<String>>,
    pub consumers_total: Option<i32>,
    pub consumers_residential: Option<i32>,
    pub consumers_commercial: Option<i32>,
    pub consumers_industrial: Option<i32>,
    pub network_km: Option<Decimal>,
    pub transformers_count: Option<i32>,
    pub source: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TariffStructure {
    pub id: i32,
    pub concession_id: Option<i32>,
    pub effective_date: NaiveDate,
    pub consumer_class: Option<String>,
    pub subgroup: Option<String>,
    pub tariff_energy: Option<Decimal>,
    pub tariff_tusd: Option<Decimal>,
    pub tariff_demand: Option<Decimal>,
    pub tariff_peak: Option<Decimal>,
    pub tariff_offpeak: Option<Decimal>,
    pub bandeira_verde: Option<Decimal>,
    pub bandeira_amarela: Option<Decimal>,
    pub bandeira_vermelha1: Option<Decimal>,
    pub bandeira_vermelha2: Option<Decimal>,
    pub tusd_fio_b: Option<Decimal>,
    pub source: Option<String>,
    pub ingested_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct EnergyPrice {
    pub ts: DateTime<Utc>,
    pub subsystem: String,
    pub pld_brl_mwh: Option<Decimal>,
    pub cmo_brl_mwh: Option<Decimal>,
    pub price_floor: Option<Decimal>,
    pub price_cap: Option<Decimal>,
    pub source: Option<String>,
    pub ingested_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReservoirLevel {
    pub ts: DateTime<Utc>,
    pub reservoir_id: i32,
    pub stored_energy_pct: Option<Decimal>,
    pub stored_volume_hm3: Option<Decimal>,
    pub inflow_m3s: Option<Decimal>,
    pub outflow_m3s: Option<Decimal>,
    pub spill_m3s: Option<Decimal>,
    pub ingested_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Reservoir {
    pub id: i32,
    pub ons_code: Option<String>,
    pub name: Option<String>,
    pub basin: Option<String>,
    pub subsystem: Option<String>,
    pub useful_volume_hm3: Option<Decimal>,
    pub max_storage_mwmonth: Option<Decimal>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SolarPotential {
    pub id: i32,
    pub municipality_id: Option<i32>,
    pub avg_ghi_kwh_m2_day: Option<Decimal>,
    pub avg_dni_kwh_m2_day: Option<Decimal>,
    pub avg_dhi_kwh_m2_day: Option<Decimal>,
    pub optimal_tilt_degrees: Option<Decimal>,
    pub annual_yield_kwh_kwp: Option<Decimal>,
    pub performance_ratio: Option<Decimal>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DgMarketIntelligence {
    pub id: i32,
    pub municipality_id: Option<i32>,
    pub concession_id: Option<i32>,
    pub computed_date: NaiveDate,
    pub installations_total: Option<i32>,
    pub capacity_total_kw: Option<Decimal>,
    pub installations_per_1000_hh: Option<Decimal>,
    pub penetration_pct: Option<Decimal>,
    pub growth_rate_mom: Option<Decimal>,
    pub growth_rate_yoy: Option<Decimal>,
    pub installations_last_30d: Option<i32>,
    pub installations_last_90d: Option<i32>,
    pub avg_system_size_kw: Option<Decimal>,
    pub residential_pct: Option<Decimal>,
    pub commercial_pct: Option<Decimal>,
    pub industrial_pct: Option<Decimal>,
    pub rural_pct: Option<Decimal>,
    pub local_tariff_avg: Option<Decimal>,
    pub simple_payback_years: Option<Decimal>,
    pub lcoe_brl_kwh: Option<Decimal>,
    pub tusd_fio_b_impact_pct: Option<Decimal>,
    pub market_potential_households: Option<i32>,
    pub market_saturation_pct: Option<Decimal>,
    pub opportunity_score: Option<i16>,
    pub competition_density: Option<i16>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ConcessionIntelligence {
    pub id: i32,
    pub concession_id: Option<i32>,
    pub computed_date: NaiveDate,
    pub dec_actual: Option<Decimal>,
    pub fec_actual: Option<Decimal>,
    pub dec_target: Option<Decimal>,
    pub fec_target: Option<Decimal>,
    pub dec_compliance: Option<bool>,
    pub fec_compliance: Option<bool>,
    pub dec_trend: Option<String>,
    pub fec_trend: Option<String>,
    pub dg_installations: Option<i32>,
    pub dg_capacity_mw: Option<Decimal>,
    pub dg_penetration_pct: Option<Decimal>,
    pub dg_growth_rate_yoy: Option<Decimal>,
    pub dg_revenue_impact_pct: Option<Decimal>,
    pub reverse_flow_risk: Option<i16>,
    pub tariff_adequacy_score: Option<i16>,
    pub operational_efficiency_score: Option<i16>,
    pub investment_adequacy_score: Option<i16>,
    pub overall_health_score: Option<i16>,
    pub risk_score: Option<i16>,
    pub next_tariff_review_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct OutageIndicator {
    pub ts: DateTime<Utc>,
    pub concession_id: i32,
    pub dec_hours: Option<Decimal>,
    pub fec_count: Option<Decimal>,
    pub dec_target: Option<Decimal>,
    pub fec_target: Option<Decimal>,
    pub consumers_affected: Option<i32>,
    pub ingested_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct RenewableGeneration {
    pub ts: DateTime<Utc>,
    pub plant_id: i32,
    pub generation_mw: Option<Decimal>,
    pub capacity_factor: Option<Decimal>,
    pub curtailment_mw: Option<Decimal>,
    pub ingested_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct OnsGeneration {
    pub ts: DateTime<Utc>,
    pub subsystem: String,
    pub hydro_mw: Option<Decimal>,
    pub thermal_mw: Option<Decimal>,
    pub wind_mw: Option<Decimal>,
    pub solar_mw: Option<Decimal>,
    pub nuclear_mw: Option<Decimal>,
    pub import_mw: Option<Decimal>,
    pub total_mw: Option<Decimal>,
    pub ingested_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct OnsLoad {
    pub ts: DateTime<Utc>,
    pub subsystem: String,
    pub load_mw: Decimal,
    pub load_verified_mw: Option<Decimal>,
    pub ingested_at: Option<DateTime<Utc>>,
}
