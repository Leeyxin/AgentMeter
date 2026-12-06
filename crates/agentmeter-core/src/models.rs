use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Supported AI coding agent providers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderId {
    Antigravity,
    Codex,
    ClaudeCode,
    Cursor,
    GeminiCli,
    Custom(String),
}

impl ProviderId {
    pub fn display_name(&self) -> &str {
        match self {
            ProviderId::Antigravity => "Antigravity (反重力)",
            ProviderId::Codex => "OpenAI Codex",
            ProviderId::ClaudeCode => "Claude Code",
            ProviderId::Cursor => "Cursor",
            ProviderId::GeminiCli => "Gemini CLI",
            ProviderId::Custom(name) => name.as_str(),
        }
    }

    pub fn short_label(&self) -> &str {
        match self {
            ProviderId::Antigravity => "AGY",
            ProviderId::Codex => "CDX",
            ProviderId::ClaudeCode => "CLD",
            ProviderId::Cursor => "CUR",
            ProviderId::GeminiCli => "GEM",
            ProviderId::Custom(name) => name.as_str(),
        }
    }
}

/// Overall operational health of a provider's local/remote telemetry source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Offline,
    NotInstalled,
    Disabled,
}

/// Burn-rate safety status relative to the upcoming quota reset window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BurnStatus {
    Idle,
    Safe,
    Caution,
    Overburn,
}

/// Quota exhaustion forecast derived from rolling consumption slope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BurnForecast {
    /// Estimated quota percentage points burned per hour.
    pub burn_rate_pct_per_hour: f64,
    /// Estimated minutes until remaining quota reaches 0%, if burning.
    pub eta_to_empty_minutes: Option<u64>,
    /// True if ETA to empty exceeds the next reset timestamp (or burn rate is ~0).
    pub survives_reset: bool,
    pub status: BurnStatus,
}

/// A single rolling quota bucket.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaWindow {
    pub id: String,
    pub label: String,
    pub model_group: Option<String>,
    pub used_percent: f64,
    pub remaining_percent: f64,
    pub window_minutes: Option<u64>,
    pub resets_at: Option<DateTime<Utc>>,
    pub reset_label: Option<String>,
    pub used_units: Option<f64>,
    pub limit_units: Option<f64>,
    pub unit_name: Option<String>,
}

impl QuotaWindow {
    pub fn from_used_percent(
        id: impl Into<String>,
        label: impl Into<String>,
        used_percent: f64,
    ) -> Self {
        let clamped = used_percent.clamp(0.0, 100.0);
        Self {
            id: id.into(),
            label: label.into(),
            model_group: None,
            used_percent: clamped,
            remaining_percent: (100.0 - clamped).clamp(0.0, 100.0),
            window_minutes: None,
            resets_at: None,
            reset_label: None,
            used_units: None,
            limit_units: None,
            unit_name: None,
        }
    }
}

/// Aggregated token & cache usage metrics (allowlisted numeric metadata only).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenMetrics {
    pub input_tokens: u64,
    pub cached_input_tokens: u64,
    pub output_tokens: u64,
    pub reasoning_tokens: u64,
    pub total_tokens: u64,
    pub cache_hit_rate_percent: f64,
    pub estimated_cost_usd: f64,
}

impl TokenMetrics {
    pub fn recompute_derived(&mut self) {
        if self.total_tokens == 0 {
            self.total_tokens = self.input_tokens + self.output_tokens;
        }
        self.cache_hit_rate_percent = if self.input_tokens > 0 {
            ((self.cached_input_tokens as f64 / self.input_tokens as f64) * 100.0)
                .clamp(0.0, 100.0)
        } else {
            0.0
        };
    }

    pub fn add_assign(&mut self, other: &TokenMetrics) {
        self.input_tokens += other.input_tokens;
        self.cached_input_tokens += other.cached_input_tokens;
        self.output_tokens += other.output_tokens;
        self.reasoning_tokens += other.reasoning_tokens;
        self.total_tokens += other.total_tokens;
        self.estimated_cost_usd += other.estimated_cost_usd;
        self.recompute_derived();
    }
}

/// Allowlisted session metadata summary (strictly no prompt/reply content).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub provider: ProviderId,
    pub project_name: String,
    pub model: Option<String>,
    pub started_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub turn_count: u32,
    pub tool_call_count: u32,
    pub tokens: TokenMetrics,
    pub is_active: bool,
}

/// Daily usage point for the 7-day flux trend chart.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyUsagePoint {
    /// YYYY-MM-DD (UTC)
    pub date: String,
    pub label: String,
    pub total_tokens: u64,
    pub cached_tokens: u64,
    pub estimated_cost_usd: f64,
    pub session_count: u32,
}

/// Project-level usage attribution leaderboard entry (basename only).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectAttribution {
    pub project_name: String,
    pub total_tokens: u64,
    pub cached_input_tokens: u64,
    pub cache_hit_rate_percent: f64,
    pub estimated_cost_usd: f64,
    pub session_count: u32,
    pub providers: Vec<ProviderId>,
}

/// Cross-device smart alert category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertKind {
    LowQuota,
    QuotaRefilled,
    TaskCompleted,
}

/// Alert event synced between Desktop and Android clients.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertEvent {
    pub id: String,
    pub kind: AlertKind,
    pub provider: ProviderId,
    pub title: String,
    pub message: String,
    pub created_at: DateTime<Utc>,
}

/// Diagnostic details for a provider's local/remote data source.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataHealth {
    pub status: HealthStatus,
    pub source_kind: String,
    pub source_location: Option<String>,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub indexed_sessions: u32,
    pub latency_ms: Option<u64>,
    pub message: String,
}

/// Point-in-time snapshot for a single provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderSnapshot {
    pub provider: ProviderId,
    pub display_name: String,
    pub short_label: String,
    pub enabled: bool,
    pub plan_tier: Option<String>,
    pub account_hint: Option<String>,
    pub primary_remaining_percent: Option<f64>,
    #[serde(default)]
    pub burn_forecast: Option<BurnForecast>,
    pub quotas: Vec<QuotaWindow>,
    pub today_tokens: TokenMetrics,
    pub active_session_count: u32,
    pub recent_sessions: Vec<SessionSummary>,
    pub health: DataHealth,
}

/// Metadata identifying the desktop or mobile node producing/consuming snapshots.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceNodeInfo {
    pub node_id: String,
    pub hostname: String,
    pub platform: String,
    pub app_version: String,
}

/// Complete pulse snapshot surfaced to Tray Popover, Mini HUD, Mobile App, CLI, and Sync API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSnapshot {
    pub generated_at: DateTime<Utc>,
    pub node: DeviceNodeInfo,
    pub is_demo_mode: bool,
    pub providers: Vec<ProviderSnapshot>,
    pub recent_sessions: Vec<SessionSummary>,
    #[serde(default)]
    pub daily_trend: Vec<DailyUsagePoint>,
    #[serde(default)]
    pub project_breakdown: Vec<ProjectAttribution>,
    #[serde(default)]
    pub alerts: Vec<AlertEvent>,
    pub total_today_tokens: TokenMetrics,
    pub tray_summary_text: String,
}

fn default_low_quota_threshold() -> f64 {
    20.0
}

fn default_true() -> bool {
    true
}

/// Configurable user preferences for providers, alerts, & desktop runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderSettings {
    pub antigravity_enabled: bool,
    pub codex_enabled: bool,
    pub claude_code_enabled: bool,
    pub cursor_enabled: bool,
    pub gemini_cli_enabled: bool,
    pub antigravity_cli_path: Option<String>,
    pub antigravity_data_dir: Option<String>,
    pub codex_data_dir: Option<String>,
    pub poll_interval_secs: u64,
    pub demo_mode_fallback: bool,
    #[serde(default = "default_low_quota_threshold")]
    pub low_quota_threshold_percent: f64,
    #[serde(default = "default_true")]
    pub alerts_enabled: bool,
    #[serde(default)]
    pub autostart_enabled: bool,
}

impl Default for ProviderSettings {
    fn default() -> Self {
        Self {
            antigravity_enabled: true,
            codex_enabled: true,
            claude_code_enabled: false,
            cursor_enabled: false,
            gemini_cli_enabled: false,
            antigravity_cli_path: None,
            antigravity_data_dir: None,
            codex_data_dir: None,
            poll_interval_secs: 30,
            demo_mode_fallback: true,
            low_quota_threshold_percent: 20.0,
            alerts_enabled: true,
            autostart_enabled: false,
        }
    }
}
