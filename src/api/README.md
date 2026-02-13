# 后端 API 模块说明

1. 所有接口统一挂载在 `/api/v1`，与前端 `Axios baseURL` 对齐。
2. 所有返回体统一为 `{ code, success, data, message }`，由 `src/common/response.rs` 提供。
3. `auth/login`：接收 `account/password`，返回双 token + 用户权限信息。
4. `auth/routes`：返回 pure-admin 兼容的动态路由树（包含 `path/name/meta.roles/showLink`）。
5. 多租户 RBAC 建议：先按 `tenant_id` 过滤菜单，再按 `role_ids`、`user_id` 叠加细粒度权限。
