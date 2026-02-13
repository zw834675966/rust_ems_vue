import Axios, {
  type AxiosInstance,
  type AxiosRequestConfig,
  type CustomParamsSerializer
} from "axios";
import type {
  ApiResult,
  PureHttpError,
  RequestMethods,
  PureHttpResponse,
  PureHttpRequestConfig
} from "./types.d";
import { stringify } from "qs";
import { getToken, formatToken } from "@/utils/auth";
import { useUserStoreHook } from "@/store/modules/user";

// 相关配置请参考：www.axios-js.com/zh-cn/docs/#axios-request-config-1
const defaultConfig: AxiosRequestConfig = {
  // 统一后端 API 前缀，所有请求默认走 /api/v1
  baseURL: "/api/v1",
  // 请求超时时间
  timeout: 10000,
  headers: {
    Accept: "application/json, text/plain, */*",
    "Content-Type": "application/json",
    "X-Requested-With": "XMLHttpRequest"
  },
  // 数组格式参数序列化（https://github.com/axios/axios/issues/5142）
  paramsSerializer: {
    serialize: stringify as unknown as CustomParamsSerializer
  }
};

class PureHttp {
  private static axiosInstance: AxiosInstance = Axios.create(defaultConfig);
  private static requests: Array<(token: string) => void> = [];
  private static isRefreshing = false;
  private static initConfig: PureHttpRequestConfig = {};

  constructor() {
    this.httpInterceptorsRequest();
    this.httpInterceptorsResponse();
  }

  private static retryOriginalRequest(config: PureHttpRequestConfig): Promise<AxiosRequestConfig> {
    return new Promise(resolve => {
      PureHttp.requests.push((token: string) => {
        config.headers!["Authorization"] = formatToken(token);
        resolve(config);
      });
    });
  }

  private httpInterceptorsRequest(): void {
    PureHttp.axiosInstance.interceptors.request.use(
      async (config: PureHttpRequestConfig): Promise<AxiosRequestConfig> => {
        // 优先判断post/get等方法是否传入回调，否则执行初始化设置等回调
        if (typeof config.beforeRequestCallback === "function") {
          config.beforeRequestCallback(config);
          return config;
        }
        if (PureHttp.initConfig.beforeRequestCallback) {
          PureHttp.initConfig.beforeRequestCallback(config);
          return config;
        }

        /** 请求白名单，放置一些不需要`token`的接口 */
        const whiteList = ["/auth/refresh-token", "/auth/login"];
        if (whiteList.some(url => config.url?.endsWith(url))) {
          return config;
        }

        const data = getToken();
        if (!data) {
          return config;
        }

        const now = Date.now();
        const expired = parseInt(String(data.expires)) - now <= 0;

        if (expired) {
          if (!PureHttp.isRefreshing) {
            PureHttp.isRefreshing = true;
            useUserStoreHook()
              .handRefreshToken({ refreshToken: data.refreshToken })
              .then(res => {
                const token = res.accessToken;
                config.headers!["Authorization"] = formatToken(token);
                PureHttp.requests.forEach(cb => cb(token));
                PureHttp.requests = [];
              })
              .finally(() => {
                PureHttp.isRefreshing = false;
              });
          }
          return PureHttp.retryOriginalRequest(config);
        }

        config.headers!["Authorization"] = formatToken(data.accessToken);
        return config;
      },
      error => Promise.reject(error)
    );
  }

  private httpInterceptorsResponse(): void {
    PureHttp.axiosInstance.interceptors.response.use(
      (response: PureHttpResponse) => {
        const $config = response.config;
        if (typeof $config.beforeResponseCallback === "function") {
          return $config.beforeResponseCallback(response);
        }
        if (PureHttp.initConfig.beforeResponseCallback) {
          return PureHttp.initConfig.beforeResponseCallback(response);
        }

        /**
         * 前后端协议握手点：
         * Rust 后端必须返回 { code, success, data, message }。
         * 只有 success=true 且 code=0 才向业务层返回 data。
         */
        const result = response.data as ApiResult<unknown>;
        if (result?.success && result.code === 0) {
          return result.data;
        }
        return Promise.reject(new Error(result?.message || "接口返回异常，请联系后端排查"));
      },
      (error: PureHttpError) => {
        const $error = error;
        $error.isCancelRequest = Axios.isCancel($error);
        // 如果后端返回统一错误结构，优先展示后端 message
        const serverMessage = ($error.response?.data as ApiResult<unknown>)?.message;
        if (serverMessage) {
          $error.message = serverMessage;
        }
        return Promise.reject($error);
      }
    );
  }

  public request<T>(
    method: RequestMethods,
    url: string,
    param?: AxiosRequestConfig,
    axiosConfig?: PureHttpRequestConfig
  ): Promise<T> {
    const config = {
      method,
      url,
      ...param,
      ...axiosConfig
    } as PureHttpRequestConfig;

    return PureHttp.axiosInstance.request(config) as Promise<T>;
  }

  public post<T, P = unknown>(
    url: string,
    params?: AxiosRequestConfig<P>,
    config?: PureHttpRequestConfig
  ): Promise<T> {
    return this.request<T>("post", url, params, config);
  }

  public get<T, P = unknown>(
    url: string,
    params?: AxiosRequestConfig<P>,
    config?: PureHttpRequestConfig
  ): Promise<T> {
    return this.request<T>("get", url, params, config);
  }

  public put<T, P = unknown>(
    url: string,
    params?: AxiosRequestConfig<P>,
    config?: PureHttpRequestConfig
  ): Promise<T> {
    return this.request<T>("put", url, params, config);
  }

  public delete<T, P = unknown>(
    url: string,
    params?: AxiosRequestConfig<P>,
    config?: PureHttpRequestConfig
  ): Promise<T> {
    return this.request<T>("delete", url, params, config);
  }
}

export const http = new PureHttp();
