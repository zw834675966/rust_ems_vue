<template>
  <section class="device-manage">
    <header class="toolbar">设备管理（CRUD 骨架）</header>
    <DeviceFilterBar />
    <div class="table-placeholder">设备表格区域（待接入真实分页接口）</div>
    <DeviceFormDialog />
    <DeviceDetailDrawer />
  </section>
</template>

<script setup lang="ts">
import DeviceFilterBar from "./components/DeviceFilterBar.vue";
import DeviceFormDialog from "./components/DeviceFormDialog.vue";
import DeviceDetailDrawer from "./components/DeviceDetailDrawer.vue";

/**
 * 设备管理主页骨架：
 * 1. 查询条件栏（按站点、设备类型、在线状态过滤）
 * 2. 表格与分页（列表接口）
 * 3. 新增/编辑弹窗 + 详情抽屉
 */
</script>

<style scoped>
.device-manage {
  padding: 16px;
}

.toolbar {
  margin-bottom: 12px;
  font-size: 18px;
  font-weight: 700;
}

.table-placeholder {
  min-height: 240px;
  padding: 12px;
  border: 1px dashed #d9d9d9;
  border-radius: 6px;
}
</style>
