use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::Deserialize;
use shared_api::error::AppError;
use shared_api::pagination::{PaginatedResponse, PaginationParams};
use shared_api::response::ApiResponse;
use shared_models::energy::EnergyPrice;

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/pld", get(list_pld))
        .route("/pld/daily", get(pld_daily))
        .route("/pld/weekly", get(pld_weekly))
        .route("/pld/summary", get(pld_summary))
}

#[derive(Debug, Deserialize)]
struct PldQuery {
    #[serde(flatten)]
    pagination: PaginationParams,
    subsystem: Option<String>,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
}

async fn list_pld(
    State(state): State<AppState>,
    Query(params): Query<PldQuery>,
) -> Result<Json<PaginatedResponse<EnergyPrice>>, AppError> {
    let offset = params.pagination.offset();
    let limit = params.pagination.limit();
    let subsystem = params.subsystem.as_deref().unwrap_or("SE");
    let date_from = params
        .date_from
        .unwrap_or_else(|| chrono::Utc::now().date_naive() - chrono::Duration::days(30));
    let date_to = params
        .date_to
        .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let total: (Option<i64>,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM centelha.energy_prices
           WHERE subsystem = $1 AND ts >= $2::date AND ts <= $3::date + 1"#,
    )
    .bind(subsystem)
    .bind(date_from)
    .bind(date_to)
    .fetch_one(&state.pool)
    .await?;

    let rows = sqlx::query_as::<_, EnergyPrice>(
        r#"SELECT * FROM centelha.energy_prices
           WHERE subsystem = $1 AND ts >= $2::date AND ts <= $3::date + 1
           ORDER BY ts DESC
           LIMIT $4 OFFSET $5"#,
    )
    .bind(subsystem)
    .bind(date_from)
    .bind(date_to)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(PaginatedResponse::new(
        rows,
        total.0.unwrap_or(0),
        &params.pagination,
    )))
}

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
struct DailyPrice {
    day: chrono::DateTime<chrono::Utc>,
    subsystem: String,
    avg_pld: Option<rust_decimal::Decimal>,
    max_pld: Option<rust_decimal::Decimal>,
    min_pld: Option<rust_decimal::Decimal>,
    avg_cmo: Option<rust_decimal::Decimal>,
}

#[derive(Debug, Deserialize)]
struct DailyQuery {
    subsystem: Option<String>,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
}

async fn pld_daily(
    State(state): State<AppState>,
    Query(params): Query<DailyQuery>,
) -> Result<Json<ApiResponse<Vec<DailyPrice>>>, AppError> {
    let subsystem = params.subsystem.as_deref().unwrap_or("SE");
    let date_from = params
        .date_from
        .unwrap_or_else(|| chrono::Utc::now().date_naive() - chrono::Duration::days(90));
    let date_to = params
        .date_to
        .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let rows = sqlx::query_as::<_, DailyPrice>(
        r#"SELECT day, subsystem, avg_pld, max_pld, min_pld, avg_cmo
           FROM centelha.pld_daily
           WHERE subsystem = $1 AND day >= $2::date AND day <= $3::date
           ORDER BY day DESC"#,
    )
    .bind(subsystem)
    .bind(date_from)
    .bind(date_to)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
struct WeeklyPrice {
    week: chrono::DateTime<chrono::Utc>,
    subsystem: String,
    avg_pld: Option<rust_decimal::Decimal>,
    max_pld: Option<rust_decimal::Decimal>,
    min_pld: Option<rust_decimal::Decimal>,
}

async fn pld_weekly(
    State(state): State<AppState>,
    Query(params): Query<DailyQuery>,
) -> Result<Json<ApiResponse<Vec<WeeklyPrice>>>, AppError> {
    let subsystem = params.subsystem.as_deref().unwrap_or("SE");
    let date_from = params
        .date_from
        .unwrap_or_else(|| chrono::Utc::now().date_naive() - chrono::Duration::days(365));
    let date_to = params
        .date_to
        .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let rows = sqlx::query_as::<_, WeeklyPrice>(
        r#"SELECT week, subsystem, avg_pld, max_pld, min_pld
           FROM centelha.pld_weekly
           WHERE subsystem = $1 AND week >= $2::date AND week <= $3::date
           ORDER BY week DESC"#,
    )
    .bind(subsystem)
    .bind(date_from)
    .bind(date_to)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize)]
struct SummaryQuery {
    subsystem: Option<String>,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
}

async fn pld_summary(
    State(state): State<AppState>,
    Query(params): Query<SummaryQuery>,
) -> Result<Json<ApiResponse<centelha_core::pld_analysis::PldSummary>>, AppError> {
    let subsystem = params.subsystem.as_deref().unwrap_or("SE");
    let date_from = params
        .date_from
        .unwrap_or_else(|| chrono::Utc::now().date_naive() - chrono::Duration::days(90));
    let date_to = params
        .date_to
        .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let result = centelha_core::pld_analysis::PldAnalysis::summary(
        &state.pool,
        subsystem,
        date_from,
        date_to,
    )
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ApiResponse::ok(result)))
}
