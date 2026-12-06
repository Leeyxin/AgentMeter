use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use agentmeter_core::store::PairedNode;
use agentmeter_core::{AlertEvent, AlertKind, DashboardSnapshot, ProviderId, ProviderSettings};
use agentmeter_sync::{PairingInfo, SyncTransportMode, DEFAULT_SYNC_PORT};

use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeInfo {
    pub platform: String,
    pub is_mobile: bool,
    pub app_version: String,
    pub hostname: String,
    pub node_id: String,
    pub global_shortcut: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PairNodeInput {
    pub label: Option<String>,
    pub endpoint_url: String,
    pub token: String,
    pub transport: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetNodeSummary {
    pub node_id: String,
    pub label: String,
    pub platform: String,
    pub is_local: bool,
    pub online: bool,
    pub tray_summary: String,
    pub active_sessions: u32,
    pub today_tokens: u64,
    pub estimated_cost_usd: f64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetOverview {
    pub total_nodes: usize,
    pub online_nodes: usize,
    pub total_active_sessions: u32,
    pub total_today_tokens: u64,
    pub total_estimated_cost_usd: f64,
    pub nodes: Vec<FleetNodeSummary>,
}

#[tauri::command]
pub fn get_runtime_info(state: State<'_, AppState>) -> RuntimeInfo {
    let info = state.registry.node_info();
    #[cfg(target_os = "macos")]
    let shortcut = "⌘⇧M".to_string();
    #[cfg(not(target_os = "macos"))]
    let shortcut = "Ctrl+Shift+M".to_string();

    RuntimeInfo {
        platform: info.platform.clone(),
        is_mobile: cfg!(mobile),
        app_version: info.app_version.clone(),
        hostname: info.hostname.clone(),
        node_id: info.node_id.clone(),
        global_shortcut: shortcut,
    }
}

#[tauri::command]
pub async fn get_dashboard_snapshot(state: State<'_, AppState>) -> Result<DashboardSnapshot, String> {
    Ok(state.snapshot.read().await.clone())
}

#[tauri::command]
pub async fn refresh_snapshot(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DashboardSnapshot, String> {
    let (snap, new_alerts) = state.refresh_local().await;
    #[cfg(desktop)]
    crate::tray::update_tray_summary(&app, &snap.tray_summary_text);
    crate::notify_alerts(&app, &new_alerts);
    Ok(snap)
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<ProviderSettings, String> {
    Ok(state.settings.read().await.clone())
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: ProviderSettings,
) -> Result<DashboardSnapshot, String> {
    #[cfg(desktop)]
    {
        use tauri_plugin_autostart::ManagerExt;
        let autostart = app.autolaunch();
        if settings.autostart_enabled {
            let _ = autostart.enable();
        } else {
            let _ = autostart.disable();
        }
    }

    {
        let mut guard = state.settings.write().await;
        *guard = settings.clone();
    }
    state
        .store
        .save_settings(&settings)
        .map_err(|e| e.to_string())?;
    let (snap, new_alerts) = state.refresh_local().await;
    #[cfg(desktop)]
    crate::tray::update_tray_summary(&app, &snap.tray_summary_text);
    crate::notify_alerts(&app, &new_alerts);
    Ok(snap)
}

#[tauri::command]
pub async fn get_pairing_info(state: State<'_, AppState>) -> Result<PairingInfo, String> {
    let node = state.registry.node_info();
    let token = state.pairing_token.read().await.clone();

    #[cfg(desktop)]
    {
        let guard = state.sync_server.read().await;
        let (endpoint_url, bind_address, running) = match guard.as_ref() {
            Some(h) => (h.suggested_url.clone(), h.bind_addr.to_string(), true),
            None => (
                format!("http://127.0.0.1:{}", DEFAULT_SYNC_PORT),
                format!("0.0.0.0:{}", DEFAULT_SYNC_PORT),
                false,
            ),
        };
        Ok(PairingInfo {
            version: 1,
            node_id: node.node_id.clone(),
            hostname: node.hostname.clone(),
            platform: node.platform.clone(),
            endpoint_url,
            bind_address,
            token,
            transport: SyncTransportMode::LanDirect,
            server_running: running,
        })
    }

    #[cfg(not(desktop))]
    {
        Ok(PairingInfo {
            version: 1,
            node_id: node.node_id.clone(),
            hostname: node.hostname.clone(),
            platform: node.platform.clone(),
            endpoint_url: format!("http://127.0.0.1:{}", DEFAULT_SYNC_PORT),
            bind_address: String::new(),
            token,
            transport: SyncTransportMode::LanDirect,
            server_running: false,
        })
    }
}

#[tauri::command]
pub async fn rotate_pairing_token(state: State<'_, AppState>) -> Result<PairingInfo, String> {
    let next_token = state
        .store
        .rotate_pairing_token()
        .map_err(|e| e.to_string())?;
    {
        let mut guard = state.pairing_token.write().await;
        *guard = next_token.clone();
    }
    #[cfg(desktop)]
    {
        if let Some(handle) = state.sync_server.read().await.as_ref() {
            handle.update_token(next_token).await;
        }
    }
    get_pairing_info(state).await
}

#[tauri::command]
pub async fn list_paired_nodes(state: State<'_, AppState>) -> Result<Vec<PairedNode>, String> {
    state.store.list_paired_nodes().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pair_remote_node(
    state: State<'_, AppState>,
    input: PairNodeInput,
) -> Result<PairedNode, String> {
    let endpoint = input.endpoint_url.trim().trim_end_matches('/').to_string();
    let token = input.token.trim().to_string();
    if endpoint.is_empty() || token.is_empty() {
        return Err("Endpoint URL and pairing token are required".to_string());
    }

    let health = state
        .sync_client
        .check_health(&endpoint)
        .await
        .map_err(|e| e.to_string())?;
    let _snap = state
        .sync_client
        .fetch_snapshot(&endpoint, &token)
        .await
        .map_err(|e| e.to_string())?;

    let transport = input.transport.unwrap_or_else(|| {
        if endpoint.contains("100.") || endpoint.contains(".ts.net") {
            "tailscale".to_string()
        } else {
            "lan".to_string()
        }
    });

    let node = PairedNode {
        id: health.node_id,
        label: input
            .label
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(health.hostname),
        endpoint_url: endpoint,
        token,
        transport,
        last_seen_at: Some(Utc::now()),
    };

    state
        .store
        .upsert_paired_node(&node)
        .map_err(|e| e.to_string())?;

    Ok(node)
}

#[tauri::command]
pub async fn remove_paired_node(state: State<'_, AppState>, node_id: String) -> Result<(), String> {
    state
        .store
        .remove_paired_node(&node_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn fetch_remote_snapshot(
    state: State<'_, AppState>,
    node_id: String,
) -> Result<DashboardSnapshot, String> {
    let nodes = state.store.list_paired_nodes().map_err(|e| e.to_string())?;
    let mut target = nodes
        .into_iter()
        .find(|n| n.id == node_id)
        .ok_or_else(|| "Paired node not found".to_string())?;

    let snap = state
        .sync_client
        .fetch_snapshot(&target.endpoint_url, &target.token)
        .await
        .map_err(|e| e.to_string())?;

    target.last_seen_at = Some(Utc::now());
    let _ = state.store.upsert_paired_node(&target);
    Ok(snap)
}

/// Aggregates local + all paired desktop nodes into a single Multi-Device Fleet view.
#[tauri::command]
pub async fn fetch_fleet_overview(state: State<'_, AppState>) -> Result<FleetOverview, String> {
    let local_snap = state.snapshot.read().await.clone();
    let local_active: u32 = local_snap
        .providers
        .iter()
        .map(|p| p.active_session_count)
        .sum();

    let mut nodes = vec![FleetNodeSummary {
        node_id: "local".to_string(),
        label: local_snap.node.hostname.clone(),
        platform: local_snap.node.platform.clone(),
        is_local: true,
        online: true,
        tray_summary: local_snap.tray_summary_text.clone(),
        active_sessions: local_active,
        today_tokens: local_snap.total_today_tokens.total_tokens,
        estimated_cost_usd: local_snap.total_today_tokens.estimated_cost_usd,
        error: None,
    }];

    let paired = state.store.list_paired_nodes().map_err(|e| e.to_string())?;
    for p in paired {
        match state
            .sync_client
            .fetch_snapshot(&p.endpoint_url, &p.token)
            .await
        {
            Ok(snap) => {
                let active: u32 = snap.providers.iter().map(|pr| pr.active_session_count).sum();
                nodes.push(FleetNodeSummary {
                    node_id: p.id,
                    label: p.label,
                    platform: snap.node.platform,
                    is_local: false,
                    online: true,
                    tray_summary: snap.tray_summary_text,
                    active_sessions: active,
                    today_tokens: snap.total_today_tokens.total_tokens,
                    estimated_cost_usd: snap.total_today_tokens.estimated_cost_usd,
                    error: None,
                });
            }
            Err(err) => {
                nodes.push(FleetNodeSummary {
                    node_id: p.id,
                    label: p.label,
                    platform: p.transport,
                    is_local: false,
                    online: false,
                    tray_summary: "Offline".to_string(),
                    active_sessions: 0,
                    today_tokens: 0,
                    estimated_cost_usd: 0.0,
                    error: Some(err.to_string()),
                });
            }
        }
    }

    let online_nodes = nodes.iter().filter(|n| n.online).count();
    let total_active_sessions: u32 = nodes.iter().map(|n| n.active_sessions).sum();
    let total_today_tokens: u64 = nodes.iter().map(|n| n.today_tokens).sum();
    let total_estimated_cost_usd: f64 = nodes.iter().map(|n| n.estimated_cost_usd).sum();

    Ok(FleetOverview {
        total_nodes: nodes.len(),
        online_nodes,
        total_active_sessions,
        total_today_tokens,
        total_estimated_cost_usd: (total_estimated_cost_usd * 100.0).round() / 100.0,
        nodes,
    })
}

#[tauri::command]
pub async fn send_test_alert(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DashboardSnapshot, String> {
    let alert = AlertEvent {
        id: uuid::Uuid::new_v4().to_string(),
        kind: AlertKind::TaskCompleted,
        provider: ProviderId::Antigravity,
        title: "AgentMeter Alert Test".to_string(),
        message: "Cross-device telemetry alerts are armed and operational.".to_string(),
        created_at: Utc::now(),
    };
    crate::notify_alerts(&app, std::slice::from_ref(&alert));

    {
        let mut hist = state.alert_history.write().await;
        hist.insert(0, alert);
        hist.truncate(20);
    }
    let mut snap = state.snapshot.write().await;
    snap.alerts = state.alert_history.read().await.clone();
    Ok(snap.clone())
}

#[tauri::command]
pub async fn clear_alerts(state: State<'_, AppState>) -> Result<DashboardSnapshot, String> {
    state.alert_history.write().await.clear();
    let mut snap = state.snapshot.write().await;
    snap.alerts.clear();
    Ok(snap.clone())
}

#[tauri::command]
pub fn set_window_pinned(app: AppHandle, pinned: bool) -> Result<bool, String> {
    #[cfg(desktop)]
    {
        use tauri::Manager;
        if let Some(win) = app.get_webview_window("main") {
            win.set_always_on_top(pinned).map_err(|e| e.to_string())?;
        }
        Ok(pinned)
    }
    #[cfg(not(desktop))]
    {
        let _ = (app, pinned);
        Ok(false)
    }
}

#[tauri::command]
pub fn toggle_mini_hud(app: AppHandle) -> Result<bool, String> {
    #[cfg(desktop)]
    {
        Ok(crate::tray::toggle_mini_hud_window(&app))
    }
    #[cfg(not(desktop))]
    {
        let _ = app;
        Ok(false)
    }
}

#[tauri::command]
pub fn show_main_hud(app: AppHandle) -> Result<(), String> {
    #[cfg(desktop)]
    {
        crate::tray::show_main_hud_window(&app);
        Ok(())
    }
    #[cfg(not(desktop))]
    {
        let _ = app;
        Ok(())
    }
}

#[tauri::command]
pub fn hide_main_hud(app: AppHandle) -> Result<(), String> {
    #[cfg(desktop)]
    {
        use tauri::Manager;
        if let Some(win) = app.get_webview_window("main") {
            win.hide().map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    #[cfg(not(desktop))]
    {
        let _ = app;
        Ok(())
    }
}
