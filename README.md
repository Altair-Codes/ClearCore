# ClearCore（净核）

轻量级、本地化、无广告的跨平台（macOS + Windows）系统清理与资源管理工具，基于 **Tauri 2 + Rust + Vue 3 + TypeScript + Vite** 构建。

## 核心设计原则

- **真实清理**：优先读取文件系统元数据与物理块占用（区分逻辑大小与实际磁盘占用）。
- **绝不虚报空间**：显式区分「本次可清理」「已隔离大小（同盘移动释放 `0 B`）」与「实际释放空间」。
- **绝不误删用户数据**：内置 L1–L4 四级风险分级与 `SecurityGuard` 底层守卫，拦截路径穿越、符号链接/Junction 与系统凭证目录。
- **全本地运行**：默认零联网请求，所有扫描、隔离、白名单与清理历史均存储在本地 SQLite。

## 技术栈

- **桌面壳层与引擎**：Tauri 2、Rust、`rayon` 有界并行扫描、`walkdir`、`sysinfo`、`rusqlite`（bundled SQLite）
- **前端工作台**：Vue 3、TypeScript（严格模式）、Pinia、`vue-i18n`（简/繁/英）、Tailwind CSS v4（纯 OKLCH 双模设计系统）、`reka-ui`、`lucide-vue-next`、`@tanstack/vue-virtual`

## Phase 1 已实现能力

- **智能扫描**：元数据并发扫描、实时弧形进度仪表、暂停/继续/取消、仅默认勾选 L1 低风险安全项
- **垃圾清理**：左分类树 + 右虚拟滚动列表（支持 60FPS 万级条目）、L1–L4 多维筛选、右侧浮层文件与规则详情抽屉、底部双轨结算栏
- **安全机制与规则引擎**：`rules/macos/junk.json` 与 `rules/windows/junk.json` 独立规则包、`SecurityGuard` 二次校验、同盘隔离区移动与恢复/彻底清空
- **清理记录与白名单**：清理历史台账、隔离区恢复中心、自定义白名单路径管理、深浅/跟随系统外观切换、`Cmd/Ctrl + K` 快速命令面板

## 本地开发与构建

要求 **Node 22+**（仓库已提供 `.nvmrc`）与 **Rust 工具链**：

```bash
nvm use 22
pnpm install
pnpm typecheck
pnpm dev         # 浏览器预览 UI（模拟引擎）
pnpm tauri dev   # 启动完整 Tauri 2 原生桌面窗口
pnpm tauri build # 打包原生发行版
```

## 自动打包发布与应用内热更新

仓库配置了 [.github/workflows/release.yml](.github/workflows/release.yml) 多平台构建流水线。推送 `v*` 标签后将自动构建并发布以下资产到 GitHub Releases：

- **macOS (Apple Silicon & Intel)**：`.dmg`、`.app.tar.gz`（含 `.sig`）、`.zip`
- **Windows (x64)**：`.exe`（NSIS 安装包及 `.sig`）、`.msi`（WiX 安装包及 `.sig`）、`.zip`（便携包）
- **热更新清单**：`latest.json`（Ed25519 签名校验）

发布新版本热更新流程：

1. 同步更新 `package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` 中的版本号（例如 `0.1.1`）。
2. 提交变更并推送标签：
   ```bash
   git tag v0.1.1 && git push origin v0.1.1
   ```
3. 已安装的 ClearCore 客户端启动时或在「设置 → 版本与热更新」中点击「检查更新」，即可自动校验签名并完成在线热更新。

## 目录结构

```text
ClearCore/
├── .github/workflows/     # GitHub Actions 多平台打包与发布工作流
├── DESIGN.md              # OKLCH 设计系统规范
├── docs/ipc-contract.md   # Tauri IPC 命令、事件与安全不变量契约
├── rules/                 # 分平台 JSON 清理规则配置
├── src/                   # Vue 3 + TypeScript 前端工作台
└── src-tauri/             # Rust 安全扫描/隔离引擎与 Tauri 2 配置
```
