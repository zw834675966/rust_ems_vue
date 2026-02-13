# Pure Admin Thin 工程树结构详解

> 生成日期: 2026-02-13
> 版本: 6.2.0

---

## 完整目录树

```
pure-admin-thin/
│
├── .vscode/                     # VS Code 配置
│   └── settings.json
│
├── build/                       # 构建配置目录
│   ├── plugins/                 # Vite 插件配置
│   │   └── index.ts
│   ├── optimize/                # 依赖优化配置
│   │   └── index.ts
│   ├── utils.ts                # 构建工具函数
│   └── compress.ts             # 压缩配置
│
├── public/                      # 静态公共资源
│   ├── favicon.ico
│   └── platform-config.json    # 平台配置文件
│
├── src/                        # 源代码目录
│   ├── api/                    # API 接口层
│   │   ├── README.md           # API 说明文档
│   │   ├── user.ts             # 用户接口 (登录/刷新token)
│   │   └── routes.ts           # 路由接口
│   │
│   ├── assets/                 # 静态资源
│   │   └── iconfont/           # 字体图标
│   │       ├── iconfont.css
│   │       ├── iconfont.js
│   │       └── iconfont.ttf
│   │
│   ├── components/             # 全局公共组件
│   │   ├── ReAuth/            # 权限组件
│   │   │   ├── index.ts
│   │   │   └── src/
│   │   │       └── auth.tsx
│   │   ├── ReCol/             # 响应式列组件
│   │   │   └── index.ts
│   │   ├── ReDialog/          # 弹窗组件
│   │   │   ├── index.ts
│   │   │   └── type.ts
│   │   ├── ReIcon/            # 图标组件
│   │   │   ├── index.ts
│   │   │   └── src/
│   │   │       ├── hooks.ts
│   │   │       ├── iconifyIconOnline.ts
│   │   │       ├── iconifyIconOffline.ts
│   │   │       ├── iconfont.ts
│   │   │       ├── offlineIcon.ts
│   │   │       └── types.ts
│   │   ├── RePerms/           # 权限指令组件
│   │   │   ├── index.ts
│   │   │   └── src/
│   │   │       └── perms.tsx
│   │   ├── RePureTableBar/    # 表格工具栏
│   │   │   ├── index.ts
│   │   │   └── src/
│   │   │       └── bar.tsx
│   │   ├── ReSegmented/       # 分段控制器
│   │   │   ├── index.ts
│   │   │   └── src/
│   │   │       ├── index.tsx
│   │   │       ├── index.css
│   │   │       └── type.ts
│   │   └── ReText/            # 文本组件
│   │       ├── index.ts
│   │       └── src/
│   │           └── index.vue
│   │
│   ├── config/                 # 全局配置
│   │   └── index.ts           # 配置获取/设置
│   │
│   ├── directives/             # 自定义指令
│   │   ├── auth/              # 权限指令
│   │   │   └── index.ts
│   │   ├── copy/              # 复制指令
│   │   │   └── index.ts
│   │   ├── index.ts            # 指令入口
│   │   ├── longpress/          # 长按指令
│   │   │   └── index.ts
│   │   ├── optimize/          # 性能优化指令
│   │   │   └── index.ts
│   │   ├── perms/             # 权限指令
│   │   │   └── index.ts
│   │   └── ripple/            # 波纹指令
│   │       ├── index.ts
│   │       └── index.scss
│   │
│   ├── layout/                 # 布局组件
│   │   ├── components/         # 布局子组件
│   │   │   ├── lay-content/   # 内容区
│   │   │   │   └── index.vue
│   │   │   ├── lay-footer/    # 页脚
│   │   │   │   └── index.vue
│   │   │   ├── lay-frame/     # iframe 框架
│   │   │   │   └── index.vue
│   │   │   ├── lay-navbar/    # 导航栏
│   │   │   │   └── index.vue
│   │   │   ├── lay-notice/    # 通知中心
│   │   │   │   ├── index.vue
│   │   │   │   ├── data.ts
│   │   │   │   └── components/
│   │   │   │       ├── NoticeItem.vue
│   │   │   │       └── NoticeList.vue
│   │   │   ├── lay-search/    # 全局搜索
│   │   │   │   ├── index.vue
│   │   │   │   ├── types.ts
│   │   │   │   └── components/
│   │   │   │       ├── SearchFooter.vue
│   │   │   │       ├── SearchHistory.vue
│   │   │   │       ├── SearchHistoryItem.vue
│   │   │   │       ├── SearchModal.vue
│   │   │   │       └── SearchResult.vue
│   │   │   ├── lay-setting/   # 设置面板
│   │   │   │   └── index.vue
│   │   │   ├── lay-sidebar/   # 侧边栏
│   │   │   │   ├── NavHorizontal.vue   # 顶部菜单模式
│   │   │   │   ├── NavMix.vue          # 混合菜单模式
│   │   │   │   ├── NavVertical.vue      # 侧边菜单模式
│   │   │   │   └── components/
│   │   │   │       ├── SidebarBreadCrumb.vue
│   │   │   │       ├── SidebarCenterCollapse.vue
│   │   │   │       ├── SidebarExtraIcon.vue
│   │   │   │       ├── SidebarFullScreen.vue
│   │   │   │       ├── SidebarItem.vue
│   │   │   │       ├── SidebarLeftCollapse.vue
│   │   │   │       ├── SidebarLinkItem.vue
│   │   │   │       ├── SidebarLogo.vue
│   │   │   │       └── SidebarTopCollapse.vue
│   │   │   └── lay-tag/       # 标签页
│   │   │       ├── index.vue
│   │   │       ├── index.scss
│   │   │       └── components/
│   │   │           └── TagChrome.vue
│   │   │
│   │   ├── hooks/             # 布局相关 Hooks
│   │   │   ├── useBoolean.ts
│   │   │   ├── useDataThemeChange.ts
│   │   │   ├── useLayout.ts
│   │   │   ├── useMultiFrame.ts
│   │   │   ├── useNav.ts
│   │   │   └── useTag.ts
│   │   │
│   │   ├── types.ts           # 类型定义
│   │   ├── frame.vue          # iframe 布局
│   │   ├── index.vue          # 主布局
│   │   └── redirect.vue       # 重定向
│   │
│   ├── plugins/               # 插件配置
│   │   ├── echarts.ts         # ECharts 配置
│   │   └── elementPlus.ts     # Element Plus 配置
│   │
│   ├── router/                # 路由配置
│   │   ├── index.ts           # 路由主文件 + 守卫
│   │   ├── utils.ts           # 路由工具函数
│   │   └── modules/           # 路由模块
│   │       ├── error.ts       # 错误页面路由
│   │       ├── home.ts        # 首页路由
│   │       └── remaining.ts   # 剩余路由
│   │
│   ├── store/                 # 状态管理
│   │   ├── index.ts           # Store 入口
│   │   ├── types.ts           # 类型定义
│   │   ├── utils.ts           # 工具函数
│   │   └── modules/           # Store 模块
│   │       ├── app.ts         # 应用状态
│   │       ├── epTheme.ts     # 主题状态
│   │       ├── multiTags.ts    # 多标签状态
│   │       ├── permission.ts  # 权限状态
│   │       ├── settings.ts     # 设置状态
│   │       └── user.ts        # 用户状态
│   │
│   ├── style/                 # 样式文件
│   │   ├── dark.scss          # 暗色主题
│   │   ├── element-plus.scss  # Element Plus 样式覆盖
│   │   ├── index.scss         # 公共样式
│   │   ├── login.css          # 登录页样式
│   │   ├── reset.scss         # 重置样式
│   │   ├── sidebar.scss       # 侧边栏样式
│   │   ├── tailwind.css       # Tailwind CSS
│   │   ├── theme.scss         # 主题变量
│   │   └── transition.scss    # 过渡动画
│   │
│   ├── utils/                 # 工具函数
│   │   ├── auth.ts            # 认证工具
│   │   ├── errorBoundary.ts   # 错误边界
│   │   ├── globalPolyfills.ts # 全局 polyfill
│   │   ├── http/              # HTTP 请求工具
│   │   │   ├── index.ts
│   │   │   ├── types.d.ts
│   │   │   └── README.md
│   │   ├── localforage/       # 本地存储
│   │   │   ├── index.ts
│   │   │   └── types.d.ts
│   │   ├── mitt.ts            # 事件总线
│   │   ├── print.ts           # 打印
│   │   ├── progress/          # 进度条
│   │   │   └── index.ts
│   │   ├── propTypes.ts       # 属性类型
│   │   ├── responsive.ts       # 响应式存储
│   │   ├── sso.ts             # 单点登录
│   │   ├── tree.ts            # 树形工具
│   │   └── message.ts         # 消息提示
│   │
│   ├── views/                 # 页面视图
│   │   ├── README.md          # 视图说明
│   │   ├── dashboard/         # 仪表盘
│   │   │   └── screen/       # 大屏
│   │   │       ├── index.vue
│   │   │       └── components/
│   │   │           ├── HistoryChart.vue
│   │   │           └── RealtimeMonitor.vue
│   │   ├── device/            # 设备管理
│   │   │   └── manage/
│   │   │       ├── index.vue
│   │   │       └── components/
│   │   │           ├── DeviceDetailDrawer.vue
│   │   │           ├── DeviceFilterBar.vue
│   │   │           └── DeviceFormDialog.vue
│   │   ├── error/             # 错误页面
│   │   │   ├── 403.vue
│   │   │   ├── 404.vue
│   │   │   └── 500.vue
│   │   ├── login/             # 登录页
│   │   │   ├── index.vue
│   │   │   └── utils/
│   │   │       ├── motion.ts
│   │   │       ├── rule.ts
│   │   │       └── static.ts
│   │   ├── permission/        # 权限管理
│   │   │   ├── button/
│   │   │   │   ├── index.vue
│   │   │   │   └── perms.vue
│   │   │   └── page/
│   │   │       └── index.vue
│   │   └── welcome/           # 欢迎页
│   │       └── index.vue
│   │
│   ├── App.vue               # 根组件
│   └── main.ts               # 入口文件
│
├── types/                     # 类型声明
│   └── *.d.ts
│
├── package.json              # 项目配置
├── tsconfig.json             # TypeScript 配置
├── vite.config.ts            # Vite 配置
├── eslint.config.js          # ESLint 配置
├── prettierrc.js             # Prettier 配置
└── stylelint.config.js      # Stylelint 配置
```

---

## 目录功能速查表

| 目录 | 功能 | 关键文件 |
|------|------|----------|
| `src/api/` | API 接口定义 | user.ts, routes.ts |
| `src/components/` | 全局组件 | ReAuth, ReDialog, ReTable |
| `src/config/` | 全局配置 | index.ts |
| `src/directives/` | 自定义指令 | v-perms, v-auth |
| `src/layout/` | 页面布局 | index.vue, 侧边栏/导航栏/标签页 |
| `src/plugins/` | 插件配置 | elementPlus, echarts |
| `src/router/` | 路由系统 | index.ts, utils.ts |
| `src/store/` | 状态管理 | user.ts, permission.ts |
| `src/utils/` | 工具函数 | http, auth, tree |
| `src/views/` | 业务页面 | login, dashboard, device |

---

## 文件命名规范

### 组件命名
- 目录: `PascalCase` (如 `ReDialog`)
- 文件: `index.vue` 或 `PascalCase.vue` (如 `DeviceList.vue`)
- 组件 props: `camelCase`

### 工具函数
- 目录: `camelCase` (如 `localforage`)
- 文件: `camelCase.ts` (如 `auth.ts`)

### 路由模块
- 文件: `camelCase.ts` (如 `home.ts`, `error.ts`)

---

## 依赖关系图

```
main.ts
  ├── App.vue
  │   ├── layout/index.vue
  │   │   ├── lay-sidebar/
  │   │   ├── lay-navbar/
  │   │   └── lay-tag/
  │   └── views/* (动态渲染)
  │
  ├── store/index.ts
  │   └── modules/*
  │
  ├── router/index.ts
  │   ├── router/utils.ts
  │   └── modules/*
  │
  └── plugins/*
       ├── elementPlus.ts
       └── echarts.ts
```

---

## 开发快速索引

### 需要修改的场景

| 场景 | 修改文件 |
|------|----------|
| 新增 API | `src/api/` 下新建 `xxx.ts` |
| 新增页面 | `src/views/` 下新建目录 |
| 新增路由 | `src/router/modules/` 下新建 `xxx.ts` |
| 新增 Store | `src/store/modules/` 下新建 `xxx.ts` |
| 新增组件 | `src/components/` 下新建目录 |
| 修改布局 | `src/layout/` 下的对应组件 |
| 修改配置 | `src/config/index.ts` 或 `public/platform-config.json` |
