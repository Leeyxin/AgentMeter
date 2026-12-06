use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::Instant;

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use serde_json::Value;
use walkdir::WalkDir;

use crate::models::{
    DataHealth, HealthStatus, ProviderId, ProviderSettings, ProviderSnapshot, QuotaWindow,
    SessionSummary, TokenMetrics,
};
use crate::pricing::estimate_cost_usd;
use crate::privacy::{redact_home_path, sanitize_project_name};
use crate::providers::ProviderCollector;

/// Collects OpenAI Codex telemetry from local rollout JSONL logs (`~/.codex/sessions/**/*.jsonl`).
/// Reads only allowlisted numeric metadata (`token_count`, `cached_input_tokens`, `rate_limits`,
/// `model`, `cwd` basename) and never persists prompt/response content.
pub struct CodexCollector;

impl CodexCollector {
    pub fn new() -> Self {
        Self
    }

    fn resolve_codex_dir(settings: &ProviderSettings) -> Option<PathBuf> {
        if let Some(custom) = &settings.codex_data_dir {
            if !custom.trim().is_empty() {
                return Some(PathBuf::from(custom));
            }
        }
        if let Ok(env_dir) = std::env::var("CODEX_HOME") {
            if !env_dir.trim().is_empty() {
                return Some(PathBuf::from(env_dir));
            }
        }
        dirs::home_dir().map(|h| h.join(".codex"))
    }

    fn parse_rollout_file(path: &Path) -> Option<ParsedCodexSession> {
        let file = File::open(path).ok()?;
        let reader = BufReader::new(file);

        let mut started_at: Option<DateTime<Utc>> = None;
        let mut updated_at: Option<DateTime<Utc>> = None;
        let mut model: Option<String> = None;
        let mut cwd: Option<String> = None;
        let mut tokens = TokenMetrics::default();
        let mut turn_count: u32 = 0;
        let mut tool_call_count: u32 = 0;
        let mut latest_rate_limits: Option<CodexRateLimits> = None;

        for line in reader.lines().map_while(Result::ok) {
            if line.trim().is_empty() {
                continue;
            }
            let Ok(v) = serde_json::from_str::<Value>(&line) else {
                continue;
            };

            if let Some(ts_str) = v.get("timestamp").and_then(Value::as_str) {
                if let Ok(ts) = DateTime::parse_from_rfc3339(ts_str) {
                    let utc = ts.with_timezone(&Utc);
                    started_at = Some(started_at.map_or(utc, |cur| cur.min(utc)));
                    updated_at = Some(updated_at.map_or(utc, |cur| cur.max(utc)));
                }
            }

            let entry_type = v.get("type").and_then(Value::as_str).unwrap_or("");
            let payload = v.get("payload");

            if entry_type == "session_meta" {
                if let Some(p) = payload {
                    if let Some(dir) = p.get("cwd").and_then(Value::as_str) {
                        cwd = Some(dir.to_string());
                    }
                    if let Some(m) = p.get("model").and_then(Value::as_str) {
                        model = Some(m.to_string());
                    }
                }
            } else if entry_type == "turn_context" {
                turn_count += 1;
                if let Some(p) = payload {
                    if let Some(dir) = p.get("cwd").and_then(Value::as_str) {
                        cwd = Some(dir.to_string());
                    }
                    if let Some(m) = p.get("model").and_then(Value::as_str) {
                        model = Some(m.to_string());
                    }
                }
            } else if entry_type == "response_item" {
                if let Some(item_type) = payload.and_then(|p| p.get("type")).and_then(Value::as_str)
                {
                    if item_type == "function_call" || item_type == "custom_tool_call" {
                        tool_call_count += 1;
                    }
                }
            } else if entry_type == "event_msg" {
                if let Some(p) = payload {
                    let ptype = p.get("type").and_then(Value::as_str).unwrap_or("");
                    if ptype == "token_count" {
                        if let Some(total) = p
                            .get("info")
                            .and_then(|i| i.get("total_token_usage"))
                        {
                            tokens.input_tokens = total
                                .get("input_tokens")
                                .and_then(Value::as_u64)
                                .unwrap_or(tokens.input_tokens);
                            tokens.cached_input_tokens = total
                                .get("cached_input_tokens")
                                .and_then(Value::as_u64)
                                .unwrap_or(tokens.cached_input_tokens);
                            tokens.output_tokens = total
                                .get("output_tokens")
                                .and_then(Value::as_u64)
                                .unwrap_or(tokens.output_tokens);
                            tokens.reasoning_tokens = total
                                .get("reasoning_output_tokens")
                                .and_then(Value::as_u64)
                                .unwrap_or(tokens.reasoning_tokens);
                            tokens.total_tokens = total
                                .get("total_tokens")
                                .and_then(Value::as_u64)
                                .unwrap_or(tokens.total_tokens);
                        }

                        if let Some(rl) = p.get("rate_limits").filter(|r| !r.is_null()) {
                            latest_rate_limits = parse_rate_limits(rl);
                        }
                    }
                }
            }
        }

        let now = Utc::now();
        let updated = updated_at.unwrap_or(now);
        let started = started_at.unwrap_or(updated);
        tokens.recompute_derived();
        tokens.estimated_cost_usd = estimate_cost_usd(model.as_deref(), &tokens);

        let file_stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("codex-session")
            .to_string();

        let is_active = now.signed_duration_since(updated) <= Duration::minutes(15);

        Some(ParsedCodexSession {
            summary: SessionSummary {
                id: file_stem,
                provider: ProviderId::Codex,
                project_name: sanitize_project_name(cwd.as_deref()),
                model,
                started_at: started,
                updated_at: updated,
                turn_count: turn_count.max(1),
                tool_call_count,
                tokens,
                is_active,
            },
            rate_limits: latest_rate_limits,
        })
    }
}

impl Default for CodexCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
struct CodexRateLimits {
    plan_type: Option<String>,
    windows: Vec<QuotaWindow>,
}

struct ParsedCodexSession {
    summary: SessionSummary,
    rate_limits: Option<CodexRateLimits>,
}

fn parse_rate_limits(rl: &Value) -> Option<CodexRateLimits> {
    let plan_type = rl
        .get("plan_type")
        .and_then(Value::as_str)
        .map(|s| s.to_string());
    let mut windows = Vec::new();

    for (key, default_label) in [
        ("primary", "5h Rolling Window"),
        ("secondary", "7d Weekly Window"),
    ] {
        if let Some(bucket) = rl.get(key).filter(|b| !b.is_null()) {
            if let Some(used_percent) = bucket.get("used_percent").and_then(Value::as_f64) {
                let window_minutes = bucket.get("window_minutes").and_then(Value::as_u64);
                let label = match window_minutes {
                    Some(m) if m <= 360 => format!("{}h Window", (m / 60).max(1)),
                    Some(m) if m >= 1440 => format!("{}d Window", m / 1440),
                    _ => default_label.to_string(),
                };
                let mut qw = QuotaWindow::from_used_percent(format!("codex_{}", key), label, used_percent);
                qw.window_minutes = window_minutes;
                if let Some(epoch) = bucket.get("resets_at").and_then(Value::as_i64) {
                    if let Some(dt) = Utc.timestamp_opt(epoch, 0).single() {
                        qw.resets_at = Some(dt);
                    }
                }
                windows.push(qw);
            }
        }
    }

    if windows.is_empty() && plan_type.is_none() {
        None
    } else {
        Some(CodexRateLimits { plan_type, windows })
    }
}

#[async_trait]
impl ProviderCollector for CodexCollector {
    fn id(&self) -> ProviderId {
        ProviderId::Codex
    }

    fn is_enabled(&self, settings: &ProviderSettings) -> bool {
        settings.codex_enabled
    }

    async fn collect(&self, settings: &ProviderSettings) -> ProviderSnapshot {
        let start = Instant::now();

        if !self.is_enabled(settings) {
            return disabled_snapshot(ProviderId::Codex);
        }

        let Some(codex_dir) = Self::resolve_codex_dir(settings) else {
            return not_installed_snapshot(
                ProviderId::Codex,
                "Unable to resolve home directory for ~/.codex",
                start.elapsed().as_millis() as u64,
            );
        };

        let sessions_dir = codex_dir.join("sessions");
        if !sessions_dir.exists() {
            return not_installed_snapshot(
                ProviderId::Codex,
                &format!(
                    "No Codex sessions found at {}",
                    redact_home_path(&sessions_dir)
                ),
                start.elapsed().as_millis() as u64,
            );
        }

        // Collect JSONL rollout files sorted by newest mtime first (bounded for low overhead).
        let mut files: Vec<(PathBuf, std::time::SystemTime)> = WalkDir::new(&sessions_dir)
            .max_depth(5)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("jsonl"))
            .filter_map(|e| {
                let mtime = e.metadata().ok()?.modified().ok()?;
                Some((e.into_path(), mtime))
            })
            .collect();

        files.sort_by(|a, b| b.1.cmp(&a.1));
        let total_files = files.len() as u32;
        files.truncate(40);

        let mut parsed_sessions = Vec::new();
        let mut latest_limits: Option<CodexRateLimits> = None;

        for (path, _) in files {
            if let Some(parsed) = Self::parse_rollout_file(&path) {
                if latest_limits.is_none() && parsed.rate_limits.is_some() {
                    latest_limits = parsed.rate_limits;
                }
                parsed_sessions.push(parsed.summary);
            }
        }

        parsed_sessions.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

        let today_start = Utc::now().date_naive().and_hms_opt(0, 0, 0).unwrap();
        let today_utc = Utc.from_utc_datetime(&today_start);

        let mut today_tokens = TokenMetrics::default();
        let mut active_session_count = 0u32;

        for s in &parsed_sessions {
            if s.is_active {
                active_session_count += 1;
            }
            if s.updated_at >= today_utc {
                today_tokens.add_assign(&s.tokens);
            }
        }

        let (plan_tier, quotas) = match latest_limits {
            Some(rl) => (rl.plan_type, rl.windows),
            None => (None, Vec::new()),
        };

        let primary_remaining_percent = quotas.first().map(|q| q.remaining_percent);
        let status = if !quotas.is_empty() || !parsed_sessions.is_empty() {
            HealthStatus::Healthy
        } else {
            HealthStatus::Degraded
        };

        let message = if quotas.is_empty() {
            format!(
                "Indexed {} rollout logs (waiting for latest rate_limits event)",
                total_files
            )
        } else {
            format!("Synced {} rollout logs with live rate limits", total_files)
        };

        ProviderSnapshot {
            provider: ProviderId::Codex,
            display_name: ProviderId::Codex.display_name().to_string(),
            short_label: ProviderId::Codex.short_label().to_string(),
            enabled: true,
            plan_tier,
            account_hint: None,
            primary_remaining_percent,
            burn_forecast: None,
            quotas,
            today_tokens,
            active_session_count,
            recent_sessions: parsed_sessions.into_iter().take(12).collect(),
            health: DataHealth {
                status,
                source_kind: "local_jsonl".to_string(),
                source_location: Some(redact_home_path(&sessions_dir)),
                last_synced_at: Some(Utc::now()),
                indexed_sessions: total_files,
                latency_ms: Some(start.elapsed().as_millis() as u64),
                message,
            },
        }
    }
}

pub(crate) fn disabled_snapshot(provider: ProviderId) -> ProviderSnapshot {
    ProviderSnapshot {
        display_name: provider.display_name().to_string(),
        short_label: provider.short_label().to_string(),
        provider,
        enabled: false,
        plan_tier: None,
        account_hint: None,
        primary_remaining_percent: None,
        burn_forecast: None,
        quotas: Vec::new(),
        today_tokens: TokenMetrics::default(),
        active_session_count: 0,
        recent_sessions: Vec::new(),
        health: DataHealth {
            status: HealthStatus::Disabled,
            source_kind: "disabled".to_string(),
            source_location: None,
            last_synced_at: None,
            indexed_sessions: 0,
            latency_ms: None,
            message: "Provider disabled in settings".to_string(),
        },
    }
}

pub(crate) fn not_installed_snapshot(
    provider: ProviderId,
    message: &str,
    latency_ms: u64,
) -> ProviderSnapshot {
    ProviderSnapshot {
        display_name: provider.display_name().to_string(),
        short_label: provider.short_label().to_string(),
        provider,
        enabled: true,
        plan_tier: None,
        account_hint: None,
        primary_remaining_percent: None,
        burn_forecast: None,
        quotas: Vec::new(),
        today_tokens: TokenMetrics::default(),
        active_session_count: 0,
        recent_sessions: Vec::new(),
        health: DataHealth {
            status: HealthStatus::NotInstalled,
            source_kind: "local_discovery".to_string(),
            source_location: None,
            last_synced_at: Some(Utc::now()),
            indexed_sessions: 0,
            latency_ms: Some(latency_ms),
            message: message.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parses_codex_rollout_token_count_and_rate_limits() {
        let dir = std::env::temp_dir().join(format!("agentmeter_codex_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let rollout = dir.join("rollout-2026-test.jsonl");
        let mut f = File::create(&rollout).unwrap();
        writeln!(
            f,
            r#"{{"timestamp":"2026-12-06T10:00:00Z","type":"session_meta","payload":{{"cwd":"/Users/dev/Projects/AgentMeter","model":"gpt-5-codex"}}}}"#
        )
        .unwrap();
        writeln!(
            f,
            r#"{{"timestamp":"2026-12-06T10:05:00Z","type":"event_msg","payload":{{"type":"token_count","info":{{"total_token_usage":{{"input_tokens":100000,"cached_input_tokens":80000,"output_tokens":5000,"reasoning_output_tokens":1000,"total_tokens":105000}}}},"rate_limits":{{"primary":{{"used_percent":36.0,"window_minutes":300,"resets_at":1796560000}},"secondary":{{"used_percent":22.5,"window_minutes":10080,"resets_at":1797160000}},"plan_type":"pro"}}}}}}"#
        )
        .unwrap();

        let parsed = CodexCollector::parse_rollout_file(&rollout).unwrap();
        assert_eq!(parsed.summary.project_name, "AgentMeter");
        assert_eq!(parsed.summary.tokens.cached_input_tokens, 80_000);
        assert!((parsed.summary.tokens.cache_hit_rate_percent - 80.0).abs() < 0.01);

        let rl = parsed.rate_limits.unwrap();
        assert_eq!(rl.plan_type.as_deref(), Some("pro"));
        assert_eq!(rl.windows.len(), 2);
        assert!((rl.windows[0].remaining_percent - 64.0).abs() < 0.01);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
