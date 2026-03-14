use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::Deserialize;
use shared_api::error::AppError;
use shared_api::pagination::{PaginatedResponse, PaginationParams};
use shared_api::response::ApiResponse;
use shared_models::energy::Reservoir;

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_reservoirs))
        .route("/levels", get(reservoir_levels))
}

async fn list_reservoirs(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Reservoir>>, AppError> {
    let offset = params.offset();
    let limit = params.limit();

    let total: (Option<i64>,) = sqlx::query_as(
        "SELECT COUNT(*)::bigint FROM centelha.reservoirs",
    )
    .fetch_one(&state.pool)
    .await?;

    let rows = sqlx::query_as::<_, Reservoir>(
        r#"SELECT id, ons_code, name, basin, subsystem,
                  useful_volume_hm3, max_storage_mwmonth, source
           FROM centelha.reservoirs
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

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
struct ReservoirLevelRow {
    ts: chrono::DateTime<chrono::Utc>,
    reservoir_id: i32,
    reservoir_name: Option<String>,
    stored_energy_pct: Option<rust_decimal::Decimal>,
    stored_volume_hm3: Option<rust_decimal::Decimal>,
    inflow_m3s: Option<rust_decimal::Decimal>,
}

#[derive(Debug, Deserialize)]
struct LevelsQuery {
    reservoir_id: Option<i32>,
    subsystem: Option<String>,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
}

async fn reservoir_levels(
    State(state): State<AppState>,
    Query(params): Query<LevelsQuery>,
) -> Result<Json<ApiResponse<Vec<ReservoirLevelRow>>>, AppError> {
    let date_from = params
        .date_from
        .unwrap_or_else(|| chrono::Utc::now().date_naive() - chrono::Duration::days(90));
    let date_to = params
        .date_to
        .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let rows = if let Some(rid) = params.reservoir_id {
        sqlx::query_as::<_, ReservoirLevelRow>(
            r#"SELECT rl.ts, rl.reservoir_id, r.name as reservoir_name,
                      rl.stored_energy_pct, rl.stored_volume_hm3, rl.inflow_m3s
               FROM centelha.reservoir_levels rl
               JOIN centelha.reservoirs r ON r.id = rl.reservoir_id
               WHERE rl.reservoir_id = $1
               AND rl.ts >= $2::date AND rl.ts <= $3::date + 1
               ORDER BY rl.ts DESC
               LIMIT 1000"#,
        )
        .bind(rid)
        .bind(date_from)
        .bind(date_to)
        .fetch_all(&state.pool)
        .await?
    } else if let Some(ref sub) = params.subsystem {
        sqlx::query_as::<_, ReservoirLevelRow>(
            r#"SELECT rl.ts, rl.reservoir_id, r.name as reservoir_name,
                      rl.stored_energy_pct, rl.stored_volume_hm3, rl.inflow_m3s
               FROM centelha.reservoir_levels rl
               JOIN centelha.reservoirs r ON r.id = rl.reservoir_id
               WHERE r.subsystem = $1
               AND rl.ts >= $2::date AND rl.ts <= $3::date + 1
               ORDER BY rl.ts DESC
               LIMIT 1000"#,
        )
        .bind(sub)
        .bind(date_from)
        .bind(date_to)
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query_as::<_, ReservoirLevelRow>(
            r#"SELECT rl.ts, rl.reservoir_id, r.name as reservoir_name,
                      rl.stored_energy_pct, rl.stored_volume_hm3, rl.inflow_m3s
               FROM centelha.reservoir_levels rl
               JOIN centelha.reservoirs r ON r.id = rl.reservoir_id
               WHERE rl.ts >= $1::date AND rl.ts <= $2::date + 1
               ORDER BY rl.ts DESC
               LIMIT 500"#,
        )
        .bind(date_from)
        .bind(date_to)
        .fetch_all(&state.pool)
        .await?
    };

    Ok(Json(ApiResponse::ok(rows)))
}
