use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use shared_api::error::AppError;
use shared_api::response::ApiResponse;
use shared_models::energy::TariffStructure;

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/:concession_id", get(get_tariffs))
        .route("/compare", get(compare_tariffs))
}

#[derive(Debug, Deserialize)]
struct TariffQuery {
    consumer_class: Option<String>,
    subgroup: Option<String>,
}

async fn get_tariffs(
    State(state): State<AppState>,
    Path(concession_id): Path<i32>,
    Query(params): Query<TariffQuery>,
) -> Result<Json<ApiResponse<Vec<TariffStructure>>>, AppError> {
    let class_filter = params.consumer_class.as_deref().unwrap_or("%");

    let rows = if let Some(ref sg) = params.subgroup {
        sqlx::query_as::<_, TariffStructure>(
            r#"SELECT * FROM centelha.tariff_structure
               WHERE concession_id = $1
               AND consumer_class ILIKE $2
               AND subgroup = $3
               ORDER BY effective_date DESC"#,
        )
        .bind(concession_id)
        .bind(format!("%{}%", class_filter))
        .bind(sg)
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query_as::<_, TariffStructure>(
            r#"SELECT * FROM centelha.tariff_structure
               WHERE concession_id = $1
               AND consumer_class ILIKE $2
               ORDER BY effective_date DESC"#,
        )
        .bind(concession_id)
        .bind(format!("%{}%", class_filter))
        .fetch_all(&state.pool)
        .await?
    };

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize)]
struct CompareQuery {
    concession_ids: String, // comma-separated
    consumer_class: Option<String>,
}

async fn compare_tariffs(
    State(state): State<AppState>,
    Query(params): Query<CompareQuery>,
) -> Result<
    Json<ApiResponse<Vec<centelha_core::tariff_engine::TariffComparison>>>,
    AppError,
> {
    let ids: Vec<i32> = params
        .concession_ids
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    if ids.is_empty() {
        return Err(AppError::BadRequest(
            "concession_ids must be a comma-separated list of integers".to_string(),
        ));
    }

    let class = params.consumer_class.as_deref().unwrap_or("residencial");

    let result = centelha_core::tariff_engine::TariffEngine::compare_tariffs(
        &state.pool,
        &ids,
        class,
    )
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ApiResponse::ok(result)))
}
