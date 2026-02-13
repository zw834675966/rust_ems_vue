# API 模块改造说明

1. `src/api/user.ts` 已切换到真实登录接口 `/api/v1/auth/login`。
2. 登录返回双 token（`accessToken` + `refreshToken`）和用户权限信息。
3. `src/api/routes.ts` 已切换到 `/api/v1/auth/routes` 拉取动态路由。
4. 动态路由字段与 pure-admin 对齐：`path`、`name`、`component`、`meta.title/icon/roles/showLink`。
