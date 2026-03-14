use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::Deserialize;
use shared_api::error::AppError;
use shared_api::pagination::{PaginatedResponse, PaginationParams};
use shared_api::response::ApiResponse;
use shared_models::energy::OnsGeneration;

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_generation))
        .route("/daily", get(generation_daily))
}

#[derive(Debug, Deserialize)]
struct GenerationQuery {
    #[serde(flatten)]
    pagination: PaginationParams,
    subsystem: Option<String>,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
}

async fn list_generation(
    State(state): State<AppState>,
    Query(params): Query<GenerationQuery>,
) -> Result<Json<PaginatedResponse<OnsGeneration>>, AppError> {
    let offset = params.pagination.offset();
    let limit = params.pagination.limit();
    let subsystem = params.subsystem.as_deref().unwrap_or("SE");
    let date_from = params
        .date_from
        .unwrap_or_else(|| chrono::Utc::now().date_naive() - chrono::Duration::days(7));
    let date_to = params
        .date_to
        .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let total: (Option<i64>,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM centelha.ons_generation
           WHERE subsystem = $1 AND ts >= $2::date AND ts <= $3::date + 1"#,
    )
    .bind(subsystem)
    .bind(date_from)
    .bind(date_to)
    .fetch_one(&state.pool)
    .await?;

    let rows = sqlx::query_as::<_, OnsGeneration>(
        r#"SELECT ts, subsystem, hydro_mw, thermal_mw, wind_mw, solar_mw,
                  nuclear_mw, import_mw, total_mw, ingested_at
           FROM centelha.ons_generation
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
struct DailyGeneration {
    day: chrono::DateTime<chrono::Utc>,
    subsystem: String,
    avg_hydro_mw: Option<rust_decimal::Decimal>,
    avg_thermal_mw: Option<rust_decimal::Decimal>,
    avg_wind_mw: Option<rust_decimal::Decimal>,
    avg_solar_mw: Option<rust_decimal::Decimal>,
    avg_nuclear_mw: Option<rust_decimal::Decimal>,
    avg_total_mw: Option<rust_decimal::Decimal>,
    peak_total_mw: Option<rust_decimal::Decimal>,
    min_total_mw: Option<rust_decimal::Decimal>,
}

#[derive(Debug, Deserialize)]
struct DailyGenQuery {
    subsystem: Option<String>,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
}

async fn generation_daily(
    State(state): State<AppState>,
    Query(params): Query<DailyGenQuery>,
) -> Result<Json<ApiResponse<Vec<DailyGeneration>>>, AppError> {
    let subsystem = params.subsystem.as_deref().unwrap_or("SE");
    let date_from = params
        .date_from
        .unwrap_or_else(|| chrono::Utc::now().date_naive() - chrono::Duration::days(90));
    let date_to = params
        .date_to
        .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let rows = sqlx::query_as::<_, DailyGeneration>(
        r#"SELECT day, subsystem, avg_hydro_mw, avg_thermal_mw, avg_wind_mw,
                  avg_solar_mw, avg_nuclear_mw, avg_total_mw, peak_total_mw, min_total_mw
           FROM centelha.gen_daily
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
