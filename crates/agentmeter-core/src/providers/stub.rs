use std::path::PathBuf;
use std::time::Instant;

use async_trait::async_trait;
use chrono::Utc;

use crate::models::{
    DataHealth, HealthStatus, ProviderId, ProviderSettings, ProviderSnapshot, TokenMetrics,
};
use crate::privacy::redact_home_path;
use crate::providers::codex::disabled_snapshot;
use crate::providers::ProviderCollector;

/// Extensible collector scaffold for future providers (Claude Code, Cursor, Gemini CLI).
/// Already probes local installation markers so Data Health reflects availability.
pub struct DiscoveryStubCollector {
    provider: ProviderId,
    relative_marker: &'static str,
}

impl DiscoveryStubCollector {
    pub fn claude_code() -> Self {
        Self {
            provider: ProviderId::ClaudeCode,
            relative_marker: ".claude",
        }
    }

    pub fn cursor() -> Self {
        Self {
            provider: ProviderId::Cursor,
            relative_marker: ".cursor",
        }
    }

    pub fn gemini_cli() -> Self {
        Self {
            provider: ProviderId::GeminiCli,
            relative_marker: ".gemini",
        }
    }

    fn marker_path(&self) -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(self.relative_marker))
    }
}

#[async_trait]
impl ProviderCollector for DiscoveryStubCollector {
    fn id(&self) -> ProviderId {
        self.provider.clone()
    }

    fn is_enabled(&self, settings: &ProviderSettings) -> bool {
        match self.provider {
            ProviderId::ClaudeCode => settings.claude_code_enabled,
            ProviderId::Cursor => settings.cursor_enabled,
            ProviderId::GeminiCli => settings.gemini_cli_enabled,
            _ => false,
        }
    }

    async fn collect(&self, settings: &ProviderSettings) -> ProviderSnapshot {
        let start = Instant::now();
        if !self.is_enabled(settings) {
            return disabled_snapshot(self.provider.clone());
        }

        let marker = self.marker_path();
        let exists = marker.as_ref().is_some_and(|p| p.exists());

        ProviderSnapshot {
            provider: self.provider.clone(),
            display_name: self.provider.display_name().to_string(),
            short_label: self.provider.short_label().to_string(),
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
                status: if exists {
                    HealthStatus::Degraded
                } else {
                    HealthStatus::NotInstalled
                },
                source_kind: "extensible_adapter".to_string(),
                source_location: marker.as_ref().map(|p| redact_home_path(p)),
                last_synced_at: Some(Utc::now()),
                indexed_sessions: 0,
                latency_ms: Some(start.elapsed().as_millis() as u64),
                message: if exists {
                    format!(
                        "{} detected locally — parser plugin slot ready",
                        self.provider.display_name()
                    )
                } else {
                    format!("{} not detected on this device", self.provider.display_name())
                },
            },
        }
    }
}
