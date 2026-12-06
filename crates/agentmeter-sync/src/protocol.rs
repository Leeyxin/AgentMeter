use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const DEFAULT_SYNC_PORT: u16 = 48712;

/// Supported transport modes for desktop <-> mobile synchronization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncTransportMode {
    LanDirect,
    Tailscale,
    Relay,
    CloudDirect,
}

impl SyncTransportMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            SyncTransportMode::LanDirect => "lan",
            SyncTransportMode::Tailscale => "tailscale",
            SyncTransportMode::Relay => "relay",
            SyncTransportMode::CloudDirect => "cloud_direct",
        }
    }
}

/// Configuration for the embedded desktop sync server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncServerConfig {
    pub enabled: bool,
    pub bind_host: String,
    pub port: u16,
    pub pairing_token: String,
    pub relay_url: Option<String>,
}

impl Default for SyncServerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            bind_host: "0.0.0.0".to_string(),
            port: DEFAULT_SYNC_PORT,
            pairing_token: String::new(),
            relay_url: None,
        }
    }
}

/// Pairing information exported by desktop (as copyable JSON or QR payload)
/// and imported by Android to establish an authenticated sync link.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairingInfo {
    pub version: u8,
    pub node_id: String,
    pub hostname: String,
    pub platform: String,
    pub endpoint_url: String,
    pub bind_address: String,
    pub token: String,
    pub transport: SyncTransportMode,
    pub server_running: bool,
}

/// Minimal public health check response (exposes no usage/quota data).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncHealthResponse {
    pub ok: bool,
    pub node_id: String,
    pub hostname: String,
    pub platform: String,
    pub app_version: String,
    pub timestamp: DateTime<Utc>,
}
