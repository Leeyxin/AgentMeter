# AgentMeter Architecture

AgentMeter is a local-first, cross-platform (**macOS, Windows, Android**) AI coding agent observability & quota companion benchmarked against `codex-pulse`, with first-class support for **Antigravity (反重力)** and **OpenAI Codex**, plus a pluggable provider architecture.

## Why Tauri v2 (Rust + React/TypeScript)?

| Dimension | Tauri v2 (Chosen) | Flutter | KMP + Compose |
| --- | --- | --- | --- |
| **macOS + Windows + Android** | Single codebase (`#[cfg(desktop)]` / `#[cfg(mobile)]`) | Single codebase | Single codebase |
| **Native Menu Bar / Tray** | First-party Tauri v2 `tray-icon` + dynamic title/popover | Community plugins (`tray_manager`) | Community / JVM overhead |
| **Local Collector & Sync Server** | Rust (`agentmeter-core` + `axum` + `rusqlite`) compiled directly in — matches `codex-pulse` Go Helper performance with zero IPC daemon friction | Requires Dart FFI or external daemon | JVM/Kotlin Native split |
| **Data Visualization Velocity** | React 19 + Tailwind CSS + SVG Quota Rings | Custom Canvas/Widgets | Compose Canvas |

## Workspace Layout

```text
AgentMeter/
├── crates/
│   ├── agentmeter-core/   # Shared Rust core: ProviderCollector trait, Antigravity & Codex collectors, SQLite store, privacy sanitizer, pricing engine
│   ├── agentmeter-sync/   # Embedded Axum LAN/Tailscale sync server (desktop) + Reqwest sync client (Android) + Relay/CloudDirect protocol types
│   └── agentmeter-cli/    # Standalone CLI (`agentmeter status --json`, `agentmeter serve`)
├── src-tauri/             # Tauri v2 multi-platform host (macOS menu bar, Windows system tray, Android mobile entry point)
└── src/                   # Adaptive React 19 + TypeScript UI (Desktop tray popover + Android bottom-tab mobile app)
```

## Provider Collectors

### 1. Antigravity (反重力) — `crates/agentmeter-core/src/providers/antigravity.rs`
- **Multi-Model Quota Pools**: Runs the sanctioned local `agy` CLI (`ANTIGRAVITY_CLI_PATH` or `~/.gemini/antigravity/bin/agy`, invoking `agy -p "/usage"`) to extract model-tier pools (e.g., Gemini Pro 5h, Gemini Flash 5h, Weekly cap) and reset countdowns.
- **Brain Metadata Indexer**: Reads allowlisted metadata only (`created_at`, `type`, `tool_calls` counts, structured token usage if present) from `~/.gemini/antigravity/brain/<conversation-id>/.system_generated/logs/transcript.jsonl`.

### 2. OpenAI Codex — `crates/agentmeter-core/src/providers/codex.rs`
- **Rollout JSONL Parser**: Scans `~/.codex/sessions/**/*.jsonl` (or `$CODEX_HOME/sessions`) sorted by newest modification time.
- Extracts `token_count` events (`input_tokens`, `cached_input_tokens`, `output_tokens`, `reasoning_output_tokens`), computes **Prompt Cache Hit Rate %**, API-equivalent cost, and reads live `rate_limits.primary` (5h) & `rate_limits.secondary` (7d) windows + `plan_type`.

### 3. Pluggable Providers — `crates/agentmeter-core/src/providers/stub.rs`
- Pre-wired `ProviderCollector` slots for **Claude Code** (`~/.claude`), **Cursor** (`~/.cursor`), and **Gemini CLI** (`~/.gemini`).

## Desktop ↔ Android Synchronization

1. **Zero-Deploy LAN / Tailscale Pairing (Default)**:
   - On macOS & Windows, AgentMeter runs an embedded Axum HTTP server (`0.0.0.0:48712`) protected by a high-entropy Bearer pairing token (`am_...`).
   - `GET /api/v1/health` returns minimal device identity (`node_id`, `hostname`, `platform`) with zero usage data.
   - `GET /api/v1/snapshot`, `/api/v1/providers`, `/api/v1/sessions` require `Authorization: Bearer <token>` (constant-time comparison).
   - On Android, paste the Pairing JSON (or enter LAN/Tailscale URL + Token) to monitor multiple desktops seamlessly.
2. **Future Relay & Cloud-Direct Hooks**:
   - `SyncTransportMode` already models `LanDirect`, `Tailscale`, `Relay`, and `CloudDirect` so an optional lightweight relay server or direct OAuth cloud pollers drop in without changing UI or storage schemas.

## Privacy Guardrails

Inspired directly by `codex-pulse`:
- **Allowlist-only telemetry**: Never persists raw user prompts, assistant replies, thinking chains, or source diffs.
- **Path redaction**: Project attribution keeps only the workspace basename; diagnostic paths redact `$HOME` to `~`.
- **No provider credentials persisted**: AgentMeter never writes provider cookies/OAuth secrets into SQLite.
