export type ProviderId =
  | "antigravity"
  | "codex"
  | "claude_code"
  | "cursor"
  | "gemini_cli"
  | { custom: string };

export type HealthStatus =
  | "healthy"
  | "degraded"
  | "offline"
  | "not_installed"
  | "disabled";

export type BurnStatus = "idle" | "safe" | "caution" | "overburn";

export interface BurnForecast {
  burn_rate_pct_per_hour: number;
  eta_to_empty_minutes?: number | null;
  survives_reset: boolean;
  status: BurnStatus;
}

export interface QuotaWindow {
  id: string;
  label: string;
  model_group?: string | null;
  used_percent: number;
  remaining_percent: number;
  window_minutes?: number | null;
  resets_at?: string | null;
  reset_label?: string | null;
  used_units?: number | null;
  limit_units?: number | null;
  unit_name?: string | null;
}

export interface TokenMetrics {
  input_tokens: number;
  cached_input_tokens: number;
  output_tokens: number;
  reasoning_tokens: number;
  total_tokens: number;
  cache_hit_rate_percent: number;
  estimated_cost_usd: number;
}

export interface SessionSummary {
  id: string;
  provider: ProviderId;
  project_name: string;
  model?: string | null;
  started_at: string;
  updated_at: string;
  turn_count: number;
  tool_call_count: number;
  tokens: TokenMetrics;
  is_active: boolean;
}

export interface DailyUsagePoint {
  date: string;
  label: string;
  total_tokens: number;
  cached_tokens: number;
  estimated_cost_usd: number;
  session_count: number;
}

export interface ProjectAttribution {
  project_name: string;
  total_tokens: number;
  cached_input_tokens: number;
  cache_hit_rate_percent: number;
  estimated_cost_usd: number;
  session_count: number;
  providers: ProviderId[];
}

export type AlertKind = "low_quota" | "quota_refilled" | "task_completed";

export interface AlertEvent {
  id: string;
  kind: AlertKind;
  provider: ProviderId;
  title: string;
  message: string;
  created_at: string;
}

export interface DataHealth {
  status: HealthStatus;
  source_kind: string;
  source_location?: string | null;
  last_synced_at?: string | null;
  indexed_sessions: number;
  latency_ms?: number | null;
  message: string;
}

export interface ProviderSnapshot {
  provider: ProviderId;
  display_name: string;
  short_label: string;
  enabled: boolean;
  plan_tier?: string | null;
  account_hint?: string | null;
  primary_remaining_percent?: number | null;
  burn_forecast?: BurnForecast | null;
  quotas: QuotaWindow[];
  today_tokens: TokenMetrics;
  active_session_count: number;
  recent_sessions: SessionSummary[];
  health: DataHealth;
}

export interface DeviceNodeInfo {
  node_id: string;
  hostname: string;
  platform: string;
  app_version: string;
}

export interface DashboardSnapshot {
  generated_at: string;
  node: DeviceNodeInfo;
  is_demo_mode: boolean;
  providers: ProviderSnapshot[];
  recent_sessions: SessionSummary[];
  daily_trend: DailyUsagePoint[];
  project_breakdown: ProjectAttribution[];
  alerts: AlertEvent[];
  total_today_tokens: TokenMetrics;
  tray_summary_text: string;
}

export interface ProviderSettings {
  antigravity_enabled: boolean;
  codex_enabled: boolean;
  claude_code_enabled: boolean;
  cursor_enabled: boolean;
  gemini_cli_enabled: boolean;
  antigravity_cli_path?: string | null;
  antigravity_data_dir?: string | null;
  codex_data_dir?: string | null;
  poll_interval_secs: number;
  demo_mode_fallback: boolean;
  low_quota_threshold_percent: number;
  alerts_enabled: boolean;
  autostart_enabled: boolean;
}

export interface RuntimeInfo {
  platform: string;
  is_mobile: boolean;
  app_version: string;
  hostname: string;
  node_id: string;
  global_shortcut: string;
}

export interface PairingInfo {
  version: number;
  node_id: string;
  hostname: string;
  platform: string;
  endpoint_url: string;
  bind_address: string;
  token: string;
  transport: "lan_direct" | "tailscale" | "relay" | "cloud_direct";
  server_running: boolean;
}

export interface PairedNode {
  id: string;
  label: string;
  endpoint_url: string;
  token: string;
  transport: string;
  last_seen_at?: string | null;
}

export interface PairNodeInput {
  label?: string;
  endpoint_url: string;
  token: string;
  transport?: string;
}

export interface FleetNodeSummary {
  node_id: string;
  label: string;
  platform: string;
  is_local: boolean;
  online: boolean;
  tray_summary: string;
  active_sessions: number;
  today_tokens: number;
  estimated_cost_usd: number;
  error?: string | null;
}

export interface FleetOverview {
  total_nodes: number;
  online_nodes: number;
  total_active_sessions: number;
  total_today_tokens: number;
  total_estimated_cost_usd: number;
  nodes: FleetNodeSummary[];
}

export type ActiveTab = "pulse" | "sessions" | "health" | "sync";
export type HudTheme = "aether" | "apex" | "monolith";
