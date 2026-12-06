use std::sync::Arc;

use tokio::sync::RwLock;

use agentmeter_core::{
    detect_alert_transitions, AlertEvent, DashboardSnapshot, LocalStore, ProviderRegistry,
    ProviderSettings,
};
use agentmeter_sync::SyncClient;
#[cfg(desktop)]
use agentmeter_sync::SyncServerHandle;

pub struct AppState {
    pub store: Arc<LocalStore>,
    pub registry: Arc<ProviderRegistry>,
    pub sync_client: SyncClient,
    pub settings: Arc<RwLock<ProviderSettings>>,
    pub snapshot: Arc<RwLock<DashboardSnapshot>>,
    pub alert_history: Arc<RwLock<Vec<AlertEvent>>>,
    pub pairing_token: Arc<RwLock<String>>,
    #[cfg(desktop)]
    pub sync_server: Arc<RwLock<Option<SyncServerHandle>>>,
}

impl AppState {
    /// Refreshes local provider telemetry, updates burn-rate forecasts from SQLite history,
    /// detects state-transition alerts, and returns `(snapshot, newly_triggered_alerts)`.
    pub async fn refresh_local(&self) -> (DashboardSnapshot, Vec<AlertEvent>) {
        let settings = self.settings.read().await.clone();
        let prev = self.snapshot.read().await.clone();
        let history = self.store.recent_snapshots(60).unwrap_or_default();

        let mut next = self
            .registry
            .collect_snapshot_with_history(&settings, &history)
            .await;

        let new_alerts = detect_alert_transitions(Some(&prev), &next, &settings);

        {
            let mut alerts_guard = self.alert_history.write().await;
            if !new_alerts.is_empty() {
                for a in new_alerts.iter().rev() {
                    alerts_guard.insert(0, a.clone());
                }
                alerts_guard.truncate(20);
            }
            next.alerts = alerts_guard.clone();
        }

        {
            let mut guard = self.snapshot.write().await;
            *guard = next.clone();
        }
        let _ = self.store.save_snapshot(&next);
        (next, new_alerts)
    }
}
