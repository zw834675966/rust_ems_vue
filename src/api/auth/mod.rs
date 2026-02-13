use axum::{
    Router,
    routing::{get, post},
};

mod handler;
mod service;
mod types;

pub use types::{AppRoute, LoginRequest, LoginResponse, RouteMeta};

#[derive(Clone)]
pub struct AppState {
    pub jwt_secret: String,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(handler::login))
        .route("/auth/refresh-token", post(handler::refresh_token))
        .route("/auth/routes", get(handler::get_async_routes))
}
