# Codex Skills 使用文档（Rust Skills）

## 1. 先决条件

- 你已经安装 `rust-skills` 到 `~/.codex/skills`
- 安装后需要 **重启 Codex** 才会生效

## 2. 使用方式：主动调用 vs 自动触发

### 2.1 主动调用（推荐）

在问题里明确写技能名，命中最稳定。

示例：

- `用 rust-router 分析这个 E0382 报错`
- `用 m07-concurrency 评审这段 async 代码是否有并发风险`
- `用 domain-web 给这个 Actix API 设计建议`
  - 现在你可以使用以下命令：
  - /rust-features [version] - 获取 Rust 版本特性
  - /crate-info <crate> - 获取 crate 信息
  - /docs <crate> [item] - 获取 API 文档
  - /sync-crate-skills - 从 Cargo.toml 同步依赖技能


### 2.2 自动触发（可用）

不写技能名也可以。问题信号足够明显时，Codex 会自动选择对应技能。

示例：

- `这个 Rust 报错 E0597 是什么原因，怎么改更合理？`
- `帮我看这段 Tokio 并发模型是否会阻塞`

注意：

- 自动触发不是 100% 命中
- 想要稳定结果，建议优先主动点名技能

## 3. 常用技能速查

- `rust-router`：总入口，先做问题路由
- `rust-learner`：Rust 版本 / crate 信息查询
- `coding-guidelines`：Rust 编码规范与最佳实践
- `unsafe-checker`：`unsafe` / FFI 风险审查
- `m01-ownership`：所有权 / 借用 / 生命周期
- `m06-error-handling`：`Result`、错误传播、错误建模
- `m07-concurrency`：`async`、线程、`Send/Sync` 问题
- `m10-performance`：性能分析与优化方向
- `domain-web`：Web 服务领域约束与架构建议
- `domain-cli`：CLI 设计与工程实践

## 4. 推荐提问模板

### 4.1 编译错误

```text
用 rust-router + m01-ownership 分析：
报错：E0382
代码：
<粘贴代码>
约束：不希望通过无脑 clone 修复
```

### 4.2 架构评审

```text
用 domain-web + m09-domain 评审这个模块设计：
目标：高并发、低延迟
代码/结构：
<粘贴代码或目录>
请给：问题点、重构建议、风险
```

### 4.3 并发问题

```text
用 m07-concurrency 分析这段 Tokio 代码：
<粘贴代码>
关注：死锁风险、阻塞点、取消安全
```

## 5. 实战建议

- 先 `rust-router`，再进入具体技能（如 `m01/m06/m07`）
- 每次提问写清楚：
  - 目标（要什么结果）
  - 约束（性能/可读性/不能改接口等）
  - 上下文（Rust 版本、crate、关键代码）
- 如果答案偏泛，下一轮直接指定技能并要求“给可落地修改方案 + patch”

## 6. 故障排查

- 技能没生效：先重启 Codex
- 结果不稳定：改为主动调用技能名
- 找不到新技能：确认目录下存在  
  `C:\Users\zw\.codex\skills\rust-router` 等技能目录

## 7. Actionbook 插件（已安装）

本机已安装以下组件：

- Codex Skill：`C:\Users\zw\.codex\skills\actionbook`
- CLI：`@actionbookdev/cli`（当前版本示例：`actionbook 0.7.2`）

### 7.1 安装与验证命令

```bash
# 安装 skill（已执行）
python C:/Users/zw/.codex/skills/.system/skill-installer/scripts/install-skill-from-github.py --repo actionbook/actionbook --path skills/actionbook

# 安装 CLI（已执行）
npm install -g @actionbookdev/cli

# 验证版本
actionbook --version

# 可选初始化（首次使用建议执行）
actionbook setup
```

### 7.2 如何在对话中使用

主动调用（推荐）：

- `用 actionbook 打开并分析这个页面的关键可点击元素：<URL>`
- `用 actionbook 给我这个网页流程的操作步骤（登录 -> 搜索 -> 提交）`
- `先用 actionbook 抓取页面结构，再帮我写自动化脚本`

自动触发（可用）：

- 当你的问题明显是“网页操作/页面结构分析/浏览器自动化”时，Codex 可能自动选用 `actionbook`
- 若没命中，直接在问题里写“用 actionbook …”

### 7.3 适用场景

- 需要识别网页操作路径（按钮、输入框、导航流程）
- 需要稳定网页自动化步骤，而不是靠猜 DOM
- 需要先理解页面结构，再生成测试或自动化代码
