mod commands;
mod state;
#[cfg(desktop)]
mod tray;

use std::sync::Arc;
#[cfg(desktop)]
use std::time::Duration;

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_notification::NotificationExt;
use tokio::sync::RwLock;
#[cfg(desktop)]
use tracing::{info, warn};

use agentmeter_core::{AlertEvent, LocalStore, ProviderRegistry};
use agentmeter_sync::SyncClient;
#[cfg(desktop)]
use agentmeter_sync::{start_sync_server, DEFAULT_SYNC_PORT};

use crate::state::AppState;

pub fn notify_alerts<R: Runtime>(app: &AppHandle<R>, alerts: &[AlertEvent]) {
    for alert in alerts {
        let _ = app
            .notification()
            .builder()
            .title(&alert.title)
            .body(&alert.message)
            .show();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("info")
        .try_init();

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init());

    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        tray::toggle_popover_window(app, None);
                    }
                })
                .build(),
        );

    builder
        .setup(|app| {
            let db_path = app
                .path()
                .app_data_dir()
                .map(|d| d.join("agentmeter.db"))
                .unwrap_or_else(|_| LocalStore::default_db_path());

            let store = Arc::new(
                LocalStore::open(&db_path)
                    .or_else(|_| LocalStore::open_in_memory())
                    .expect("failed to open AgentMeter SQLite store"),
            );

            let node_id = store
                .get_or_create_node_id()
                .unwrap_or_else(|_| uuid::Uuid::new_v4().to_string());
            let pairing_token = store
                .get_or_create_pairing_token()
                .unwrap_or_else(|_| format!("am_{}", uuid::Uuid::new_v4().simple()));
            let settings = store.load_settings().unwrap_or_default();

            let registry = Arc::new(ProviderRegistry::with_defaults(node_id));
            let history = store.recent_snapshots(60).unwrap_or_default();
            let initial_snapshot = tauri::async_runtime::block_on(async {
                registry
                    .collect_snapshot_with_history(&settings, &history)
                    .await
            });
            let _ = store.save_snapshot(&initial_snapshot);

            let shared_snapshot = Arc::new(RwLock::new(initial_snapshot.clone()));
            let shared_settings = Arc::new(RwLock::new(settings.clone()));
            let shared_alerts = Arc::new(RwLock::new(Vec::new()));
            let shared_token = Arc::new(RwLock::new(pairing_token.clone()));

            #[cfg(desktop)]
            let sync_server_lock = Arc::new(RwLock::new(None));

            let app_state = AppState {
                store: store.clone(),
                registry: registry.clone(),
                sync_client: SyncClient::default(),
                settings: shared_settings.clone(),
                snapshot: shared_snapshot.clone(),
                alert_history: shared_alerts,
                pairing_token: shared_token.clone(),
                #[cfg(desktop)]
                sync_server: sync_server_lock.clone(),
            };

            app.manage(app_state);

            #[cfg(desktop)]
            {
                use tauri_plugin_global_shortcut::GlobalShortcutExt;

                if let Err(err) = app.global_shortcut().register("CommandOrControl+Shift+M") {
                    warn!("Could not register global shortcut CommandOrControl+Shift+M: {}", err);
                } else {
                    info!("Registered global shortcut CommandOrControl+Shift+M");
                }

                if let Err(err) = tray::setup_tray(app.handle()) {
                    warn!("Failed to initialize system tray: {}", err);
                } else {
                    tray::update_tray_summary(app.handle(), &initial_snapshot.tray_summary_text);
                }

                // Start embedded LAN / Tailscale sync server for Android companion pairing.
                let node_info = registry.node_info().clone();
                let srv_snapshot = shared_snapshot.clone();
                let srv_handle_lock = sync_server_lock.clone();
                tauri::async_runtime::spawn(async move {
                    match start_sync_server(
                        "0.0.0.0",
                        DEFAULT_SYNC_PORT,
                        pairing_token,
                        srv_snapshot,
                        node_info,
                    )
                    .await
                    {
                        Ok(handle) => {
                            info!("Embedded sync server ready at {}", handle.suggested_url);
                            *srv_handle_lock.write().await = Some(handle);
                        }
                        Err(err) => {
                            warn!("Could not start embedded sync server: {}", err);
                        }
                    }
                });

                // Background polling loop: keeps tray, mini-HUD, sync snapshot & smart alerts live.
                let bg_app = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    loop {
                        let poll_secs = {
                            if let Some(st) = bg_app.try_state::<AppState>() {
                                st.settings.read().await.poll_interval_secs.max(10)
                            } else {
                                30
                            }
                        };
                        tokio::time::sleep(Duration::from_secs(poll_secs)).await;
                        if let Some(st) = bg_app.try_state::<AppState>() {
                            let (next, new_alerts) = st.refresh_local().await;
                            tray::update_tray_summary(&bg_app, &next.tray_summary_text);
                            notify_alerts(&bg_app, &new_alerts);
                        }
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_runtime_info,
            commands::get_dashboard_snapshot,
            commands::refresh_snapshot,
            commands::get_settings,
            commands::update_settings,
            commands::get_pairing_info,
            commands::rotate_pairing_token,
            commands::list_paired_nodes,
            commands::pair_remote_node,
            commands::remove_paired_node,
            commands::fetch_remote_snapshot,
            commands::fetch_fleet_overview,
            commands::send_test_alert,
            commands::clear_alerts,
            commands::set_window_pinned,
            commands::toggle_mini_hud,
            commands::show_main_hud,
            commands::hide_main_hud,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AgentMeter");
}
