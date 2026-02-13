use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use ems::{api::auth::AppState, app_router};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

fn test_app() -> axum::Router {
    app_router(AppState {
        jwt_secret: "integration_test_secret".to_string(),
    })
}

async fn response_json(response: axum::response::Response) -> Value {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body should be readable")
        .to_bytes();
    serde_json::from_slice(&bytes).expect("response must be valid json")
}

#[tokio::test]
async fn login_rejects_blank_credentials() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::post("/api/v1/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"account":" ","password":"x"}).to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("request should be handled");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let payload = response_json(response).await;
    assert_eq!(payload["code"], 40001);
    assert_eq!(payload["success"], false);
}

#[tokio::test]
async fn login_returns_success_payload() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::post("/api/v1/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"account":"admin","password":"pass123"}).to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("request should be handled");

    assert_eq!(response.status(), StatusCode::OK);
    let payload = response_json(response).await;
    assert_eq!(payload["code"], 0);
    assert_eq!(payload["success"], true);
    assert_eq!(payload["data"]["tokenType"], "Bearer");
    assert!(
        payload["data"]["accessToken"]
            .as_str()
            .is_some_and(|value| !value.is_empty())
    );
    assert!(
        payload["data"]["userId"]
            .as_str()
            .is_some_and(|value| !value.is_empty())
    );
}

#[tokio::test]
async fn refresh_token_returns_token_payload() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::post("/api/v1/auth/refresh-token")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("request should be handled");

    assert_eq!(response.status(), StatusCode::OK);
    let payload = response_json(response).await;
    assert_eq!(payload["code"], 0);
    assert_eq!(payload["data"]["tokenType"], "Bearer");
    assert!(
        payload["data"]["refreshToken"]
            .as_str()
            .is_some_and(|value| value.starts_with("refresh."))
    );
}

#[tokio::test]
async fn routes_contains_dashboard_node() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::get("/api/v1/auth/routes")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("request should be handled");

    assert_eq!(response.status(), StatusCode::OK);
    let payload = response_json(response).await;
    assert_eq!(payload["code"], 0);
    assert_eq!(payload["success"], true);
    assert_eq!(payload["data"][0]["path"], "/dashboard");
    assert_eq!(payload["data"][0]["meta"]["showLink"], true);
}
