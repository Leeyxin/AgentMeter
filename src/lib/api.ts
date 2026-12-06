import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  DashboardSnapshot,
  FleetOverview,
  PairedNode,
  PairingInfo,
  PairNodeInput,
  ProviderSettings,
  RuntimeInfo,
} from "@/types/agentmeter";

function isTauriEnv(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const BROWSER_MOCK_RUNTIME: RuntimeInfo = {
  platform: "web-preview",
  is_mobile: false,
  app_version: "0.1.1",
  hostname: "AgentMeter-Preview",
  node_id: "preview-node",
  global_shortcut: "⌘⇧M",
};

const BROWSER_MOCK_SETTINGS: ProviderSettings = {
  antigravity_enabled: true,
  codex_enabled: true,
  claude_code_enabled: false,
  cursor_enabled: false,
  gemini_cli_enabled: false,
  poll_interval_secs: 30,
  demo_mode_fallback: true,
  low_quota_threshold_percent: 20,
  alerts_enabled: true,
  autostart_enabled: false,
};

function buildBrowserPreviewSnapshot(): DashboardSnapshot {
  const now = new Date().toISOString();
  const in2h = new Date(Date.now() + 140 * 60_000).toISOString();
  const in3d = new Date(Date.now() + 74 * 3_600_000).toISOString();

  return {
    generated_at: now,
    node: {
      node_id: "preview-node",
      hostname: "Mac-mini",
      platform: "macos",
      app_version: "0.1.1",
    },
    is_demo_mode: true,
    tray_summary_text: "AGY 76% · CDX 64%",
    total_today_tokens: {
      input_tokens: 797_000,
      cached_input_tokens: 664_000,
      output_tokens: 53_100,
      reasoning_tokens: 17_600,
      total_tokens: 850_100,
      cache_hit_rate_percent: 83.3,
      estimated_cost_usd: 0.95,
    },
    daily_trend: [
      { date: "2026-11-30", label: "11/30", total_tokens: 240_000, cached_tokens: 180_000, estimated_cost_usd: 0.31, session_count: 2 },
      { date: "2026-12-01", label: "12/01", total_tokens: 510_000, cached_tokens: 410_000, estimated_cost_usd: 0.64, session_count: 4 },
      { date: "2026-12-02", label: "12/02", total_tokens: 380_000, cached_tokens: 300_000, estimated_cost_usd: 0.45, session_count: 3 },
      { date: "2026-12-03", label: "12/03", total_tokens: 790_000, cached_tokens: 670_000, estimated_cost_usd: 0.88, session_count: 5 },
      { date: "2026-12-04", label: "12/04", total_tokens: 620_000, cached_tokens: 520_000, estimated_cost_usd: 0.72, session_count: 4 },
      { date: "2026-12-05", label: "12/05", total_tokens: 940_000, cached_tokens: 810_000, estimated_cost_usd: 1.04, session_count: 6 },
      { date: "2026-12-06", label: "12/06", total_tokens: 850_100, cached_tokens: 664_000, estimated_cost_usd: 0.95, session_count: 2 },
    ],
    project_breakdown: [
      {
        project_name: "AgentMeter",
        total_tokens: 516_200,
        cached_input_tokens: 396_000,
        cache_hit_rate_percent: 82.2,
        estimated_cost_usd: 0.57,
        session_count: 1,
        providers: ["antigravity"],
      },
      {
        project_name: "agentmeter-core",
        total_tokens: 333_900,
        cached_input_tokens: 268_000,
        cache_hit_rate_percent: 85.1,
        estimated_cost_usd: 0.38,
        session_count: 1,
        providers: ["codex"],
      },
    ],
    alerts: [],
    providers: [
      {
        provider: "antigravity",
        display_name: "Antigravity (反重力)",
        short_label: "AGY",
        enabled: true,
        plan_tier: "Antigravity 2.0",
        primary_remaining_percent: 76,
        burn_forecast: {
          burn_rate_pct_per_hour: 8.4,
          eta_to_empty_minutes: 540,
          survives_reset: true,
          status: "safe",
        },
        active_session_count: 1,
        quotas: [
          {
            id: "agy_pro_5h",
            label: "Gemini Pro (5h)",
            model_group: "Gemini Pro / High",
            used_percent: 24,
            remaining_percent: 76,
            window_minutes: 300,
            resets_at: in2h,
            reset_label: "in 2h 20m",
          },
        ],
        today_tokens: {
          input_tokens: 482_000,
          cached_input_tokens: 396_000,
          output_tokens: 34_200,
          reasoning_tokens: 11_400,
          total_tokens: 516_200,
          cache_hit_rate_percent: 82.2,
          estimated_cost_usd: 0.57,
        },
        recent_sessions: [],
        health: {
          status: "healthy",
          source_kind: "desktop_brain_index",
          source_location: "~/.gemini/antigravity/brain",
          last_synced_at: now,
          indexed_sessions: 18,
          latency_ms: 14,
          message: "Preview mode",
        },
      },
      {
        provider: "codex",
        display_name: "OpenAI Codex",
        short_label: "CDX",
        enabled: true,
        plan_tier: "ChatGPT Pro",
        primary_remaining_percent: 64,
        burn_forecast: {
          burn_rate_pct_per_hour: 14.5,
          eta_to_empty_minutes: 265,
          survives_reset: true,
          status: "safe",
        },
        active_session_count: 1,
        quotas: [
          {
            id: "codex_primary",
            label: "5h Window",
            used_percent: 36,
            remaining_percent: 64,
            window_minutes: 300,
            resets_at: in2h,
            reset_label: "in 1h 55m",
          },
          {
            id: "codex_secondary",
            label: "7d Window",
            used_percent: 44,
            remaining_percent: 56,
            window_minutes: 10080,
            resets_at: in3d,
            reset_label: "in 3d 2h",
          },
        ],
        today_tokens: {
          input_tokens: 315_000,
          cached_input_tokens: 268_000,
          output_tokens: 18_900,
          reasoning_tokens: 6_200,
          total_tokens: 333_900,
          cache_hit_rate_percent: 85.1,
          estimated_cost_usd: 0.38,
        },
        recent_sessions: [],
        health: {
          status: "healthy",
          source_kind: "local_jsonl",
          source_location: "~/.codex/sessions",
          last_synced_at: now,
          indexed_sessions: 24,
          latency_ms: 9,
          message: "Preview mode",
        },
      },
    ],
    recent_sessions: [
      {
        id: "agy-preview-1",
        provider: "antigravity",
        project_name: "AgentMeter",
        model: "Antigravity 2.0",
        started_at: now,
        updated_at: now,
        turn_count: 42,
        tool_call_count: 86,
        is_active: true,
        tokens: {
          input_tokens: 482_000,
          cached_input_tokens: 396_000,
          output_tokens: 34_200,
          reasoning_tokens: 11_400,
          total_tokens: 516_200,
          cache_hit_rate_percent: 82.2,
          estimated_cost_usd: 0.57,
        },
      },
      {
        id: "cdx-preview-1",
        provider: "codex",
        project_name: "agentmeter-core",
        model: "gpt-5-codex",
        started_at: now,
        updated_at: now,
        turn_count: 19,
        tool_call_count: 34,
        is_active: true,
        tokens: {
          input_tokens: 315_000,
          cached_input_tokens: 268_000,
          output_tokens: 18_900,
          reasoning_tokens: 6_200,
          total_tokens: 333_900,
          cache_hit_rate_percent: 85.1,
          estimated_cost_usd: 0.38,
        },
      },
    ],
  };
}

export const api = {
  async getRuntimeInfo(): Promise<RuntimeInfo> {
    if (!isTauriEnv()) return BROWSER_MOCK_RUNTIME;
    return invoke<RuntimeInfo>("get_runtime_info");
  },

  async getDashboardSnapshot(): Promise<DashboardSnapshot> {
    if (!isTauriEnv()) return buildBrowserPreviewSnapshot();
    return invoke<DashboardSnapshot>("get_dashboard_snapshot");
  },

  async refreshSnapshot(): Promise<DashboardSnapshot> {
    if (!isTauriEnv()) return buildBrowserPreviewSnapshot();
    return invoke<DashboardSnapshot>("refresh_snapshot");
  },

  async getSettings(): Promise<ProviderSettings> {
    if (!isTauriEnv()) return BROWSER_MOCK_SETTINGS;
    return invoke<ProviderSettings>("get_settings");
  },

  async updateSettings(settings: ProviderSettings): Promise<DashboardSnapshot> {
    if (!isTauriEnv()) return buildBrowserPreviewSnapshot();
    return invoke<DashboardSnapshot>("update_settings", { settings });
  },

  async getPairingInfo(): Promise<PairingInfo> {
    if (!isTauriEnv()) {
      return {
        version: 1,
        node_id: "preview-node",
        hostname: "Mac-mini",
        platform: "macos",
        endpoint_url: "http://192.168.1.100:48712",
        bind_address: "0.0.0.0:48712",
        token: "am_demo_preview_token_not_real",
        transport: "lan_direct",
        server_running: true,
      };
    }
    return invoke<PairingInfo>("get_pairing_info");
  },

  async rotatePairingToken(): Promise<PairingInfo> {
    if (!isTauriEnv()) return this.getPairingInfo();
    return invoke<PairingInfo>("rotate_pairing_token");
  },

  async listPairedNodes(): Promise<PairedNode[]> {
    if (!isTauriEnv()) return [];
    return invoke<PairedNode[]>("list_paired_nodes");
  },

  async pairRemoteNode(input: PairNodeInput): Promise<PairedNode> {
    if (!isTauriEnv()) {
      throw new Error("Remote pairing requires Tauri runtime");
    }
    return invoke<PairedNode>("pair_remote_node", { input });
  },

  async removePairedNode(nodeId: string): Promise<void> {
    if (!isTauriEnv()) return;
    return invoke<void>("remove_paired_node", { nodeId });
  },

  async fetchRemoteSnapshot(nodeId: string): Promise<DashboardSnapshot> {
    if (!isTauriEnv()) return buildBrowserPreviewSnapshot();
    return invoke<DashboardSnapshot>("fetch_remote_snapshot", { nodeId });
  },

  async fetchFleetOverview(): Promise<FleetOverview> {
    if (!isTauriEnv()) {
      return {
        total_nodes: 1,
        online_nodes: 1,
        total_active_sessions: 2,
        total_today_tokens: 850_100,
        total_estimated_cost_usd: 0.95,
        nodes: [
          {
            node_id: "local",
            label: "Mac-mini",
            platform: "macos",
            is_local: true,
            online: true,
            tray_summary: "AGY 76% · CDX 64%",
            active_sessions: 2,
            today_tokens: 850_100,
            estimated_cost_usd: 0.95,
          },
        ],
      };
    }
    return invoke<FleetOverview>("fetch_fleet_overview");
  },

  async sendTestAlert(): Promise<DashboardSnapshot> {
    if (!isTauriEnv()) return buildBrowserPreviewSnapshot();
    return invoke<DashboardSnapshot>("send_test_alert");
  },

  async clearAlerts(): Promise<DashboardSnapshot> {
    if (!isTauriEnv()) return buildBrowserPreviewSnapshot();
    return invoke<DashboardSnapshot>("clear_alerts");
  },

  async setWindowPinned(pinned: boolean): Promise<boolean> {
    if (!isTauriEnv()) return pinned;
    return invoke<boolean>("set_window_pinned", { pinned });
  },

  async toggleMiniHud(): Promise<boolean> {
    if (!isTauriEnv()) return false;
    return invoke<boolean>("toggle_mini_hud");
  },

  async showMainHud(): Promise<void> {
    if (!isTauriEnv()) return;
    return invoke<void>("show_main_hud");
  },

  async hideMainHud(): Promise<void> {
    if (!isTauriEnv()) return;
    return invoke<void>("hide_main_hud");
  },

  async startWindowDragging(): Promise<void> {
    if (!isTauriEnv()) return;
    try {
      await getCurrentWindow().startDragging();
    } catch {
      // Ignore drag rejection outside desktop window
    }
  },
};
