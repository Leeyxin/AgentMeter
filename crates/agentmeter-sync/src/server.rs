use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::Arc;

use anyhow::Result;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use chrono::Utc;
use tokio::sync::{oneshot, RwLock};
use tower_http::cors::CorsLayer;
use tracing::{info, warn};

use agentmeter_core::{DashboardSnapshot, DeviceNodeInfo, ProviderSnapshot, SessionSummary};

use crate::protocol::SyncHealthResponse;

#[derive(Clone)]
struct ServerState {
    snapshot: Arc<RwLock<DashboardSnapshot>>,
    pairing_token: Arc<RwLock<String>>,
    node: DeviceNodeInfo,
}

pub struct SyncServerHandle {
    pub bind_addr: SocketAddr,
    pub suggested_url: String,
    token: Arc<RwLock<String>>,
    shutdown_tx: Option<oneshot::Sender<()>>,
}

impl SyncServerHandle {
    pub async fn update_token(&self, new_token: String) {
        let mut guard = self.token.write().await;
        *guard = new_token;
    }

    pub fn stop(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

/// Starts the embedded Axum HTTP sync server on desktop so Android clients
/// can poll live Antigravity / Codex pulse snapshots over LAN or Tailscale.
pub async fn start_sync_server(
    bind_host: &str,
    port: u16,
    initial_token: String,
    snapshot: Arc<RwLock<DashboardSnapshot>>,
    node: DeviceNodeInfo,
) -> Result<SyncServerHandle> {
    let token_lock = Arc::new(RwLock::new(initial_token));
    let state = ServerState {
        snapshot,
        pairing_token: token_lock.clone(),
        node,
    };

    let app = Router::new()
        .route("/api/v1/health", get(handle_health))
        .route("/api/v1/snapshot", get(handle_snapshot))
        .route("/api/v1/providers", get(handle_providers))
        .route("/api/v1/sessions", get(handle_sessions))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr: SocketAddr = format!("{}:{}", bind_host, port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let local_addr = listener.local_addr()?;

    let (tx, rx) = oneshot::channel::<()>();

    tokio::spawn(async move {
        info!("AgentMeter embedded sync server listening on {}", local_addr);
        let server = axum::serve(listener, app).with_graceful_shutdown(async {
            let _ = rx.await;
        });
        if let Err(err) = server.await {
            warn!("AgentMeter sync server stopped with error: {}", err);
        }
    });

    let lan_ip = detect_lan_ip().unwrap_or_else(|| "127.0.0.1".to_string());
    let suggested_url = format!("http://{}:{}", lan_ip, local_addr.port());

    Ok(SyncServerHandle {
        bind_addr: local_addr,
        suggested_url,
        token: token_lock,
        shutdown_tx: Some(tx),
    })
}

fn extract_bearer(headers: &HeaderMap) -> Option<&str> {
    let val = headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    val.strip_prefix("Bearer ").map(str::trim)
}

async fn authorize(headers: &HeaderMap, state: &ServerState) -> Result<(), StatusCode> {
    let provided = extract_bearer(headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let expected = state.pairing_token.read().await;
    if constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn handle_health(State(state): State<ServerState>) -> Json<SyncHealthResponse> {
    Json(SyncHealthResponse {
        ok: true,
        node_id: state.node.node_id,
        hostname: state.node.hostname,
        platform: state.node.platform,
        app_version: state.node.app_version,
        timestamp: Utc::now(),
    })
}

async fn handle_snapshot(
    headers: HeaderMap,
    State(state): State<ServerState>,
) -> Result<Json<DashboardSnapshot>, StatusCode> {
    authorize(&headers, &state).await?;
    let snap = state.snapshot.read().await.clone();
    Ok(Json(snap))
}

async fn handle_providers(
    headers: HeaderMap,
    State(state): State<ServerState>,
) -> Result<Json<Vec<ProviderSnapshot>>, StatusCode> {
    authorize(&headers, &state).await?;
    let snap = state.snapshot.read().await;
    Ok(Json(snap.providers.clone()))
}

async fn handle_sessions(
    headers: HeaderMap,
    State(state): State<ServerState>,
) -> Result<Json<Vec<SessionSummary>>, StatusCode> {
    authorize(&headers, &state).await?;
    let snap = state.snapshot.read().await;
    Ok(Json(snap.recent_sessions.clone()))
}

/// Best-effort real LAN / Tailscale IPv4 detection that avoids proxy fake-IP TUN ranges (198.18.0.0/15).
pub fn detect_lan_ip() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        for iface in ["en0", "en1"] {
            if let Ok(out) = std::process::Command::new("ipconfig")
                .args(["getifaddr", iface])
                .output()
            {
                if out.status.success() {
                    let ip = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !ip.is_empty() && !is_fake_tun_ip(&ip) {
                        return Some(ip);
                    }
                }
            }
        }
    }

    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    match ip {
        IpAddr::V4(v4) if !v4.is_loopback() && !is_fake_tun_ip(&v4.to_string()) => {
            Some(v4.to_string())
        }
        _ => None,
    }
}

fn is_fake_tun_ip(ip: &str) -> bool {
    ip.starts_with("198.18.") || ip.starts_with("198.19.")
}
