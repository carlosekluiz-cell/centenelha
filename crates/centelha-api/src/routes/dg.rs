use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use shared_api::error::AppError;
use shared_api::pagination::{PaginatedResponse, PaginationParams};
use shared_api::response::ApiResponse;

use crate::AppState;

/// DG Market Intelligence with joined municipality name/state
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
struct DgMunicipalityView {
    pub id: i32,
    pub municipality_id: Option<i32>,
    pub concession_id: Option<i32>,
    pub computed_date: NaiveDate,
    pub municipality_name: Option<String>,
    pub state_abbr: Option<String>,
    pub installations_total: Option<i32>,
    pub capacity_total_kw: Option<Decimal>,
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
    pub market_potential_households: Option<i32>,
    pub market_saturation_pct: Option<Decimal>,
    pub opportunity_score: Option<i16>,
    pub competition_density: Option<i16>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/municipalities", get(list_dg_municipalities))
        .route("/municipalities/:id", get(get_dg_municipality))
        .route("/opportunities", get(list_opportunities))
        .route("/payback", get(calculate_payback))
}

#[derive(Debug, Deserialize)]
struct DgMunicipalityQuery {
    #[serde(flatten)]
    pagination: PaginationParams,
    #[allow(dead_code)]
    state: Option<String>,
    #[serde(default)]
    min_score: Option<i16>,
}

async fn list_dg_municipalities(
    State(state): State<AppState>,
    Query(params): Query<DgMunicipalityQuery>,
) -> Result<Json<PaginatedResponse<DgMunicipalityView>>, AppError> {
    let offset = params.pagination.offset();
    let limit = params.pagination.limit();

    let (where_clause, count_clause) = if let Some(min) = params.min_score {
        (
            format!("WHERE d.opportunity_score >= {} AND d.computed_date = (SELECT MAX(computed_date) FROM centelha.dg_market_intelligence)", min),
            format!("WHERE opportunity_score >= {} AND computed_date = (SELECT MAX(computed_date) FROM centelha.dg_market_intelligence)", min),
        )
    } else {
        (
            "WHERE d.computed_date = (SELECT MAX(computed_date) FROM centelha.dg_market_intelligence)".to_string(),
            "WHERE computed_date = (SELECT MAX(computed_date) FROM centelha.dg_market_intelligence)".to_string(),
        )
    };

    let count_sql = format!(
        "SELECT COUNT(*)::bigint FROM centelha.dg_market_intelligence {}",
        count_clause
    );
    let total: (Option<i64>,) = sqlx::query_as(&count_sql)
        .fetch_one(&state.pool)
        .await?;

    let query = format!(
        r#"SELECT d.id, d.municipality_id, d.concession_id, d.computed_date,
                  m.name as municipality_name, m.state_abbr,
                  d.installations_total, d.capacity_total_kw, d.penetration_pct,
                  d.growth_rate_mom, d.growth_rate_yoy,
                  d.installations_last_30d, d.installations_last_90d,
                  d.avg_system_size_kw, d.residential_pct, d.commercial_pct,
                  d.industrial_pct, d.rural_pct, d.local_tariff_avg,
                  d.simple_payback_years, d.lcoe_brl_kwh,
                  d.market_potential_households, d.market_saturation_pct,
                  d.opportunity_score, d.competition_density
           FROM centelha.dg_market_intelligence d
           LEFT JOIN shared.municipalities m ON m.id = d.municipality_id
           {}
           ORDER BY d.opportunity_score DESC NULLS LAST
           LIMIT {} OFFSET {}"#,
        where_clause, limit, offset
    );

    let rows = sqlx::query_as::<_, DgMunicipalityView>(&query)
        .fetch_all(&state.pool)
        .await?;

    Ok(Json(PaginatedResponse::new(
        rows,
        total.0.unwrap_or(0),
        &params.pagination,
    )))
}

async fn get_dg_municipality(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<ApiResponse<DgMunicipalityView>>, AppError> {
    let row = sqlx::query_as::<_, DgMunicipalityView>(
        r#"SELECT d.id, d.municipality_id, d.concession_id, d.computed_date,
                  m.name as municipality_name, m.state_abbr,
                  d.installations_total, d.capacity_total_kw, d.penetration_pct,
                  d.growth_rate_mom, d.growth_rate_yoy,
                  d.installations_last_30d, d.installations_last_90d,
                  d.avg_system_size_kw, d.residential_pct, d.commercial_pct,
                  d.industrial_pct, d.rural_pct, d.local_tariff_avg,
                  d.simple_payback_years, d.lcoe_brl_kwh,
                  d.market_potential_households, d.market_saturation_pct,
                  d.opportunity_score, d.competition_density
           FROM centelha.dg_market_intelligence d
           LEFT JOIN shared.municipalities m ON m.id = d.municipality_id
           WHERE d.municipality_id = $1
           ORDER BY d.computed_date DESC
           LIMIT 1"#,
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("DG intelligence not found for municipality {}", id)))?;

    Ok(Json(ApiResponse::ok(row)))
}

async fn list_opportunities(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<DgMunicipalityView>>, AppError> {
    let offset = params.offset();
    let limit = params.limit();

    let total: (Option<i64>,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM centelha.dg_market_intelligence
           WHERE computed_date = (SELECT MAX(computed_date) FROM centelha.dg_market_intelligence)
           AND opportunity_score >= 60"#,
    )
    .fetch_one(&state.pool)
    .await?;

    let rows = sqlx::query_as::<_, DgMunicipalityView>(
        r#"SELECT d.id, d.municipality_id, d.concession_id, d.computed_date,
                  m.name as municipality_name, m.state_abbr,
                  d.installations_total, d.capacity_total_kw, d.penetration_pct,
                  d.growth_rate_mom, d.growth_rate_yoy,
                  d.installations_last_30d, d.installations_last_90d,
                  d.avg_system_size_kw, d.residential_pct, d.commercial_pct,
                  d.industrial_pct, d.rural_pct, d.local_tariff_avg,
                  d.simple_payback_years, d.lcoe_brl_kwh,
                  d.market_potential_households, d.market_saturation_pct,
                  d.opportunity_score, d.competition_density
           FROM centelha.dg_market_intelligence d
           LEFT JOIN shared.municipalities m ON m.id = d.municipality_id
           WHERE d.computed_date = (SELECT MAX(computed_date) FROM centelha.dg_market_intelligence)
           AND d.opportunity_score >= 60
           ORDER BY d.opportunity_score DESC
           LIMIT $1 OFFSET $2"#,
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(PaginatedResponse::new(
        rows,
        total.0.unwrap_or(0),
        &params,
    )))
}

#[derive(Debug, Deserialize)]
struct PaybackQuery {
    municipality_id: i32,
    system_size_kwp: f64,
    consumer_class: Option<String>,
}

async fn calculate_payback(
    State(state): State<AppState>,
    Query(params): Query<PaybackQuery>,
) -> Result<Json<ApiResponse<centelha_core::payback_calculator::PaybackResult>>, AppError> {
    let class = params
        .consumer_class
        .as_deref()
        .unwrap_or("residencial");

    let result = centelha_core::payback_calculator::calculate_payback(
        &state.pool,
        params.municipality_id,
        params.system_size_kwp,
        class,
    )
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ApiResponse::ok(result)))
}
