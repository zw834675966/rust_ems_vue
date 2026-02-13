import { onErrorCaptured, ref, type Ref } from 'vue';

/**
 * Vue 错误边界 Hook
 * 用于捕获子组件错误并提供错误展示
 */
export function useErrorBoundary() {
  const error: Ref<Error | null> = ref(null);

  const errorHandler = (err: Error): boolean => {
    error.value = err;
    // 上报错误到监控系统
    console.error('[ErrorBoundary] Caught error:', err);
    return false; // 阻止错误继续传播
  };

  // 启用错误捕获
  onErrorCaptured(errorHandler);

  // 清除错误状态
  const clearError = () => {
    error.value = null;
  };

  return {
    error,
    clearError,
    errorHandler
  };
}

export default useErrorBoundary;
