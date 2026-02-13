<template>
  <div class="screen-page">
    <header class="screen-header">能源管理数字大屏</header>
    <section class="screen-grid">
      <RealtimeMonitor />
      <HistoryChart />
    </section>
  </div>
</template>

<script setup lang="ts">
import RealtimeMonitor from "./components/RealtimeMonitor.vue";
import HistoryChart from "./components/HistoryChart.vue";

/**
 * 大屏首页容器：
 * 1. 汇总实时监控与历史趋势两个核心业务区块。
 * 2. 页面通过动态路由 `/dashboard/screen` 由后端下发并注册。
 */
</script>

<style scoped>
.screen-page {
  min-height: 100%;
  padding: 16px;
  background: linear-gradient(135deg, #0d1b2a, #1b263b);
}

.screen-header {
  margin-bottom: 12px;
  color: #e0e1dd;
  font-size: 24px;
  font-weight: 700;
}

.screen-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}
</style>
