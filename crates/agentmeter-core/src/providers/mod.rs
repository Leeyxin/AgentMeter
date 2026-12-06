pub mod antigravity;
pub mod codex;
pub mod stub;

use async_trait::async_trait;

use crate::models::{ProviderId, ProviderSettings, ProviderSnapshot};

/// Pluggable provider interface. Any AI coding agent (Antigravity, Codex,
/// Claude Code, Cursor, Gemini CLI, custom endpoints) implements this trait.
#[async_trait]
pub trait ProviderCollector: Send + Sync {
    fn id(&self) -> ProviderId;

    fn is_enabled(&self, settings: &ProviderSettings) -> bool;

    async fn collect(&self, settings: &ProviderSettings) -> ProviderSnapshot;
}
