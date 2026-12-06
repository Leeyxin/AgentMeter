use chrono::{Duration, Utc};

use crate::analytics::{compute_daily_trend, compute_project_breakdown};
use crate::models::{
    BurnForecast, BurnStatus, DashboardSnapshot, DataHealth, DeviceNodeInfo, HealthStatus,
    ProviderId, ProviderSnapshot, QuotaWindow, SessionSummary, TokenMetrics,
};

/// Generates a realistic preview snapshot for first-run UI exploration or
/// unpaired mobile preview. Always explicitly marked with `is_demo_mode = true`.
pub fn build_demo_snapshot(node: DeviceNodeInfo) -> DashboardSnapshot {
    let now = Utc::now();

    let mut agy_pro = QuotaWindow::from_used_percent("agy_pro_5h", "Gemini Pro (5h)", 24.0);
    agy_pro.model_group = Some("Gemini Pro / High".to_string());
    agy_pro.window_minutes = Some(300);
    agy_pro.resets_at = Some(now + Duration::minutes(142));
    agy_pro.reset_label = Some("in 2h 22m".to_string());

    let mut agy_flash = QuotaWindow::from_used_percent("agy_flash_5h", "Gemini Flash (5h)", 8.0);
    agy_flash.model_group = Some("Gemini Flash".to_string());
    agy_flash.window_minutes = Some(300);
    agy_flash.resets_at = Some(now + Duration::minutes(248));
    agy_flash.reset_label = Some("in 4h 08m".to_string());

    let mut agy_weekly = QuotaWindow::from_used_percent("agy_weekly", "Weekly Pool", 31.0);
    agy_weekly.model_group = Some("All Models".to_string());
    agy_weekly.window_minutes = Some(10080);
    agy_weekly.resets_at = Some(now + Duration::hours(96));
    agy_weekly.reset_label = Some("in 4d 0h".to_string());

    let mut agy_tokens = TokenMetrics {
        input_tokens: 482_000,
        cached_input_tokens: 396_000,
        output_tokens: 34_200,
        reasoning_tokens: 11_400,
        total_tokens: 516_200,
        cache_hit_rate_percent: 0.0,
        estimated_cost_usd: 0.57,
    };
    agy_tokens.recompute_derived();

    let agy_session = SessionSummary {
        id: "agy-demo-01".to_string(),
        provider: ProviderId::Antigravity,
        project_name: "AgentMeter".to_string(),
        model: Some("Gemini Pro".to_string()),
        started_at: now - Duration::minutes(48),
        updated_at: now - Duration::minutes(2),
        turn_count: 14,
        tool_call_count: 29,
        tokens: agy_tokens.clone(),
        is_active: true,
    };

    let agy_snapshot = ProviderSnapshot {
        provider: ProviderId::Antigravity,
        display_name: ProviderId::Antigravity.display_name().to_string(),
        short_label: ProviderId::Antigravity.short_label().to_string(),
        enabled: true,
        plan_tier: Some("Google AI Ultra".to_string()),
        account_hint: Some("de***@gmail.com".to_string()),
        primary_remaining_percent: Some(76.0),
        burn_forecast: Some(BurnForecast {
            burn_rate_pct_per_hour: 9.2,
            eta_to_empty_minutes: Some(495),
            survives_reset: true,
            status: BurnStatus::Safe,
        }),
        quotas: vec![agy_pro, agy_flash, agy_weekly],
        today_tokens: agy_tokens.clone(),
        active_session_count: 1,
        recent_sessions: vec![agy_session.clone()],
        health: DataHealth {
            status: HealthStatus::Healthy,
            source_kind: "demo_preview".to_string(),
            source_location: Some("~/.gemini/antigravity/brain".to_string()),
            last_synced_at: Some(now),
            indexed_sessions: 18,
            latency_ms: Some(12),
            message: "Demo preview data — connect local `agy` or desktop node for live telemetry"
                .to_string(),
        },
    };

    let mut cdx_5h = QuotaWindow::from_used_percent("codex_primary", "5h Window", 36.0);
    cdx_5h.window_minutes = Some(300);
    cdx_5h.resets_at = Some(now + Duration::minutes(115));
    cdx_5h.reset_label = Some("in 1h 55m".to_string());

    let mut cdx_7d = QuotaWindow::from_used_percent("codex_secondary", "7d Window", 44.0);
    cdx_7d.window_minutes = Some(10080);
    cdx_7d.resets_at = Some(now + Duration::hours(74));
    cdx_7d.reset_label = Some("in 3d 2h".to_string());

    let mut cdx_tokens = TokenMetrics {
        input_tokens: 315_000,
        cached_input_tokens: 268_000,
        output_tokens: 18_900,
        reasoning_tokens: 6_200,
        total_tokens: 333_900,
        cache_hit_rate_percent: 0.0,
        estimated_cost_usd: 0.38,
    };
    cdx_tokens.recompute_derived();

    let cdx_session = SessionSummary {
        id: "rollout-demo-01".to_string(),
        provider: ProviderId::Codex,
        project_name: "agentmeter-core".to_string(),
        model: Some("gpt-5-codex".to_string()),
        started_at: now - Duration::minutes(95),
        updated_at: now - Duration::minutes(7),
        turn_count: 9,
        tool_call_count: 16,
        tokens: cdx_tokens.clone(),
        is_active: true,
    };

    let cdx_snapshot = ProviderSnapshot {
        provider: ProviderId::Codex,
        display_name: ProviderId::Codex.display_name().to_string(),
        short_label: ProviderId::Codex.short_label().to_string(),
        enabled: true,
        plan_tier: Some("ChatGPT Pro".to_string()),
        account_hint: Some("de***@openai.local".to_string()),
        primary_remaining_percent: Some(64.0),
        burn_forecast: Some(BurnForecast {
            burn_rate_pct_per_hour: 14.5,
            eta_to_empty_minutes: Some(265),
            survives_reset: true,
            status: BurnStatus::Safe,
        }),
        quotas: vec![cdx_5h, cdx_7d],
        today_tokens: cdx_tokens.clone(),
        active_session_count: 1,
        recent_sessions: vec![cdx_session.clone()],
        health: DataHealth {
            status: HealthStatus::Healthy,
            source_kind: "demo_preview".to_string(),
            source_location: Some("~/.codex/sessions".to_string()),
            last_synced_at: Some(now),
            indexed_sessions: 24,
            latency_ms: Some(9),
            message: "Demo preview data — install Codex CLI or pair desktop node for live telemetry"
                .to_string(),
        },
    };

    let mut total_today_tokens = TokenMetrics::default();
    total_today_tokens.add_assign(&agy_tokens);
    total_today_tokens.add_assign(&cdx_tokens);

    let recent_sessions = vec![agy_session, cdx_session];
    let daily_trend = compute_daily_trend(&recent_sessions);
    let project_breakdown = compute_project_breakdown(&recent_sessions);

    DashboardSnapshot {
        generated_at: now,
        node,
        is_demo_mode: true,
        providers: vec![agy_snapshot, cdx_snapshot],
        recent_sessions,
        daily_trend,
        project_breakdown,
        alerts: Vec::new(),
        total_today_tokens,
        tray_summary_text: "AGY 76% · CDX 64%".to_string(),
    }
}
