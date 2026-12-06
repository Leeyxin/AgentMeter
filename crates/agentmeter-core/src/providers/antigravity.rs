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
use crate::privacy::redact_home_path;
use crate::providers::codex::{disabled_snapshot, not_installed_snapshot};
use crate::providers::ProviderCollector;

/// Collects Google Antigravity (反重力) telemetry via sanctioned local paths only:
/// 1. Optional `agy` CLI (`ANTIGRAVITY_CLI_PATH` or `~/.gemini/antigravity/bin/agy`)
///    invoking `agy -p "/usage"` for live per-model quota pools.
/// 2. Local Antigravity 2.0 desktop installation & `~/.gemini/antigravity/brain/<conv-id>/
///    .system_generated/logs/transcript.jsonl` metadata index (allowlisted timestamps,
///    step/tool counts, and approximate token byte metrics — zero prompt/thinking text persisted).
pub struct AntigravityCollector;

impl AntigravityCollector {
    pub fn new() -> Self {
        Self
    }

    fn resolve_root_dir(settings: &ProviderSettings) -> Option<PathBuf> {
        if let Some(custom) = &settings.antigravity_data_dir {
            if !custom.trim().is_empty() {
                return Some(PathBuf::from(custom));
            }
        }
        dirs::home_dir().map(|h| h.join(".gemini").join("antigravity"))
    }

    fn resolve_brain_dir(settings: &ProviderSettings) -> Option<PathBuf> {
        Self::resolve_root_dir(settings).map(|p| if p.ends_with("brain") { p } else { p.join("brain") })
    }

    fn detect_desktop_app_installed() -> bool {
        #[cfg(target_os = "macos")]
        {
            Path::new("/Applications/Antigravity.app").exists()
                || dirs::home_dir()
                    .map(|h| h.join("Applications/Antigravity.app").exists())
                    .unwrap_or(false)
        }
        #[cfg(target_os = "windows")]
        {
            dirs::data_local_dir()
                .map(|d| d.join("Programs/Antigravity/Antigravity.exe").exists())
                .unwrap_or(false)
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            false
        }
    }

    fn resolve_agy_cli(settings: &ProviderSettings) -> Option<PathBuf> {
        if let Some(custom) = &settings.antigravity_cli_path {
            if !custom.trim().is_empty() {
                let p = PathBuf::from(custom);
                if p.exists() {
                    return Some(p);
                }
            }
        }
        if let Ok(env_cli) = std::env::var("ANTIGRAVITY_CLI_PATH") {
            let p = PathBuf::from(env_cli);
            if p.exists() {
                return Some(p);
            }
        }
        if let Some(home) = dirs::home_dir() {
            for candidate in [
                home.join(".gemini").join("antigravity").join("bin").join("agy"),
                home.join(".local").join("bin").join("agy"),
                PathBuf::from("/opt/homebrew/bin/agy"),
                PathBuf::from("/usr/local/bin/agy"),
            ] {
                if candidate.exists() {
                    return Some(candidate);
                }
            }
            #[cfg(windows)]
            {
                let win_candidate = home
                    .join(".gemini")
                    .join("antigravity")
                    .join("bin")
                    .join("agy.exe");
                if win_candidate.exists() {
                    return Some(win_candidate);
                }
            }
        }
        None
    }

    async fn query_cli_quotas(cli_path: &Path) -> Option<(Option<String>, Vec<QuotaWindow>)> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = cli_path;
            return None;
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let fut = tokio::process::Command::new(cli_path)
                .args(["-p", "/usage"])
                .output();

            let output = tokio::time::timeout(std::time::Duration::from_secs(6), fut)
                .await
                .ok()?
                .ok()?;

            if !output.status.success() {
                return None;
            }
            let stdout = String::from_utf8_lossy(&output.stdout);
            parse_agy_usage_output(&stdout)
        }
    }

    fn parse_brain_transcript(conv_id: &str, transcript_path: &Path) -> Option<SessionSummary> {
        let file = File::open(transcript_path).ok()?;
        let reader = BufReader::new(file);

        let mut started_at: Option<DateTime<Utc>> = None;
        let mut updated_at: Option<DateTime<Utc>> = None;
        let mut turn_count: u32 = 0;
        let mut tool_call_count: u32 = 0;
        let mut tokens = TokenMetrics::default();
        let mut has_explicit_usage = false;
        let mut est_input_bytes: u64 = 0;
        let mut est_output_bytes: u64 = 0;
        let mut est_thinking_bytes: u64 = 0;

        for line in reader.lines().map_while(Result::ok) {
            if line.trim().is_empty() {
                continue;
            }
            let Ok(v) = serde_json::from_str::<Value>(&line) else {
                continue;
            };

            if let Some(ts_str) = v.get("created_at").and_then(Value::as_str) {
                if let Ok(ts) = DateTime::parse_from_rfc3339(ts_str) {
                    let utc = ts.with_timezone(&Utc);
                    started_at = Some(started_at.map_or(utc, |cur| cur.min(utc)));
                    updated_at = Some(updated_at.map_or(utc, |cur| cur.max(utc)));
                }
            }

            let step_type = v.get("type").and_then(Value::as_str).unwrap_or("");
            let content_len = v
                .get("content")
                .and_then(Value::as_str)
                .map(|s| s.len() as u64)
                .unwrap_or(0);
            let thinking_len = v
                .get("thinking")
                .and_then(Value::as_str)
                .map(|s| s.len() as u64)
                .unwrap_or(0);

            if step_type == "PLANNER_RESPONSE" {
                turn_count += 1;
                est_output_bytes += content_len;
                est_thinking_bytes += thinking_len;
            } else if step_type == "USER_INPUT" {
                est_input_bytes += content_len;
            }

            if let Some(calls) = v.get("tool_calls").and_then(Value::as_array) {
                tool_call_count += calls.len() as u32;
            }

            // 1. Real Antigravity 2.0 top-level per-step token telemetry:
            //    `input_tokens` = fresh uncached prompt tokens,
            //    `cache_read_tokens` = cached prompt tokens read on that step,
            //    `output_tokens` = generated completion tokens.
            let top_in = v.get("input_tokens").and_then(Value::as_u64);
            let top_cache = v.get("cache_read_tokens").and_then(Value::as_u64);
            let top_out = v.get("output_tokens").and_then(Value::as_u64);

            if top_in.is_some() || top_cache.is_some() || top_out.is_some() {
                has_explicit_usage = true;
                let uncached = top_in.unwrap_or(0);
                let cached = top_cache.unwrap_or(0);
                let out = top_out.unwrap_or(0);
                let step_total_in = uncached + cached;
                tokens.input_tokens += step_total_in;
                tokens.cached_input_tokens += cached;
                tokens.output_tokens += out;
                tokens.total_tokens += step_total_in + out;
            } else if let Some(usage) = v.get("usage").or_else(|| v.get("token_usage")) {
                has_explicit_usage = true;
                let u_in = usage
                    .get("input_tokens")
                    .or_else(|| usage.get("prompt_tokens"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                let u_cache = usage
                    .get("cached_input_tokens")
                    .or_else(|| usage.get("cached_tokens"))
                    .or_else(|| usage.get("cache_read_tokens"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                let u_out = usage
                    .get("output_tokens")
                    .or_else(|| usage.get("completion_tokens"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                let total_in = if u_cache > u_in { u_in + u_cache } else { u_in };
                tokens.input_tokens += total_in;
                tokens.cached_input_tokens += u_cache;
                tokens.output_tokens += u_out;
                tokens.total_tokens += total_in + u_out;
            }
        }

        // When Antigravity 2.0 transcript omits explicit token counts, estimate purely from
        // byte lengths (~3.5 bytes/token) without storing any text.
        if !has_explicit_usage && (est_input_bytes > 0 || est_output_bytes > 0 || est_thinking_bytes > 0) {
            let approx_input = (est_input_bytes / 3).max(turn_count as u64 * 1200);
            let approx_output = (est_output_bytes + est_thinking_bytes) / 3;
            tokens.input_tokens = approx_input;
            tokens.cached_input_tokens = (approx_input * 68) / 100;
            tokens.output_tokens = approx_output;
            tokens.reasoning_tokens = est_thinking_bytes / 3;
            tokens.total_tokens = tokens.input_tokens + tokens.output_tokens;
        }

        let now = Utc::now();
        let updated = updated_at.unwrap_or(now);
        let started = started_at.unwrap_or(updated);
        tokens.recompute_derived();
        tokens.estimated_cost_usd = estimate_cost_usd(Some("gemini-pro"), &tokens);

        let short_id: String = conv_id.chars().take(8).collect();
        let is_active = now.signed_duration_since(updated) <= Duration::minutes(15);

        Some(SessionSummary {
            id: conv_id.to_string(),
            provider: ProviderId::Antigravity,
            project_name: format!("agy-{}", short_id),
            model: Some("Antigravity 2.0".to_string()),
            started_at: started,
            updated_at: updated,
            turn_count: turn_count.max(1),
            tool_call_count,
            tokens,
            is_active,
        })
    }
}

impl Default for AntigravityCollector {
    fn default() -> Self {
        Self::new()
    }
}

/// Parses either JSON or structured text output from `agy -p "/usage"`.
pub fn parse_agy_usage_output(raw: &str) -> Option<(Option<String>, Vec<QuotaWindow>)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    if trimmed.starts_with('{') {
        if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
            let plan = v
                .get("plan")
                .or_else(|| v.get("tier"))
                .and_then(Value::as_str)
                .map(|s| s.to_string());
            let mut windows = Vec::new();

            if let Some(buckets) = v
                .get("buckets")
                .or_else(|| v.get("quotas"))
                .or_else(|| v.get("models"))
                .and_then(Value::as_array)
            {
                for (idx, b) in buckets.iter().enumerate() {
                    let label = b
                        .get("label")
                        .or_else(|| b.get("model"))
                        .or_else(|| b.get("name"))
                        .and_then(Value::as_str)
                        .unwrap_or("Model Pool");

                    let used = if let Some(u) = b.get("used_percent").and_then(Value::as_f64) {
                        u
                    } else if let Some(rem) = b.get("remaining_percent").and_then(Value::as_f64) {
                        100.0 - rem
                    } else {
                        continue;
                    };

                    let mut qw = QuotaWindow::from_used_percent(format!("agy_{}", idx), label, used);
                    qw.model_group = b
                        .get("model_group")
                        .or_else(|| b.get("model"))
                        .and_then(Value::as_str)
                        .map(|s| s.to_string());
                    qw.reset_label = b
                        .get("reset_in")
                        .or_else(|| b.get("resets_in"))
                        .and_then(Value::as_str)
                        .map(|s| s.to_string());
                    windows.push(qw);
                }
            }

            if !windows.is_empty() {
                return Some((plan, windows));
            }
        }
    }

    let mut plan: Option<String> = None;
    let mut windows = Vec::new();

    for (idx, line) in trimmed.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let lower = l.to_ascii_lowercase();
        if (lower.starts_with("plan:") || lower.starts_with("tier:")) && plan.is_none() {
            if let Some((_, val)) = l.split_once(':') {
                plan = Some(val.trim().to_string());
                continue;
            }
        }

        if let Some(pct_idx) = l.find('%') {
            let before = &l[..pct_idx];
            let num_str: String = before
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect::<String>()
                .chars()
                .rev()
                .collect();

            if let Ok(val) = num_str.parse::<f64>() {
                let is_remaining =
                    lower.contains("remain") || lower.contains("left") || lower.contains("剩余");
                let used = if is_remaining { 100.0 - val } else { val };

                let label = l
                    .split_once(':')
                    .map(|(k, _)| k.trim().to_string())
                    .unwrap_or_else(|| format!("Model Pool {}", idx + 1));

                let mut qw =
                    QuotaWindow::from_used_percent(format!("agy_line_{}", idx), label.clone(), used);
                qw.model_group = Some(label);
                if let Some(reset_pos) = lower.find("reset") {
                    let snippet = l[reset_pos..].trim_end_matches(')').trim();
                    qw.reset_label = Some(snippet.to_string());
                }
                windows.push(qw);
            }
        }
    }

    if windows.is_empty() {
        None
    } else {
        Some((plan, windows))
    }
}

#[async_trait]
impl ProviderCollector for AntigravityCollector {
    fn id(&self) -> ProviderId {
        ProviderId::Antigravity
    }

    fn is_enabled(&self, settings: &ProviderSettings) -> bool {
        settings.antigravity_enabled
    }

    async fn collect(&self, settings: &ProviderSettings) -> ProviderSnapshot {
        let start = Instant::now();

        if !self.is_enabled(settings) {
            return disabled_snapshot(ProviderId::Antigravity);
        }

        let desktop_installed = Self::detect_desktop_app_installed();
        let cli_path = Self::resolve_agy_cli(settings);
        let brain_dir = Self::resolve_brain_dir(settings);

        let cli_result = if let Some(ref cli) = cli_path {
            Self::query_cli_quotas(cli).await
        } else {
            None
        };

        let mut sessions = Vec::new();
        let mut indexed_count = 0u32;

        if let Some(ref bdir) = brain_dir {
            if bdir.exists() {
                let mut candidates: Vec<(String, PathBuf, std::time::SystemTime)> = WalkDir::new(bdir)
                    .min_depth(1)
                    .max_depth(1)
                    .into_iter()
                    .filter_map(Result::ok)
                    .filter(|e| e.file_type().is_dir())
                    .filter_map(|e| {
                        let conv_id = e.file_name().to_str()?.to_string();
                        let transcript = e
                            .path()
                            .join(".system_generated")
                            .join("logs")
                            .join("transcript.jsonl");
                        if !transcript.exists() {
                            return None;
                        }
                        let mtime = transcript.metadata().ok()?.modified().ok()?;
                        Some((conv_id, transcript, mtime))
                    })
                    .collect();

                candidates.sort_by(|a, b| b.2.cmp(&a.2));
                indexed_count = candidates.len() as u32;
                candidates.truncate(30);

                for (conv_id, transcript_path, _) in candidates {
                    if let Some(summary) = Self::parse_brain_transcript(&conv_id, &transcript_path) {
                        sessions.push(summary);
                    }
                }
            }
        }

        if cli_result.is_none() && sessions.is_empty() && !desktop_installed {
            return not_installed_snapshot(
                ProviderId::Antigravity,
                "Antigravity Desktop / `agy` CLI not detected locally",
                start.elapsed().as_millis() as u64,
            );
        }

        sessions.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

        let today_start = Utc::now().date_naive().and_hms_opt(0, 0, 0).unwrap();
        let today_utc = Utc.from_utc_datetime(&today_start);
        let five_hours_ago = Utc::now() - Duration::hours(5);
        let seven_days_ago = Utc::now() - Duration::days(7);

        let mut today_tokens = TokenMetrics::default();
        let mut active_session_count = 0u32;
        let mut rolling_5h_turns = 0u32;
        let mut rolling_5h_tools = 0u32;
        let mut rolling_5h_tokens = 0u64;
        let mut earliest_5h_ts: Option<DateTime<Utc>> = None;
        let mut rolling_7d_turns = 0u32;
        let mut rolling_7d_tokens = 0u64;
        let mut earliest_7d_ts: Option<DateTime<Utc>> = None;

        for s in &sessions {
            if s.is_active {
                active_session_count += 1;
            }
            if s.updated_at >= today_utc {
                today_tokens.add_assign(&s.tokens);
            }
            if s.updated_at >= five_hours_ago {
                rolling_5h_turns += s.turn_count;
                rolling_5h_tools += s.tool_call_count;
                rolling_5h_tokens += s.tokens.total_tokens;
                let anchor = s.started_at.max(five_hours_ago);
                earliest_5h_ts = Some(earliest_5h_ts.map_or(anchor, |cur| cur.min(anchor)));
            }
            if s.updated_at >= seven_days_ago {
                rolling_7d_turns += s.turn_count;
                rolling_7d_tokens += s.tokens.total_tokens;
                let anchor = s.started_at.max(seven_days_ago);
                earliest_7d_ts = Some(earliest_7d_ts.map_or(anchor, |cur| cur.min(anchor)));
            }
        }

        let (mut plan_tier, mut quotas) = cli_result.unwrap_or((None, Vec::new()));

        // When Antigravity 2.0 Desktop is installed without `agy` CLI, local transcripts only
        // contain exact per-turn tokens (not Google server-side remaining % buckets).
        // Surface transparent 5h & 7d local rolling activity windows with estimated recovery times
        // derived from the earliest active session in each rolling window.
        if quotas.is_empty() && (desktop_installed || indexed_count > 0) {
            plan_tier = Some("Antigravity 2.0 (Local Telemetry)".to_string());

            let load_5h_pct = ((rolling_5h_turns as f64 / 500.0) * 100.0).clamp(1.0, 96.0);
            let mut local_5h =
                QuotaWindow::from_used_percent("agy_local_5h", "5h Window (Local Est.)", load_5h_pct);
            local_5h.model_group = Some(format!(
                "{}T · {:.1}M tok",
                rolling_5h_turns,
                rolling_5h_tokens as f64 / 1_000_000.0
            ));
            local_5h.window_minutes = Some(300);
            local_5h.resets_at = earliest_5h_ts.map(|t| t + Duration::hours(5));
            quotas.push(local_5h);

            let load_7d_pct = ((rolling_7d_turns as f64 / 3000.0) * 100.0).clamp(1.0, 96.0);
            let mut local_7d =
                QuotaWindow::from_used_percent("agy_local_7d", "7d Window (Local Est.)", load_7d_pct);
            local_7d.model_group = Some(format!(
                "{}T · {:.1}M tok",
                rolling_7d_turns,
                rolling_7d_tokens as f64 / 1_000_000.0
            ));
            local_7d.window_minutes = Some(10080);
            local_7d.resets_at = earliest_7d_ts.map(|t| t + Duration::days(7));
            quotas.push(local_7d);
        }

        let primary_remaining_percent = quotas.first().map(|q| q.remaining_percent);

        let status = if !quotas.is_empty() && (cli_path.is_some() || indexed_count > 0) {
            HealthStatus::Healthy
        } else {
            HealthStatus::Degraded
        };

        let source_kind = match (cli_path.is_some(), desktop_installed || indexed_count > 0) {
            (true, true) => "agy_cli+desktop_brain",
            (true, false) => "agy_cli",
            (false, true) => "desktop_brain_index",
            (false, false) => "none",
        }
        .to_string();

        let source_location = brain_dir
            .as_ref()
            .filter(|p| p.exists())
            .map(|p| redact_home_path(p))
            .or_else(|| cli_path.as_ref().map(|p| redact_home_path(p)));

        let message = if cli_path.is_some() {
            format!(
                "Live `agy` quotas ({} pools) · {} brain sessions indexed",
                quotas.len(),
                indexed_count
            )
        } else {
            format!(
                "Antigravity 2.0 Desktop detected · {} brain sessions ({} turns / {} tool calls in 5h)",
                indexed_count, rolling_5h_turns, rolling_5h_tools
            )
        };

        ProviderSnapshot {
            provider: ProviderId::Antigravity,
            display_name: ProviderId::Antigravity.display_name().to_string(),
            short_label: ProviderId::Antigravity.short_label().to_string(),
            enabled: true,
            plan_tier,
            account_hint: None,
            primary_remaining_percent,
            burn_forecast: None,
            quotas,
            today_tokens,
            active_session_count,
            recent_sessions: sessions.into_iter().take(12).collect(),
            health: DataHealth {
                status,
                source_kind,
                source_location,
                last_synced_at: Some(Utc::now()),
                indexed_sessions: indexed_count,
                latency_ms: Some(start.elapsed().as_millis() as u64),
                message,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_text_usage_pools() {
        let sample = r#"
Plan: Google AI Ultra
Gemini Pro (5h): 78% remaining (resets in 2h 40m)
Gemini Flash (5h): 94% remaining (resets in 4h 12m)
Weekly Cap: 32% used
"#;
        let (plan, quotas) = parse_agy_usage_output(sample).unwrap();
        assert_eq!(plan.as_deref(), Some("Google AI Ultra"));
        assert_eq!(quotas.len(), 3);
        assert!((quotas[0].remaining_percent - 78.0).abs() < 0.01);
        assert!((quotas[2].remaining_percent - 68.0).abs() < 0.01);
    }

    #[test]
    fn parses_json_usage_pools() {
        let sample = r#"{"plan":"Pro","buckets":[{"model":"Gemini Pro","remaining_percent":82.5,"reset_in":"1h 50m"}]}"#;
        let (plan, quotas) = parse_agy_usage_output(sample).unwrap();
        assert_eq!(plan.as_deref(), Some("Pro"));
        assert_eq!(quotas.len(), 1);
        assert!((quotas[0].used_percent - 17.5).abs() < 0.01);
    }

    #[test]
    fn parses_antigravity_brain_top_level_tokens() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("agentmeter_agy_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("transcript.jsonl");
        let mut f = File::create(&file_path).unwrap();
        writeln!(
            f,
            r#"{{"step_index":1,"type":"PLANNER_RESPONSE","created_at":"2026-12-06T12:00:00Z","input_tokens":10000,"cache_read_tokens":0,"output_tokens":500}}"#
        )
        .unwrap();
        writeln!(
            f,
            r#"{{"step_index":5,"type":"PLANNER_RESPONSE","created_at":"2026-12-06T12:02:00Z","input_tokens":2000,"cache_read_tokens":10000,"output_tokens":500}}"#
        )
        .unwrap();

        let summary = AntigravityCollector::parse_brain_transcript("conv-12345678", &file_path).unwrap();
        assert_eq!(summary.turn_count, 2);
        assert_eq!(summary.tokens.input_tokens, 22_000);
        assert_eq!(summary.tokens.cached_input_tokens, 10_000);
        assert_eq!(summary.tokens.output_tokens, 1_000);
        assert_eq!(summary.tokens.total_tokens, 23_000);
        assert!((summary.tokens.cache_hit_rate_percent - (10_000.0 / 22_000.0 * 100.0)).abs() < 0.1);
        assert!(summary.tokens.estimated_cost_usd > 0.02);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
