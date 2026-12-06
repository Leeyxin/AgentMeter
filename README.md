<p align="center">
  <img src="./src-tauri/icons/icon.svg" width="84" alt="AgentMeter Logo" />
</p>

<h1 align="center">AgentMeter</h1>

<p align="center">
  <strong>跨平台（macOS / Windows / Android）AI 编程助手遥测仪表盘与配额伴侣</strong><br />
  原生支持 <b>Antigravity (反重力)</b> 与 <b>OpenAI Codex</b> · 本地优先隐私保护 · 局域网 / Tailscale 扫码直连同步
</p>

<p align="center">
  <a href="https://github.com/Leeyxin/AgentMeter/releases/latest">
    <img src="https://img.shields.io/github/v/release/Leeyxin/AgentMeter?style=flat-square&color=22d3ee&label=Release" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Android-a78bfa?style=flat-square" alt="Platforms" />
  <img src="https://img.shields.io/badge/Stack-Tauri%20v2%20%2B%20Rust%20%2B%20React-34d399?style=flat-square" alt="Tech Stack" />
  <a href="./LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-slate?style=flat-square" alt="MIT License" />
  </a>
</p>

<p align="center">
  <a href="https://github.com/Leeyxin/AgentMeter/releases">下载安装包</a> ·
  <a href="./README.en.md">English</a> ·
  <a href="./docs/ARCHITECTURE.md">架构设计</a> ·
  <a href="./docs/ANDROID_WIDGET.md">Android 桌面小组件</a>
</p>

---

## 界面预览

<table>
  <tr>
    <td align="center" width="50%">
      <img src="./docs/screenshots/deck-aether.png" width="320" alt="Aether Cyan HUD" /><br />
      <sub><b>主仪表盘 · 赛博青（Aether Cyan）</b><br />180° 地平线弧 + ECG 脉搏 + 24 格 LED 燃料条 + 耗尽预测</sub>
    </td>
    <td align="center" width="50%">
      <img src="./docs/screenshots/deck-apex.png" width="320" alt="Apex Red HUD" /><br />
      <sub><b>一键换肤 · F1 赤红（Apex Red）</b><br />另内置极简点阵（Monolith Dot）与中/英文实时切换</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="./docs/screenshots/flux-analytics.png" width="320" alt="7-Day Flux & Project Attribution" /><br />
      <sub><b>会话与归因 · 7 天通量波形</b><br />每日 Token 消耗柱状图 + 项目消耗归因榜 + 缓存命中率</sub>
    </td>
    <td align="center" width="50%">
      <img src="./docs/screenshots/link-sync.png" width="320" alt="QR Pairing & Multi-Device Fleet" /><br />
      <sub><b>跨端互联 · 二维码配对 & 舰队总览</b><br />局域网 / Tailscale 零部署扫码直连 Android + 多设备聚合</sub>
    </td>
  </tr>
</table>

---

## 为什么做 AgentMeter？

在日常高强度使用 **Antigravity (反重力)**、**OpenAI Codex** 等 AI 编程助手时，经常会遇到 5 小时滚动配额突然触顶、不知道缓存命中率高不高、离开电脑时想知道长任务跑完没有等问题。

**AgentMeter** 基于 **Tauri v2 + Rust + React 19** 构建，采用原创的 **Aether Telemetry HUD（航天遥测驾驶舱）** 视觉风格，用一套代码同时覆盖 **macOS、Windows 与 Android**。

---

## 核心特性

### 1. 原创遥测驾驶舱视觉（Aether Telemetry HUD）
- **180° 航天地平线弧形仪 + 实时 ECG 神经脉搏波**：点击顶部键帽（`AGY` / `CDX`）即可切换聚焦不同 Agent，动态变换仪表光效。
- **24 格 LED 分段燃料舱配额条**：用高对比度硬件分段能量条直观呈现 5h / 7d / 模型池剩余额度与重置倒计时，低配额自动切入琥珀/绯红警戒色。
- **3 套原创皮肤一键切换**：
  - **赛博青（Aether Cyan）** — 黑曜石点阵 + 电光青/霓虹紫
  - **F1 赤红（Apex Red）** — 碳纤维黑 + 赛道红/遥测琥珀
  - **极简点阵（Monolith Dot）** — 高对比黑白点阵 + 荧光酸橙 LED
- **中 / 英文即时切换**：顶栏一键切换语言并本地持久化，时间倒计时与诊断文案同步本地化。

### 2. 深度本地采集与智能分析
- **Antigravity (反重力)**：自动识别本机 Antigravity 2.0 桌面端与 `~/.gemini/antigravity/brain` 会话元数据，实时统计 5 小时步数、工具调用次数与估算通量；同时支持配置 `agy` CLI（`agy -p "/usage"`）获取实时多模型池配额。
- **OpenAI Codex**：解析 `~/.codex/sessions/**/*.jsonl` 中的 `token_count` 与 `rate_limits`，实时展示 5h / 7d 窗口余量、**Prompt 缓存命中率 (%)** 与 API 等效成本。
- **配额耗尽预测（Burn Rate & ETA）**：基于 SQLite 历史快照斜率计算每小时消耗速率（`%/时`）与预计耗尽时间，自动判断是否能撑到下次重置窗口（`安全` / `注意` / `过载预警`）。
- **7 天通量波形图 & 项目归因榜**：在「会话 / Flux」页可悬停查看近 7 天消耗柱状波形，以及按项目目录名汇总的 Token 排行与缓存命中率对比。
- **插件化 Provider 架构**：核心 `ProviderCollector` Trait 已预留扩展槽位，方便后续接入 Claude Code、Cursor、Gemini CLI 等工具。

### 3. 桌面效率体验 & 跨端同步（Desktop ↔ Android）
- **原生菜单栏 / 系统托盘**：macOS 菜单栏直接显示紧凑摘要（如 `AGY 74% · CDX 94%`），支持置顶（Pin）、最小化收起到托盘、全空白区域自由拖动窗口。
- **超薄可吸附悬浮条（Mini Floating HUD）**：一键呼出透明无边框极细遥测条，可拖到任意屏幕边缘，编码零遮挡。
- **全局快捷键 & 开机自启**：支持 **`⌘⇧M` / `Ctrl+Shift+M`** 全局唤起/隐藏主面板，并内置开机自动启动开关。
- **跨端智能提醒**：低配额跌破阈值（5%–50% 可调）、配额窗口回血、或长任务从 `ACTIVE` 转为完工时触发原生系统通知，并同步推送到预警流。
- **二维码一键配对（LAN / Tailscale）+ 多设备舰队总览**：
  - 桌面端内置轻量 Axum 同步服务（默认端口 `48712`，Bearer Token 恒定时间校验，自动跳过 `198.18.x.x` 代理虚拟网卡网段）。
  - 桌面端直接生成 SVG 配对二维码，Android 端同局域网或 Tailscale 下扫码/粘贴即连，并支持 **多设备舰队总览**（一屏查看所有 Mac / Windows 节点状态）。
  - 提供原生 **Android 桌面小组件** 模板（详见 [docs/ANDROID_WIDGET.md](./docs/ANDROID_WIDGET.md)）。
- **零正文隐私保护盾**：严格遵守 allowlist 元数据原则，仅采集数值指标与项目目录 basename，绝不落盘或同步原始 Prompt、回复正文、代码 Diff 或第三方账号凭据。

---

## 项目结构

```text
AgentMeter/
├── crates/
│   ├── agentmeter-core/    # Rust 核心：ProviderCollector、Antigravity & Codex 采集器、Burn Rate 分析、SQLite 存储、隐私脱敏
│   ├── agentmeter-sync/    # 桌面内嵌 Axum 局域网/Tailscale 同步服务 + Android 同步客户端
│   └── agentmeter-cli/     # 配套 CLI (`agentmeter status --json` / `agentmeter serve`)
├── src-tauri/              # Tauri v2 多端宿主（macOS 菜单栏、Windows 托盘、Mini HUD、全局快捷键、通知、Android 入口）
├── src/                    # React 19 + TypeScript + Tailwind CSS v4 自适应 HUD 前端
├── android-widget/         # Android 原生桌面小组件（AppWidgetProvider + XML 布局）
└── docs/                   # 架构文档与 Android 小组件接入指南
```

---

## 快速开始

### 环境要求

- **Node.js 20+** & `npm`（或 `pnpm`）
- **Rust Toolchain**（`cargo`, `rustc`）
- **macOS**：Xcode Command Line Tools
- **Windows**：MSVC Build Tools & WebView2
- **Android**（如需构建 APK）：Android SDK (API 26+) + NDK + Rust Android Targets：
  ```bash
  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
  ```

### 本地开发（macOS / Windows）

```bash
# 1. 安装前端依赖
npm install

# 2. 启动桌面端（热重载模式）
npm run tauri:dev
```

### 构建生产安装包

```bash
# macOS (.dmg / .app) 或 Windows (.msi / .exe)
npm run tauri:build

# Android APK
npm run android:init
npm run android:build
```

### 运行单元测试与命令行工具

```bash
# 运行 Rust 核心测试
cargo test -p agentmeter-core -p agentmeter-sync

# 前端类型检查
npm run typecheck

# 命令行查看本机实时配额（支持 JSON 输出）
cargo run -p agentmeter-cli -- status --json

# 无头模式运行局域网/Tailscale 同步节点
cargo run -p agentmeter-cli -- serve --port 48712
```

---

## 开源协议

基于 [MIT License](./LICENSE) 开源。
