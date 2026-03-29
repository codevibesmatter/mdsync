use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdsyncState {
    pub status: SyncStatus,
    pub last_sync: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    #[serde(default)]
    pub conflicts: Vec<ConflictEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SyncStatus {
    Idle,
    Syncing,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictEntry {
    pub timestamp: DateTime<Utc>,
    pub stash_path: PathBuf,
    pub status: ConflictStatus,
    pub files: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConflictStatus {
    Pending,
    Resolved,
}

impl Default for MdsyncState {
    fn default() -> Self {
        Self {
            status: SyncStatus::Idle,
            last_sync: None,
            last_error: None,
            conflicts: Vec::new(),
        }
    }
}

impl MdsyncState {
    /// Load state from disk. Returns default if file missing or corrupted.
    pub fn load(mdsync_dir: &Path) -> Self {
        let path = mdsync_dir.join("state.json");
        match std::fs::read_to_string(&path) {
            Ok(contents) => serde_json::from_str(&contents).unwrap_or_else(|e| {
                tracing::warn!("state.json corrupted, recreating: {e}");
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    /// Persist state to disk using atomic write.
    pub fn save(&self, mdsync_dir: &Path) -> anyhow::Result<()> {
        let path = mdsync_dir.join("state.json");
        let tmp_path = path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&tmp_path, &json)?;
        std::fs::rename(&tmp_path, &path)?;
        Ok(())
    }

    /// Clean up old conflicts (>30 days) and enforce max 20.
    pub fn cleanup_conflicts(&mut self) {
        let cutoff = Utc::now() - chrono::Duration::days(30);
        self.conflicts.retain(|c| {
            c.status == ConflictStatus::Pending && c.timestamp > cutoff
        });
        // Keep at most 20, removing oldest first
        if self.conflicts.len() > 20 {
            self.conflicts.sort_by_key(|c| c.timestamp);
            self.conflicts.drain(0..self.conflicts.len() - 20);
        }
    }
}
