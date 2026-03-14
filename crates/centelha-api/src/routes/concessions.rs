use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use shared_api::error::AppError;
use shared_api::pagination::{PaginatedResponse, PaginationParams};
use shared_api::response::ApiResponse;
use shared_models::energy::{ConcessionIntelligence, DistributionConcession};

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_concessions))
        .route("/:id", get(get_concession))
        .route("/:id/health", get(get_concession_health))
}

async fn list_concessions(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<DistributionConcession>>, AppError> {
    let offset = params.offset();
    let limit = params.limit();

    let total: (Option<i64>,) = sqlx::query_as(
        "SELECT COUNT(*)::bigint FROM centelha.distribution_concessions",
    )
    .fetch_one(&state.pool)
    .await?;

    let rows = sqlx::query_as::<_, DistributionConcession>(
        r#"SELECT id, name, trading_name, cnpj, concession_area, states,
                  consumers_total, consumers_residential, consumers_commercial,
                  consumers_industrial, network_km, transformers_count, source, updated_at
           FROM centelha.distribution_concessions
           ORDER BY name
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

async fn get_concession(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<ApiResponse<DistributionConcession>>, AppError> {
    let row = sqlx::query_as::<_, DistributionConcession>(
        r#"SELECT id, name, trading_name, cnpj, concession_area, states,
                  consumers_total, consumers_residential, consumers_commercial,
                  consumers_industrial, network_km, transformers_count, source, updated_at
           FROM centelha.distribution_concessions
           WHERE id = $1"#,
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Concession {} not found", id)))?;

    Ok(Json(ApiResponse::ok(row)))
}

async fn get_concession_health(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<ApiResponse<ConcessionIntelligence>>, AppError> {
    let row = sqlx::query_as::<_, ConcessionIntelligence>(
        r#"SELECT * FROM centelha.concession_intelligence
           WHERE concession_id = $1
           ORDER BY computed_date DESC
           LIMIT 1"#,
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| {
        AppError::NotFound(format!("Health data not found for concession {}", id))
    })?;

    Ok(Json(ApiResponse::ok(row)))
}
