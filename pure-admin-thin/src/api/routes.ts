import { http } from "@/utils/http";

/**
 * pure-admin 动态路由 meta 字段。
 * Rust 后端序列化 JSON 时必须与此结构一致。
 */
export interface AsyncRouteMeta {
  title: string;
  icon?: string;
  roles?: string[];
  showLink?: boolean;
  rank?: number;
  frameSrc?: string;
}

/**
 * 动态路由结构：
 * component 是后端返回的前端组件路径标识，前端在 router/utils.ts 中做映射。
 */
export interface AsyncRoute {
  path: string;
  name: string;
  component?: string;
  redirect?: string;
  parentId?: number | string | null;
  meta: AsyncRouteMeta;
  children?: AsyncRoute[];
}

/** 获取动态路由菜单 */
export const getAsyncRoutes = () => {
  return http.request<AsyncRoute[]>("get", "/auth/routes");
};
