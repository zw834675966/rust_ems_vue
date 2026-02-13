use uuid::Uuid;

use super::types::{AppRoute, LoginResponse, RefreshTokenResponse, RouteMeta};

const TOKEN_TTL_SECONDS: i64 = 7200;
const TOKEN_TYPE_BEARER: &str = "Bearer";
const TENANT_ID: &str = "tenant_demo_001";
const ADMIN_ROLE: &str = "admin";
const OPERATOR_ROLE: &str = "operator";
const ADMIN_PERMISSION: &str = "*:*:*";

pub fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    duration.as_millis() as i64
}

pub fn issue_tokens(jwt_secret_len: usize) -> (String, String, i64, i64, String) {
    let issued_at = now_ms();
    let expires_at = issued_at + TOKEN_TTL_SECONDS * 1000;
    let user_id = Uuid::new_v4().to_string();
    let access_token = format!("access.{}.{}", user_id, jwt_secret_len);
    let refresh_token = format!("refresh.{}.{}", user_id, jwt_secret_len);

    (
        access_token,
        refresh_token,
        TOKEN_TTL_SECONDS,
        expires_at,
        user_id,
    )
}

pub fn build_login_response(account: String, jwt_secret_len: usize) -> LoginResponse {
    let (access_token, refresh_token, expires_in, expires, user_id) = issue_tokens(jwt_secret_len);

    LoginResponse {
        access_token,
        refresh_token,
        token_type: TOKEN_TYPE_BEARER.to_string(),
        expires_in,
        expires,
        user_id,
        tenant_id: TENANT_ID.to_string(),
        avatar: String::new(),
        username: account.clone(),
        nickname: account,
        roles: vec![ADMIN_ROLE.to_string()],
        permissions: vec![ADMIN_PERMISSION.to_string()],
    }
}

pub fn build_refresh_token_response(jwt_secret_len: usize) -> RefreshTokenResponse {
    let (access_token, refresh_token, expires_in, expires, _user_id) = issue_tokens(jwt_secret_len);

    RefreshTokenResponse {
        access_token,
        refresh_token,
        token_type: TOKEN_TYPE_BEARER.to_string(),
        expires_in,
        expires,
    }
}

pub fn build_routes() -> Vec<AppRoute> {
    vec![AppRoute {
        path: "/dashboard".to_string(),
        name: "Dashboard".to_string(),
        component: Some("layout".to_string()),
        redirect: Some("/dashboard/screen".to_string()),
        parent_id: None,
        meta: RouteMeta {
            title: "数字大屏".to_string(),
            icon: Some("ri:dashboard-3-line".to_string()),
            roles: vec![ADMIN_ROLE.to_string(), OPERATOR_ROLE.to_string()],
            show_link: true,
            rank: Some(1),
        },
        children: vec![AppRoute {
            path: "/dashboard/screen".to_string(),
            name: "DashboardScreen".to_string(),
            component: Some("dashboard/screen/index".to_string()),
            redirect: None,
            parent_id: Some(1),
            meta: RouteMeta {
                title: "大屏首页".to_string(),
                icon: None,
                roles: vec![ADMIN_ROLE.to_string(), OPERATOR_ROLE.to_string()],
                show_link: true,
                rank: Some(1),
            },
            children: vec![],
        }],
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn now_ms_is_non_negative_and_monotonic() {
        let first = now_ms();
        let second = now_ms();
        assert!(first >= 0);
        assert!(second >= first);
    }

    #[test]
    fn token_format_contains_expected_prefixes() {
        let (access, refresh, expires_in, expires_at, user_id) = issue_tokens(8);
        assert!(access.starts_with("access."));
        assert!(refresh.starts_with("refresh."));
        assert_eq!(expires_in, 7200);
        assert!(expires_at > 0);
        assert!(!user_id.is_empty());
    }

    #[test]
    fn routes_include_dashboard() {
        let routes = build_routes();
        assert!(!routes.is_empty());
        assert_eq!(routes[0].path, "/dashboard");
        assert_eq!(routes[0].children[0].path, "/dashboard/screen");
    }
}
