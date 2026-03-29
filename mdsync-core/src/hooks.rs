use async_trait::async_trait;
use std::path::PathBuf;

/// Direction of a sync operation.
#[derive(Debug, Clone, Copy)]
pub enum SyncDirection {
    LocalToRemote,
    RemoteToLocal,
}

/// Action taken on a synced file.
#[derive(Debug, Clone, Copy)]
pub enum SyncAction {
    Created,
    Modified,
    Deleted,
}

/// Information about a synced file.
#[derive(Debug, Clone)]
pub struct SyncedFile {
    pub path: PathBuf,
    pub action: SyncAction,
    pub hash: String,
}

/// Information about a conflict.
#[derive(Debug, Clone)]
pub struct ConflictInfo {
    pub stash_path: PathBuf,
    pub files: Vec<PathBuf>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Extension hook trait for mdsync lifecycle events.
///
/// Default implementations are no-ops. Extensions implement this trait
/// to hook into sync lifecycle. In v1, only the default (no-op) implementation
/// is used. Future versions will add a plugin loader.
#[async_trait]
pub trait MdsyncHooks: Send + Sync {
    /// Called once when mdsync initializes (after config parse, before first sync).
    async fn on_init(&self, _config: &crate::config::MdsyncConfig) -> anyhow::Result<()> {
        Ok(())
    }

    /// Called before each sync cycle begins (before staging files).
    /// Return Err to abort the sync cycle.
    async fn pre_sync(&self, _changed_files: &[PathBuf]) -> anyhow::Result<()> {
        Ok(())
    }

    /// Called after a successful sync cycle (after push/pull completes).
    async fn post_sync(
        &self,
        _synced_files: &[SyncedFile],
        _direction: SyncDirection,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    /// Called when a conflict is detected (after stash is created).
    async fn on_conflict(&self, _conflict: &ConflictInfo) -> anyhow::Result<()> {
        Ok(())
    }

    /// Called when sync encounters a non-conflict error.
    async fn on_error(&self, _error: &crate::error::MdsyncError) -> anyhow::Result<()> {
        Ok(())
    }
}

/// Default no-op hooks implementation.
pub struct NoopHooks;

#[async_trait]
impl MdsyncHooks for NoopHooks {}
