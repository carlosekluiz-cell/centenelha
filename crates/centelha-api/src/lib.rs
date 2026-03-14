pub mod routes;

use axum::Router;
use sqlx::PgPool;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .nest("/api/v1/dg", routes::dg::router())
        .nest("/api/v1/concessions", routes::concessions::router())
        .nest("/api/v1/tariffs", routes::tariffs::router())
        .nest("/api/v1/prices", routes::prices::router())
        .nest("/api/v1/generation", routes::generation::router())
        .nest("/api/v1/reservoirs", routes::reservoirs::router())
        .nest("/api/v1/migration", routes::migration::router())
        .nest("/api/v1/plants", routes::plants::router())
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
