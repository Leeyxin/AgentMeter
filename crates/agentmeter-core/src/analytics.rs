use std::collections::BTreeMap;

use chrono::{Duration, Utc};

use crate::models::{
    AlertEvent, AlertKind, BurnForecast, BurnStatus, DailyUsagePoint, DashboardSnapshot,
    ProjectAttribution, ProviderId, ProviderSettings, ProviderSnapshot, SessionSummary,
};

/// Computes a 7-day rolling usage trend from indexed session summaries.
pub fn compute_daily_trend(sessions: &[SessionSummary]) -> Vec<DailyUsagePoint> {
    let today = Utc::now().date_naive();
    let mut map: BTreeMap<String, DailyUsagePoint> = BTreeMap::new();

    for offset in (0..7).rev() {
        let day = today - Duration::days(offset);
        let key = day.format("%Y-%m-%d").to_string();
        let label = day.format("%m/%d").to_string();
        map.insert(
            key.clone(),
            DailyUsagePoint {
                date: key,
                label,
                total_tokens: 0,
                cached_tokens: 0,
                estimated_cost_usd: 0.0,
                session_count: 0,
            },
        );
    }

    for s in sessions {
        let key = s.updated_at.date_naive().format("%Y-%m-%d").to_string();
        if let Some(entry) = map.get_mut(&key) {
            entry.total_tokens += s.tokens.total_tokens;
            entry.cached_tokens += s.tokens.cached_input_tokens;
            entry.estimated_cost_usd += s.tokens.estimated_cost_usd;
            entry.session_count += 1;
        }
    }

    map.into_values()
        .map(|mut pt| {
            pt.estimated_cost_usd = (pt.estimated_cost_usd * 100.0).round() / 100.0;
            pt
        })
        .collect()
}

/// Computes project-level usage attribution sorted by highest token flux.
pub fn compute_project_breakdown(sessions: &[SessionSummary]) -> Vec<ProjectAttribution> {
    struct Acc {
        total_tokens: u64,
        input_tokens: u64,
        cached_input_tokens: u64,
        estimated_cost_usd: f64,
        session_count: u32,
        providers: Vec<ProviderId>,
    }

    let mut grouped: BTreeMap<String, Acc> = BTreeMap::new();

    for s in sessions {
        let entry = grouped.entry(s.project_name.clone()).or_insert_with(|| Acc {
            total_tokens: 0,
            input_tokens: 0,
            cached_input_tokens: 0,
            estimated_cost_usd: 0.0,
            session_count: 0,
            providers: Vec::new(),
        });
        entry.total_tokens += s.tokens.total_tokens;
        entry.input_tokens += s.tokens.input_tokens;
        entry.cached_input_tokens += s.tokens.cached_input_tokens;
        entry.estimated_cost_usd += s.tokens.estimated_cost_usd;
        entry.session_count += 1;
        if !entry.providers.contains(&s.provider) {
            entry.providers.push(s.provider.clone());
        }
    }

    let mut result: Vec<ProjectAttribution> = grouped
        .into_iter()
        .map(|(project_name, acc)| {
            let cache_hit = if acc.input_tokens > 0 {
                ((acc.cached_input_tokens as f64 / acc.input_tokens as f64) * 100.0)
                    .clamp(0.0, 100.0)
            } else {
                0.0
            };
            ProjectAttribution {
                project_name,
                total_tokens: acc.total_tokens,
                cached_input_tokens: acc.cached_input_tokens,
                cache_hit_rate_percent: (cache_hit * 10.0).round() / 10.0,
                estimated_cost_usd: (acc.estimated_cost_usd * 100.0).round() / 100.0,
                session_count: acc.session_count,
                providers: acc.providers,
            }
        })
        .collect();

    result.sort_by(|a, b| b.total_tokens.cmp(&a.total_tokens));
    result.truncate(8);
    result
}

/// Estimates quota burn rate (% per hour) and ETA to empty by comparing the current
/// provider snapshot against recent historical snapshots (or session velocity as fallback).
pub fn compute_burn_forecast(
    current: &ProviderSnapshot,
    history: &[DashboardSnapshot],
) -> Option<BurnForecast> {
    let remaining = current.primary_remaining_percent?;
    let primary_quota = current.quotas.first();
    let now = Utc::now();

    // Find oldest historical point within last 2 hours that didn't undergo a reset jump.
    let mut burn_rate_per_hr: f64 = 0.0;
    let cutoff = now - Duration::minutes(120);

    let mut historical_samples: Vec<(chrono::DateTime<chrono::Utc>, f64)> = history
        .iter()
        .filter(|h| !h.is_demo_mode && h.generated_at >= cutoff)
        .filter_map(|h| {
            let p = h.providers.iter().find(|p| p.provider == current.provider)?;
            let rem = p.primary_remaining_percent?;
            Some((h.generated_at, rem))
        })
        .collect();

    historical_samples.sort_by_key(|(ts, _)| *ts);

    if let Some((oldest_ts, oldest_rem)) = historical_samples.first() {
        let elapsed_mins = now.signed_duration_since(*oldest_ts).num_seconds() as f64 / 60.0;
        let consumed = oldest_rem - remaining;
        if elapsed_mins >= 2.0 && consumed > 0.1 {
            burn_rate_per_hr = (consumed / elapsed_mins) * 60.0;
        }
    }

    // Fallback: if we have an active session and used > 0% in the current rolling window,
    // infer a gentle active burn rate from window elapsed consumption.
    if burn_rate_per_hr <= 0.05 && current.active_session_count > 0 {
        let used = (100.0 - remaining).max(0.0);
        if used > 0.5 {
            let window_hrs = primary_quota
                .and_then(|q| q.window_minutes)
                .map(|m| (m as f64 / 60.0).max(1.0))
                .unwrap_or(5.0);
            // Assume active work averages ~1.35x uniform window consumption rate.
            burn_rate_per_hr = (used / window_hrs) * 1.35;
        }
    }

    burn_rate_per_hr = (burn_rate_per_hr * 10.0).round() / 10.0;

    if burn_rate_per_hr < 0.2 {
        return Some(BurnForecast {
            burn_rate_pct_per_hour: 0.0,
            eta_to_empty_minutes: None,
            survives_reset: true,
            status: BurnStatus::Idle,
        });
    }

    let eta_minutes = ((remaining / burn_rate_per_hr) * 60.0).round().max(1.0) as u64;
    let minutes_until_reset = primary_quota
        .and_then(|q| q.resets_at)
        .map(|dt| dt.signed_duration_since(now).num_minutes().max(0) as u64);

    let survives_reset = match minutes_until_reset {
        Some(reset_mins) => eta_minutes >= reset_mins,
        None => eta_minutes >= 120,
    };

    let status = if !survives_reset || remaining <= 15.0 {
        BurnStatus::Overburn
    } else if remaining <= 35.0 || eta_minutes < 180 {
        BurnStatus::Caution
    } else {
        BurnStatus::Safe
    };

    Some(BurnForecast {
        burn_rate_pct_per_hour: burn_rate_per_hr,
        eta_to_empty_minutes: Some(eta_minutes),
        survives_reset,
        status,
    })
}

/// Detects cross-device smart alerts by diffing previous and current snapshots:
/// - Low quota threshold breach
/// - Quota window refill (+25% jump)
/// - Active agent task completion (active count drops to 0)
pub fn detect_alert_transitions(
    prev: Option<&DashboardSnapshot>,
    next: &DashboardSnapshot,
    settings: &ProviderSettings,
) -> Vec<AlertEvent> {
    if !settings.alerts_enabled || next.is_demo_mode {
        return Vec::new();
    }
    let Some(prev_snap) = prev else {
        return Vec::new();
    };
    if prev_snap.is_demo_mode {
        return Vec::new();
    }

    let now = Utc::now();
    let mut alerts = Vec::new();
    let threshold = settings.low_quota_threshold_percent.clamp(5.0, 60.0);

    for cur_p in &next.providers {
        if !cur_p.enabled {
            continue;
        }
        let Some(prev_p) = prev_snap.providers.iter().find(|p| p.provider == cur_p.provider) else {
            continue;
        };

        if let (Some(prev_rem), Some(cur_rem)) = (
            prev_p.primary_remaining_percent,
            cur_p.primary_remaining_percent,
        ) {
            if prev_rem > threshold && cur_rem <= threshold {
                alerts.push(AlertEvent {
                    id: uuid::Uuid::new_v4().to_string(),
                    kind: AlertKind::LowQuota,
                    provider: cur_p.provider.clone(),
                    title: format!("{} Low Quota ({:.0}%)", cur_p.short_label, cur_rem),
                    message: format!(
                        "{} remaining quota crossed below {:.0}% threshold.",
                        cur_p.display_name, threshold
                    ),
                    created_at: now,
                });
            } else if cur_rem - prev_rem >= 25.0 {
                alerts.push(AlertEvent {
                    id: uuid::Uuid::new_v4().to_string(),
                    kind: AlertKind::QuotaRefilled,
                    provider: cur_p.provider.clone(),
                    title: format!("{} Quota Refilled ({:.0}%)", cur_p.short_label, cur_rem),
                    message: format!(
                        "{} rolling quota window has refilled to {:.0}%.",
                        cur_p.display_name, cur_rem
                    ),
                    created_at: now,
                });
            }
        }

        if prev_p.active_session_count > 0 && cur_p.active_session_count == 0 {
            alerts.push(AlertEvent {
                id: uuid::Uuid::new_v4().to_string(),
                kind: AlertKind::TaskCompleted,
                provider: cur_p.provider.clone(),
                title: format!("{} Session Completed", cur_p.short_label),
                message: format!(
                    "{} active agent session finished and entered standby.",
                    cur_p.display_name
                ),
                created_at: now,
            });
        }
    }

    alerts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::build_demo_snapshot;
    use crate::models::DeviceNodeInfo;

    #[test]
    fn builds_7_day_trend_and_projects() {
        let demo = build_demo_snapshot(DeviceNodeInfo {
            node_id: "n1".into(),
            hostname: "host".into(),
            platform: "macos".into(),
            app_version: "0.1.0".into(),
        });
        let trend = compute_daily_trend(&demo.recent_sessions);
        assert_eq!(trend.len(), 7);
        assert!(trend.last().unwrap().total_tokens > 0);

        let projects = compute_project_breakdown(&demo.recent_sessions);
        assert!(!projects.is_empty());
    }

    #[test]
    fn detects_low_quota_and_task_completion_alerts() {
        let node = DeviceNodeInfo {
            node_id: "n1".into(),
            hostname: "host".into(),
            platform: "macos".into(),
            app_version: "0.1.0".into(),
        };
        let mut prev = build_demo_snapshot(node.clone());
        prev.is_demo_mode = false;
        prev.providers[0].primary_remaining_percent = Some(26.0);
        prev.providers[0].active_session_count = 1;

        let mut next = build_demo_snapshot(node);
        next.is_demo_mode = false;
        next.providers[0].primary_remaining_percent = Some(16.0);
        next.providers[0].active_session_count = 0;

        let settings = ProviderSettings::default();
        let alerts = detect_alert_transitions(Some(&prev), &next, &settings);
        assert_eq!(alerts.len(), 2);
        assert_eq!(alerts[0].kind, AlertKind::LowQuota);
        assert_eq!(alerts[1].kind, AlertKind::TaskCompleted);
    }
}
