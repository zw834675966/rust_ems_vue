# HTTP 模块改造说明

1. 已移除 Mock 依赖，统一对接真实后端。
2. 全部请求默认追加 `/api/v1` 前缀（在 `src/utils/http/index.ts` 的 `baseURL`）。
3. 响应必须符合 `{ code, success, data, message }`。
4. 仅当 `success=true` 且 `code=0` 时，拦截器才返回 `data` 给业务层。
5. `Authorization: Bearer <token>` 自动注入，刷新 token 走 `/auth/refresh-token`。
