# AgentMeter

<p align="center">
  <strong>Cross-Platform (macOS / Windows / Android) AI Coding Agent Telemetry HUD & Quota Companion</strong><br />
  First-class support for <b>Antigravity</b> & <b>OpenAI Codex</b> · Local-First Privacy · Zero-Deploy LAN / Tailscale QR Sync
</p>

<p align="center">
  <a href="./README.md">中文文档</a> ·
  <a href="./docs/ARCHITECTURE.md">Architecture</a> ·
  <a href="./docs/ANDROID_WIDGET.md">Android Home Widget</a>
</p>

---

## Highlights

- **Original Aether Telemetry HUD**: 180° Aerospace Horizon Arc Gauge, live ECG pulse waveform, 24-cell illuminated LED segmented fuel bars, full-surface window dragging, and 3 built-in HUD skins (*Aether Cyan*, *Apex Red*, *Monolith Dot*) with instant **EN / 中文** switching.
- **Native Antigravity & OpenAI Codex Collectors**:
  - **Antigravity**: Detects Antigravity 2.0 desktop & `~/.gemini/antigravity/brain` telemetry metadata, plus optional `agy` CLI (`agy -p "/usage"`) multi-model quota pools.
  - **OpenAI Codex**: Parses `~/.codex/sessions/**/*.jsonl` for 5h/7d `rate_limits`, **Prompt Cache Hit Rate %**, token flux, and API-equivalent cost.
- **Burn Rate & ETA Forecasting**: Computes hourly burn slope from SQLite snapshot history to warn whether remaining headroom survives the next reset window (`SAFE` / `CAUTION` / `OVERBURN`).
- **7-Day Flux Waveform & Project Attribution**: Interactive 7-day bar waveform and per-project token/cache leaderboard.
- **Desktop Power Features**: Native Menu Bar / System Tray summary, transparent draggable **Mini Floating HUD Bar**, global shortcut (**`⌘⇧M` / `Ctrl+Shift+M`**), Launch at Login, and native OS alerts (Low Quota, Refill, Task Completed).
- **Zero-Deploy Desktop ↔ Android Sync**: Embedded Axum LAN/Tailscale sync server (`:48712`, Bearer token auth), scannable SVG QR pairing code, Multi-Device Fleet Radar, and native Android Home Screen Widget templates.
- **Zero-Content Privacy Shield**: Allowlisted numeric metrics and workspace basenames only — raw prompts, replies, diffs, and provider credentials are never persisted or synced.

## Quick Start

```bash
npm install
npm run tauri:dev
```

For Android builds, CLI commands, and full architecture details, see [docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md) and [docs/ANDROID_WIDGET.md](./docs/ANDROID_WIDGET.md).

## License

[MIT](./LICENSE)
