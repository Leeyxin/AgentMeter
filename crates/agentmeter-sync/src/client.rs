use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use reqwest::Client;

use agentmeter_core::DashboardSnapshot;

use crate::protocol::SyncHealthResponse;

/// HTTP client used by Android (and optional secondary desktop clients)
/// to pull live snapshots from paired desktop AgentMeter nodes over LAN, Tailscale, or Relay.
#[derive(Clone)]
pub struct SyncClient {
    http: Client,
}

impl SyncClient {
    pub fn new() -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(8))
            .connect_timeout(Duration::from_secs(4))
            .build()?;
        Ok(Self { http })
    }

    pub async fn check_health(&self, endpoint_url: &str) -> Result<SyncHealthResponse> {
        let base = endpoint_url.trim_end_matches('/');
        let url = format!("{}/api/v1/health", base);
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .with_context(|| format!("Failed to reach desktop node at {}", url))?;

        if !resp.status().is_success() {
            return Err(anyhow!("Node health check returned HTTP {}", resp.status()));
        }
        Ok(resp.json::<SyncHealthResponse>().await?)
    }

    pub async fn fetch_snapshot(
        &self,
        endpoint_url: &str,
        bearer_token: &str,
    ) -> Result<DashboardSnapshot> {
        let base = endpoint_url.trim_end_matches('/');
        let url = format!("{}/api/v1/snapshot", base);
        let resp = self
            .http
            .get(&url)
            .bearer_auth(bearer_token.trim())
            .send()
            .await
            .with_context(|| format!("Failed to fetch snapshot from {}", url))?;

        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            return Err(anyhow!(
                "Authentication failed — please verify the pairing token"
            ));
        }
        if !resp.status().is_success() {
            return Err(anyhow!(
                "Desktop node returned HTTP {} for /api/v1/snapshot",
                resp.status()
            ));
        }
        Ok(resp.json::<DashboardSnapshot>().await?)
    }
}

impl Default for SyncClient {
    fn default() -> Self {
        Self::new().expect("failed to build reqwest client")
    }
}
