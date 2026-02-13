use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;

/**
 * 前后端统一响应包装器：
 * 约定 `code=0 && success=true` 为业务成功。
 * 前端 Axios 响应拦截器会在该条件成立时返回 data。
 */
#[derive(Debug, Serialize)]
pub struct ApiResponse<T>
where
    T: Serialize,
{
    pub code: i32,
    pub success: bool,
    pub data: T,
    pub message: String,
}

impl<T> ApiResponse<T>
where
    T: Serialize,
{
    /// 统一成功返回。
    pub fn ok(data: T) -> Self {
        Self {
            code: 0,
            success: true,
            data,
            message: "ok".to_string(),
        }
    }
}

impl ApiResponse<serde_json::Value> {
    pub fn fail(code: i32, message: &str) -> Self {
        Self {
            code,
            success: false,
            data: serde_json::json!({}),
            message: message.to_string(),
        }
    }
}

/// 统一失败返回，保持 JSON 字段结构稳定。
pub fn err(code: i32, message: &str, status: StatusCode) -> impl IntoResponse {
    let body = ApiResponse::fail(code, message);
    (status, Json(body))
}
