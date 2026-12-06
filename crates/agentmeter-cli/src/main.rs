use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::sync::RwLock;

use agentmeter_core::{LocalStore, ProviderRegistry};
use agentmeter_sync::{start_sync_server, DEFAULT_SYNC_PORT};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("status");
    let json_flag = args.iter().any(|a| a == "--json");

    let store = LocalStore::open(&LocalStore::default_db_path())?;
    let node_id = store.get_or_create_node_id()?;
    let settings = store.load_settings()?;
    let registry = ProviderRegistry::with_defaults(node_id);

    match cmd {
        "status" => {
            let snap = registry.collect_snapshot(&settings).await;
            if json_flag {
                println!("{}", serde_json::to_string_pretty(&snap)?);
            } else {
                println!("AgentMeter Pulse · {} ({})", snap.node.hostname, snap.node.platform);
                if snap.is_demo_mode {
                    println!("  [DEMO PREVIEW MODE — no live local provider logs found yet]");
                }
                println!("  Tray Summary : {}", snap.tray_summary_text);
                println!(
                    "  Today Tokens : {} total (cache hit {:.1}%, est. ${:.2})",
                    snap.total_today_tokens.total_tokens,
                    snap.total_today_tokens.cache_hit_rate_percent,
                    snap.total_today_tokens.estimated_cost_usd
                );
                for p in &snap.providers {
                    if !p.enabled {
                        continue;
                    }
                    let rem = p
                        .primary_remaining_percent
                        .map(|v| format!("{:.0}% left", v))
                        .unwrap_or_else(|| "n/a".to_string());
                    println!(
                        "  - {:22} | {:10} | {:?} | {}",
                        p.display_name, rem, p.health.status, p.health.message
                    );
                }
            }
        }
        "serve" => {
            let port = args
                .windows(2)
                .find(|w| w[0] == "--port")
                .and_then(|w| w[1].parse::<u16>().ok())
                .unwrap_or(DEFAULT_SYNC_PORT);

            let token = store.get_or_create_pairing_token()?;
            let initial = registry.collect_snapshot(&settings).await;
            let shared_snap = Arc::new(RwLock::new(initial));
            let handle = start_sync_server(
                "0.0.0.0",
                port,
                token.clone(),
                shared_snap.clone(),
                registry.node_info().clone(),
            )
            .await?;

            println!("AgentMeter headless sync node running!");
            println!("  Endpoint : {}", handle.suggested_url);
            println!("  Token    : {}", token);
            println!("Press Ctrl+C to stop.");

            let reg = Arc::new(registry);
            let bg_snap = shared_snap.clone();
            let poll_secs = settings.poll_interval_secs.max(10);
            tokio::spawn(async move {
                let mut ticker = tokio::time::interval(Duration::from_secs(poll_secs));
                loop {
                    ticker.tick().await;
                    let next = reg.collect_snapshot(&settings).await;
                    *bg_snap.write().await = next;
                }
            });

            tokio::signal::ctrl_c().await?;
            handle.stop();
        }
        _ => {
            println!("AgentMeter CLI");
            println!("Usage:");
            println!("  agentmeter status [--json]      Print current Antigravity/Codex quota snapshot");
            println!("  agentmeter serve [--port PORT]  Run headless LAN/Tailscale sync server for Android");
        }
    }

    Ok(())
}
