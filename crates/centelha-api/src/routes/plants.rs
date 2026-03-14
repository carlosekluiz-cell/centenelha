use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use shared_api::error::AppError;
use shared_api::pagination::{PaginatedResponse, PaginationParams};
use shared_models::energy::PowerPlant;

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list_plants))
}

#[derive(Debug, Deserialize)]
struct PlantQuery {
    #[serde(flatten)]
    pagination: PaginationParams,
    fuel_type: Option<String>,
    status: Option<String>,
    municipality_id: Option<i32>,
}

async fn list_plants(
    State(state): State<AppState>,
    Query(params): Query<PlantQuery>,
) -> Result<Json<PaginatedResponse<PowerPlant>>, AppError> {
    let offset = params.pagination.offset();
    let limit = params.pagination.limit();

    // Build dynamic WHERE clause
    let mut conditions = Vec::new();
    let mut bind_idx = 0u32;

    if params.fuel_type.is_some() {
        bind_idx += 1;
        conditions.push(format!("fuel_type ILIKE ${}", bind_idx));
    }
    if params.status.is_some() {
        bind_idx += 1;
        conditions.push(format!("status ILIKE ${}", bind_idx));
    }
    if params.municipality_id.is_some() {
        bind_idx += 1;
        conditions.push(format!("municipality_id = ${}", bind_idx));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let count_sql = format!(
        "SELECT COUNT(*)::bigint FROM centelha.power_plants {}",
        where_clause
    );
    let data_sql = format!(
        r#"SELECT id, aneel_code, name, owner, owner_cnpj, fuel_type, capacity_kw,
                  capacity_granted_kw, status, connection_type, municipality_id,
                  commissioning_date, source, ingested_at, updated_at
           FROM centelha.power_plants {}
           ORDER BY capacity_kw DESC NULLS LAST
           LIMIT {} OFFSET {}"#,
        where_clause,
        limit,
        offset
    );

    // Build queries with dynamic binds
    let mut count_query = sqlx::query_as::<_, (Option<i64>,)>(&count_sql);
    let mut data_query = sqlx::query_as::<_, PowerPlant>(&data_sql);

    if let Some(ref ft) = params.fuel_type {
        let pattern = format!("%{}%", ft);
        count_query = count_query.bind(pattern.clone());
        data_query = data_query.bind(pattern);
    }
    if let Some(ref st) = params.status {
        let pattern = format!("%{}%", st);
        count_query = count_query.bind(pattern.clone());
        data_query = data_query.bind(pattern);
    }
    if let Some(mid) = params.municipality_id {
        count_query = count_query.bind(mid);
        data_query = data_query.bind(mid);
    }

    let total = count_query.fetch_one(&state.pool).await?;
    let rows = data_query.fetch_all(&state.pool).await?;

    Ok(Json(PaginatedResponse::new(
        rows,
        total.0.unwrap_or(0),
        &params.pagination,
    )))
}
