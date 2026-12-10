use std::sync::Arc;

use chrono::Utc;

use crate::analytics::{
    compute_burn_forecast, compute_daily_trend, compute_project_breakdown,
};
use crate::demo::build_demo_snapshot;
use crate::models::{
    DashboardSnapshot, DeviceNodeInfo, HealthStatus, ProviderSettings, ProviderSnapshot,
    SessionSummary, TokenMetrics,
};
use crate::providers::antigravity::AntigravityCollector;
use crate::providers::codex::CodexCollector;
use crate::providers::stub::DiscoveryStubCollector;
use crate::providers::ProviderCollector;

/// Central registry that fans out collection across all registered providers,
/// aggregates token metrics, computes burn-rate forecasts, 7-day trends, and project attribution.
pub struct ProviderRegistry {
    collectors: Vec<Arc<dyn ProviderCollector>>,
    node: DeviceNodeInfo,
}

impl ProviderRegistry {
    pub fn with_defaults(node_id: String) -> Self {
        let host = hostname::get()
            .ok()
            .and_then(|s| s.into_string().ok())
            .unwrap_or_else(|| "local-device".to_string());

        let node = DeviceNodeInfo {
            node_id,
            hostname: host,
            platform: current_platform().to_string(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
        };

        let collectors: Vec<Arc<dyn ProviderCollector>> = vec![
            Arc::new(AntigravityCollector::new()),
            Arc::new(CodexCollector::new()),
            Arc::new(DiscoveryStubCollector::claude_code()),
            Arc::new(DiscoveryStubCollector::cursor()),
            Arc::new(DiscoveryStubCollector::gemini_cli()),
        ];

        Self { collectors, node }
    }

    pub fn register(&mut self, collector: Arc<dyn ProviderCollector>) {
        self.collectors.push(collector);
    }

    pub fn node_info(&self) -> &DeviceNodeInfo {
        &self.node
    }

    pub async fn collect_snapshot(&self, settings: &ProviderSettings) -> DashboardSnapshot {
        self.collect_snapshot_with_history(settings, &[]).await
    }

    pub async fn collect_snapshot_with_history(
        &self,
        settings: &ProviderSettings,
        history: &[DashboardSnapshot],
    ) -> DashboardSnapshot {
        let mut providers: Vec<ProviderSnapshot> = Vec::with_capacity(self.collectors.len());

        for collector in &self.collectors {
            let mut snap = collector.collect(settings).await;
            snap.burn_forecast = compute_burn_forecast(&snap, history);
            providers.push(snap);
        }

        let has_any_live_data = providers.iter().any(|p| {
            p.enabled
                && matches!(p.health.status, HealthStatus::Healthy | HealthStatus::Degraded)
                && (!p.quotas.is_empty() || !p.recent_sessions.is_empty())
        });

        if !has_any_live_data && settings.demo_mode_fallback {
            return build_demo_snapshot(self.node.clone());
        }

        let mut total_today_tokens = TokenMetrics::default();
        let mut all_sessions: Vec<SessionSummary> = Vec::new();

        for p in &providers {
            if !p.enabled {
                continue;
            }
            total_today_tokens.add_assign(&p.today_tokens);
            all_sessions.extend(p.recent_sessions.iter().cloned());
        }

        all_sessions.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

        let daily_trend = compute_daily_trend(&all_sessions);
        let project_breakdown = compute_project_breakdown(&all_sessions);
        let recent_sessions = all_sessions.into_iter().take(24).collect();
        let tray_summary_text = build_tray_summary(&providers);

        DashboardSnapshot {
            generated_at: Utc::now(),
            node: self.node.clone(),
            is_demo_mode: false,
            providers,
            recent_sessions,
            daily_trend,
            project_breakdown,
            alerts: Vec::new(),
            total_today_tokens,
            tray_summary_text,
        }
    }
}

pub fn build_tray_summary(providers: &[ProviderSnapshot]) -> String {
    let available: Vec<&ProviderSnapshot> = providers
        .iter()
        .filter(|p| {
            p.enabled
                && !matches!(
                    p.health.status,
                    HealthStatus::NotInstalled | HealthStatus::Disabled
                )
        })
        .collect();

    let parts: Vec<String> = available
        .iter()
        .filter_map(|p| {
            p.primary_remaining_percent
                .map(|rem| format!("{} {:.0}%", p.short_label, rem.clamp(0.0, 100.0)))
        })
        .collect();

    if parts.is_empty() {
        let active: u32 = available.iter().map(|p| p.active_session_count).sum();
        if active > 0 {
            format!("{} active", active)
        } else {
            "Idle".to_string()
        }
    } else {
        parts.join(" · ")
    }
}

fn current_platform() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(target_os = "android")]
    {
        "android"
    }
    #[cfg(target_os = "ios")]
    {
        "ios"
    }
    #[cfg(target_os = "linux")]
    {
        "linux"
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "windows",
        target_os = "android",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        "unknown"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DataHealth, ProviderId};

    fn sample_provider(
        provider: ProviderId,
        enabled: bool,
        status: HealthStatus,
        remaining: Option<f64>,
    ) -> ProviderSnapshot {
        ProviderSnapshot {
            display_name: provider.display_name().to_string(),
            short_label: provider.short_label().to_string(),
            provider,
            enabled,
            plan_tier: None,
            account_hint: None,
            primary_remaining_percent: remaining,
            burn_forecast: None,
            quotas: Vec::new(),
            today_tokens: TokenMetrics::default(),
            active_session_count: 0,
            recent_sessions: Vec::new(),
            health: DataHealth {
                status,
                source_kind: "test".to_string(),
                source_location: None,
                last_synced_at: None,
                indexed_sessions: 0,
                latency_ms: None,
                message: String::new(),
            },
        }
    }

    #[test]
    fn tray_summary_skips_uninstalled_and_disabled_providers() {
        let providers = vec![
            sample_provider(ProviderId::Antigravity, true, HealthStatus::Healthy, Some(79.0)),
            sample_provider(ProviderId::Codex, true, HealthStatus::NotInstalled, Some(100.0)),
            sample_provider(ProviderId::ClaudeCode, false, HealthStatus::Disabled, Some(50.0)),
        ];
        assert_eq!(build_tray_summary(&providers), "AGY 79%");

        let only_uninstalled = vec![sample_provider(
            ProviderId::Codex,
            true,
            HealthStatus::NotInstalled,
            None,
        )];
        assert_eq!(build_tray_summary(&only_uninstalled), "Idle");
    }
}
