use axum::Router;
use tower_http::trace::TraceLayer;

pub mod api;
pub mod common;
pub mod config;
pub mod error;

pub fn app_router(state: api::auth::AppState) -> Router {
    Router::new()
        .nest("/api/v1", api::auth::router())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
