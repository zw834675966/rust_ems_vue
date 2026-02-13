import { http } from "@/utils/http";
import type { TokenPair } from "@/utils/http/types.d";

/**
 * 登录入参：
 * 与 Rust 后端 `LoginRequest { account, password }` 严格对齐。
 */
export interface LoginRequest {
  account: string;
  password: string;
}

/**
 * 登录返回结构：
 * 1. token 字段用于前端鉴权与刷新。
 * 2. 用户基础信息用于 pure-admin 的头像、角色、按钮权限渲染。
 */
export interface LoginResponse extends TokenPair {
  userId: string;
  tenantId: string;
  avatar: string;
  username: string;
  nickname: string;
  roles: string[];
  permissions: string[];
}

/**
 * 刷新 token 入参。
 */
export interface RefreshTokenRequest {
  refreshToken: string;
}

/**
 * 刷新 token 返回结构：
 * 复用 TokenPair，确保 setToken 处理逻辑一致。
 */
export type RefreshTokenResponse = TokenPair;

/** 登录 */
export const getLogin = (data: LoginRequest) => {
  return http.request<LoginResponse>("post", "/auth/login", { data });
};

/** 刷新 token */
export const refreshTokenApi = (data: RefreshTokenRequest) => {
  return http.request<RefreshTokenResponse>("post", "/auth/refresh-token", {
    data
  });
};
