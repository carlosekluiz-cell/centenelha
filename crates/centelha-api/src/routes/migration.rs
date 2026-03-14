use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use shared_api::error::AppError;
use shared_api::response::ApiResponse;

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/calculate", get(calculate_migration))
}

#[derive(Debug, Deserialize)]
struct MigrationQuery {
    demand_kw: f64,
    consumption_kwh: f64,
    concession_id: i32,
    voltage_level: Option<String>,
}

async fn calculate_migration(
    State(state): State<AppState>,
    Query(params): Query<MigrationQuery>,
) -> Result<Json<ApiResponse<centelha_core::migration_calc::MigrationResult>>, AppError> {
    if params.demand_kw <= 0.0 {
        return Err(AppError::BadRequest("demand_kw must be positive".to_string()));
    }
    if params.consumption_kwh <= 0.0 {
        return Err(AppError::BadRequest(
            "consumption_kwh must be positive".to_string(),
        ));
    }

    let voltage = params.voltage_level.as_deref().unwrap_or("A4");

    let result = centelha_core::migration_calc::calculate_migration_savings(
        &state.pool,
        params.demand_kw,
        params.consumption_kwh,
        params.concession_id,
        voltage,
    )
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ApiResponse::ok(result)))
}
