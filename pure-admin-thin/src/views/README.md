# EMS 页面模块规划落地说明

1. `dashboard/screen`：数字大屏首页，整合实时监控与历史趋势。
2. `dashboard/screen/components/RealtimeMonitor.vue`：实时指标与状态区。
3. `dashboard/screen/components/HistoryChart.vue`：历史曲线区。
4. `device/manage`：设备管理 CRUD 容器页。
5. `device/manage/components/*`：查询栏、编辑弹窗、详情抽屉骨架。
6. 上述页面通过后端动态路由 `component` 字段映射加载。
