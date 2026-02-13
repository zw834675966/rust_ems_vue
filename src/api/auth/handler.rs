use axum::{Json, extract::State};

use crate::{common::response::ApiResponse, error::AppError};

use super::{
    AppState, service,
    types::{AppRoute, LoginRequest, LoginResponse, RefreshTokenResponse},
};

const MAX_CREDENTIAL_LEN: usize = 128;

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<ApiResponse<LoginResponse>>, AppError> {
    let account = req.account.trim();
    let password = req.password.trim();

    if account.is_empty() || password.is_empty() {
        return Err(AppError::invalid_input("账号或密码不能为空"));
    }
    if account.len() > MAX_CREDENTIAL_LEN || password.len() > MAX_CREDENTIAL_LEN {
        return Err(AppError::invalid_input("账号或密码长度不能超过 128"));
    }

    let response = service::build_login_response(account.to_string(), state.jwt_secret.len());
    Ok(Json(ApiResponse::ok(response)))
}

pub async fn refresh_token(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<RefreshTokenResponse>>, AppError> {
    let response = service::build_refresh_token_response(state.jwt_secret.len());
    Ok(Json(ApiResponse::ok(response)))
}

pub async fn get_async_routes() -> Result<Json<ApiResponse<Vec<AppRoute>>>, AppError> {
    let routes = service::build_routes();
    Ok(Json(ApiResponse::ok(routes)))
}
