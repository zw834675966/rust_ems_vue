# Pure Admin Thin 工程使用指南

> 生成日期: 2026-02-13
> 版本: 6.2.0
> 技术栈: Vue 3 + TypeScript + Vite + Element Plus + Pinia

---

## 目录结构

```
pure-admin-thin/
├── public/                     # 静态资源目录
│   └── platform-config.json   # 平台配置文件
├── src/
│   ├── api/                   # API 接口层
│   ├── assets/                 # 静态资源
│   ├── components/             # 全局组件
│   ├── config/                 # 全局配置
│   ├── directives/             # 自定义指令
│   ├── layout/                 # 布局组件
│   │   ├── components/        # 布局子组件
│   │   └── hooks/             # 布局相关 Hooks
│   ├── plugins/               # 插件配置
│   ├── router/                # 路由配置
│   ├── store/                 # 状态管理
│   ├── style/                 # 样式文件
│   ├── utils/                 # 工具函数
│   ├── views/                 # 页面视图
│   ├── App.vue               # 根组件
│   └── main.ts               # 入口文件
├── build/                     # 构建配置
├── types/                     # 类型声明
└── package.json
```

---

## API 层架构

### 1. 接口文件结构

```
src/api/
├── README.md                  # API 改造说明
├── user.ts                    # 用户相关接口
└── routes.ts                  # 动态路由接口
```

### 2. HTTP 请求工具

```
src/utils/http/
├── index.ts                   # HTTP 类封装
├── types.d.ts                 # 类型定义
└── README.md                  # 使用说明
```

### 3. API 调用示例

```typescript
// 1. 登录接口
import { getLogin, type LoginRequest, type LoginResponse } from "@/api/user";

const loginData: LoginRequest = {
  account: "admin",
  password: "123456"
};

const result = await getLogin(loginData);
// result 类型: LoginResponse
// 包含: accessToken, refreshToken, userId, avatar, username, nickname, roles, permissions
```

```typescript
// 2. 获取动态路由
import { getAsyncRoutes, type AsyncRoute } from "@/api/routes";

const routes = await getAsyncRoutes();
// routes 类型: AsyncRoute[]
```

### 4. HTTP 工具类使用

```typescript
import { http } from "@/utils/http";

// GET 请求
const data = await http.get<T>("/user/list", { params: { page: 1, size: 10 } });

// POST 请求
const result = await http.post<T>("/user/create", { data: { name: "张三" } });

// PUT 请求
await http.put<T>("/user/update/1", { data: { name: "李四" } });

// DELETE 请求
await http.delete<T>("/user/delete/1");
```

---

## 核心模块说明

### 1. 状态管理 (Pinia)

```
src/store/
├── index.ts                   # Store 入口
├── types.ts                   # 类型定义
├── utils.ts                   # 工具函数
└── modules/
    ├── user.ts                # 用户状态
    ├── permission.ts          # 权限状态
    ├── multiTags.ts           # 多标签状态
    ├── app.ts                 # 应用状态
    ├── settings.ts            # 设置状态
    └── epTheme.ts             # 主题状态
```

#### 用户状态使用

```typescript
import { useUserStoreHook } from "@/store/modules/user";

// 获取用户信息
const userStore = useUserStoreHook();
console.log(userStore.username);  // 用户名
console.log(userStore.roles);     // 角色数组
console.log(userStore.permissions); // 权限数组

// 登录
await userStore.loginByUsername({ account: "admin", password: "123456" });

// 登出
userStore.logOut();
```

### 2. 路由系统

```
src/router/
├── index.ts                   # 路由主配置 + 守卫
├── utils.ts                   # 路由工具函数
└── modules/
    ├── home.ts                # 首页路由
    ├── error.ts               # 错误页面路由
    └── remaining.ts           # 剩余路由
```

#### 路由守卫流程

```
┌─────────────────────────────────────────────────────────┐
│                    router.beforeEach                     │
├─────────────────────────────────────────────────────────┤
│  1. 检查页面是否已加载                                   │
│  2. 启动 NProgress 进度条                               │
│  3. 处理 keepAlive 缓存                                  │
│  4. 设置页面标题                                         │
│  5. 检查登录状态                                         │
│     ├─ 已登录 → 检查权限 → 放行/跳转403                  │
│     └─ 未登录 → 跳转登录页                               │
│  6. 加载动态路由 (首次访问)                              │
└─────────────────────────────────────────────────────────┘
```

#### 动态路由加载

```typescript
// 路由工具函数 (src/router/utils.ts)
import {
  initRouter,           // 初始化路由
  getTopMenu,          // 获取顶级菜单
  hasAuth,             // 权限检查
  formatTwoStageRoutes, // 二级路由格式化
  formatFlatteningRoutes // 路由扁平化
} from "@/router/utils";
```

### 3. 权限系统

#### 页面级权限

```vue
<template>
  <!-- 基于 roles -->
  <div v-if="hasRoles(['admin', 'editor'])">
    仅管理员和编辑可见
  </div>
</template>

<script setup lang="ts">
import { hasAuth } from "@/router/utils";

// 在脚本中使用
const canAccess = hasAuth("admin");
</script>
```

#### 按钮级权限

```vue
<template>
  <!-- 使用权限组件 -->
  <Auth :value="['btn_add']">
    <el-button>新增</el-button>
  </Auth>
  
  <!-- 使用权限指令 -->
  <el-button v-perms="['btn_edit']">编辑</el-button>
</template>
```

### 4. 布局系统

```
src/layout/
├── index.vue                 # 主布局
├── frame.vue                 # iframe 布局
├── redirect.vue              # 重定向组件
├── types.ts                  # 类型定义
├── hooks/                    # 布局 Hooks
│   ├── useTag.ts            # 标签页管理
│   ├── useNav.ts            # 导航处理
│   ├── useLayout.ts         # 布局控制
│   ├── useMultiFrame.ts     # 多窗口管理
│   └── useDataThemeChange.ts # 主题切换
└── components/
    ├── lay-sidebar/          # 侧边栏
    ├── lay-navbar/          # 导航栏
    ├── lay-tag/             # 标签页
    ├── lay-search/          # 搜索
    ├── lay-notice/          # 通知
    ├── lay-setting/         # 设置
    ├── lay-content/         # 内容区
    └── lay-footer/          # 页脚
```

### 5. 工具函数

```
src/utils/
├── auth.ts                  # 认证工具
├── http/                    # HTTP 请求
├── tree.ts                  # 树形结构处理
├── sso.ts                   # 单点登录
├── message.ts               # 消息提示
├── mitt.ts                  # 事件总线
├── print.ts                 # 打印功能
└── responsive.ts            # 响应式存储
```

---

## 页面视图结构

```
src/views/
├── login/                   # 登录页
│   ├── index.vue
│   └── utils/
│       ├── static.ts        # 静态数据
│       ├── rule.ts          # 校验规则
│       └── motion.ts        # 动画配置
├── welcome/                 # 首页
├── dashboard/               # 仪表盘
│   └── screen/             # 大屏展示
│       ├── index.vue
│       └── components/
│           ├── HistoryChart.vue
│           └── RealtimeMonitor.vue
├── device/                  # 设备管理
│   └── manage/
│       ├── index.vue        # 设备列表
│       └── components/
│           ├── DeviceDetailDrawer.vue
│           ├── DeviceFormDialog.vue
│           └── DeviceFilterBar.vue
├── permission/              # 权限管理
│   ├── page/               # 页面权限
│   └── button/             # 按钮权限
└── error/                   # 错误页面
    ├── 403.vue
    ├── 404.vue
    └── 500.vue
```

---

## 常用开发示例

### 1. 新增 API 接口

```typescript
// src/api/device.ts
import { http } from "@/utils/http";

export interface Device {
  id: number;
  name: string;
  status: string;
}

export interface DeviceParams {
  page?: number;
  size?: number;
  keyword?: string;
}

// 获取设备列表
export const getDeviceList = (params: DeviceParams) => {
  return http.request<Device[]>("get", "/device/list", { params });
};

// 创建设备
export const createDevice = (data: Partial<Device>) => {
  return http.request<Device>("post", "/device/create", { data });
};

// 更新设备
export const updateDevice = (id: number, data: Partial<Device>) => {
  return http.request<Device>("put", `/device/update/${id}`, { data });
};

// 删除设备
export const deleteDevice = (id: number) => {
  return http.request<void>("delete", `/device/delete/${id}`);
};
```

### 2. 新增页面

```vue
<!-- src/views/example/index.vue -->
<template>
  <div class="example-page">
    <el-card>
      <template #header>
        <span>示例页面</span>
      </template>
      
      <div class="filter-bar">
        <el-input v-model="keyword" placeholder="搜索" />
        <el-button type="primary" @click="loadData">查询</el-button>
      </div>
      
      <el-table :data="tableData" v-loading="loading">
        <el-table-column prop="id" label="ID" />
        <el-table-column prop="name" label="名称" />
        <el-table-column label="操作">
          <template #default="{ row }">
            <el-button type="primary" link @click="handleEdit(row)">
              编辑
            </el-button>
          </template>
        </el-table-column>
      </el-table>
      
      <el-pagination
        v-model:current-page="pagination.page"
        v-model:page-size="pagination.size"
        :total="pagination.total"
        @change="loadData"
      />
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { getDeviceList } from "@/api/device";

const keyword = ref("");
const loading = ref(false);
const tableData = ref([]);

const pagination = reactive({
  page: 1,
  size: 10,
  total: 0
});

const loadData = async () => {
  loading.value = true;
  try {
    const data = await getDeviceList({
      page: pagination.page,
      size: pagination.size,
      keyword: keyword.value
    });
    tableData.value = data?.list || [];
    pagination.total = data?.total || 0;
  } finally {
    loading.value = false;
  }
};

const handleEdit = (row: any) => {
  console.log("编辑", row);
};

onMounted(() => {
  loadData();
});
</script>

<style scoped>
.example-page {
  padding: 16px;
}
.filter-bar {
  margin-bottom: 16px;
  display: flex;
  gap: 12px;
}
</style>
```

### 3. 新增路由

```typescript
// src/router/modules/example.ts
export default {
  path: "/example",
  name: "Example",
  component: "Layout",
  meta: {
    title: "示例",
    icon: "ep:document",
    rank: 10
  },
  children: [
    {
      path: "/example/index",
      name: "ExampleIndex",
      component: "example/index",
      meta: {
        title: "示例页面",
        roles: ["admin"]
      }
    }
  ]
};
```

### 4. 新增 Store

```typescript
// src/store/modules/example.ts
import { defineStore } from "pinia";
import { ref } from "vue";

export const useExampleStore = defineStore("pure-example", () => {
  const count = ref(0);
  
  const increment = () => {
    count.value++;
  };
  
  const decrement = () => {
    count.value--;
  };
  
  return {
    count,
    increment,
    decrement
  };
});

export function useExampleStoreHook() {
  return useExampleStore(store);
}
```

---

## 环境变量

```bash
# .env.development
VITE_PORT=3000              # 开发端口
VITE_PUBLIC_PATH=/         # 公共路径
VITE_ROUTER_HISTORY=h5     # 路由模式 (hash/h5)
VITE_CDN=true              # 是否使用 CDN
VITE_COMPRESSION=gzip      # 压缩格式
VITE_HIDE_HOME=false       # 隐藏首页
```

---

## 常用命令

```bash
# 开发
pnpm dev

# 构建
pnpm build

# 构建 staging
pnpm build:staging

# 类型检查
pnpm typecheck

# 代码检查
pnpm lint

# 预览
pnpm preview
```

---

## 注意事项

1. **API 路径**: 所有 API 请求自动添加 `/api/v1` 前缀
2. **响应格式**: 后端需返回 `{ code, success, data, message }` 格式
3. **Token 刷新**: 自动处理 token 过期刷新
4. **动态路由**: 路由由后端返回，前端需在 `router/modules/` 添加映射组件
5. **权限控制**: 页面级权限通过 `meta.roles`，按钮级通过 `v-perms` 指令
