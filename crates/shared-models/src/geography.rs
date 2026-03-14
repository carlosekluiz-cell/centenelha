use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Municipality {
    pub id: i32,
    pub ibge_code: String,
    pub name: String,
    pub state: String,
    pub state_abbr: String,
    pub mesoregion: Option<String>,
    pub microregion: Option<String>,
    pub population: Option<i32>,
    pub households: Option<i32>,
    pub area_km2: Option<Decimal>,
    pub latitude: Option<Decimal>,
    pub longitude: Option<Decimal>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CensusTract {
    pub id: i32,
    pub ibge_code: String,
    pub municipality_id: i32,
    pub tract_type: Option<String>,
    pub population: Option<i32>,
    pub households: Option<i32>,
    pub income_avg: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct H3Cell {
    pub id: i64,
    pub h3_index: String,
    pub resolution: i16,
    pub municipality_id: Option<i32>,
    pub latitude: Decimal,
    pub longitude: Decimal,
}
