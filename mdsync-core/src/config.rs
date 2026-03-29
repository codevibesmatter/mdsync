use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Top-level mdsync configuration, parsed from `mdsync.yaml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdsyncConfig {
    pub remote: RemoteConfig,
    pub watch: Vec<WatchEntry>,
    #[serde(default)]
    pub sync: SyncConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteConfig {
    /// Repository in `owner/repo` format or full URL
    pub repo: String,
    /// Dedicated sync branch name (default: "mdsync")
    #[serde(default = "default_branch")]
    pub branch: String,
    /// Auth method: "system" uses git credential helper
    #[serde(default = "default_auth")]
    pub auth: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchEntry {
    /// Directory path relative to project root
    pub path: PathBuf,
    /// Glob patterns to include (e.g., ["*.md", "*.mdx"])
    #[serde(default)]
    pub include: Vec<String>,
    /// Glob patterns to exclude (e.g., ["_drafts/**"])
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    /// Debounce interval in milliseconds before syncing after file changes
    #[serde(default = "default_debounce_ms")]
    pub debounce_ms: u64,
    /// Interval in seconds for lightweight remote ref checks (ls-remote)
    #[serde(default = "default_ref_check_interval_s")]
    pub ref_check_interval_s: u64,
    /// Prefix for auto-generated commit messages
    #[serde(default = "default_commit_prefix")]
    pub commit_prefix: String,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            debounce_ms: default_debounce_ms(),
            ref_check_interval_s: default_ref_check_interval_s(),
            commit_prefix: default_commit_prefix(),
        }
    }
}

fn default_branch() -> String {
    "mdsync".to_string()
}
fn default_auth() -> String {
    "system".to_string()
}
fn default_debounce_ms() -> u64 {
    3000
}
fn default_ref_check_interval_s() -> u64 {
    5
}
fn default_commit_prefix() -> String {
    "mdsync:".to_string()
}

impl MdsyncConfig {
    /// Load config from a YAML file path.
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let contents = std::fs::read_to_string(path)?;
        let config: Self = serde_yaml::from_str(&contents)?;
        config.validate()?;
        Ok(config)
    }

    /// Validate configuration values.
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.remote.repo.is_empty() {
            anyhow::bail!("remote.repo is required");
        }
        if self.watch.is_empty() {
            anyhow::bail!("at least one watch entry is required");
        }
        if self.sync.debounce_ms < 500 {
            anyhow::bail!("sync.debounce_ms must be >= 500");
        }
        if self.sync.ref_check_interval_s < 2 {
            anyhow::bail!("sync.ref_check_interval_s must be >= 2");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_config() {
        let yaml = r#"
remote:
  repo: owner/repo-name
  branch: mdsync
watch:
  - path: docs/
    include: ["*.md"]
sync:
  debounce_ms: 3000
  ref_check_interval_s: 5
"#;
        let config: MdsyncConfig = serde_yaml::from_str(yaml).unwrap();
        config.validate().unwrap();
        assert_eq!(config.remote.repo, "owner/repo-name");
        assert_eq!(config.remote.branch, "mdsync");
        assert_eq!(config.watch.len(), 1);
        assert_eq!(config.sync.debounce_ms, 3000);
    }

    #[test]
    fn missing_repo_fails_validation() {
        let yaml = r#"
remote:
  repo: ""
watch:
  - path: docs/
    include: ["*.md"]
"#;
        let config: MdsyncConfig = serde_yaml::from_str(yaml).unwrap();
        let err = config.validate().unwrap_err();
        assert!(err.to_string().contains("remote.repo is required"));
    }

    #[test]
    fn low_debounce_fails_validation() {
        let yaml = r#"
remote:
  repo: owner/repo
watch:
  - path: docs/
    include: ["*.md"]
sync:
  debounce_ms: 100
"#;
        let config: MdsyncConfig = serde_yaml::from_str(yaml).unwrap();
        let err = config.validate().unwrap_err();
        assert!(err.to_string().contains("debounce_ms must be >= 500"));
    }

    #[test]
    fn defaults_applied() {
        let yaml = r#"
remote:
  repo: owner/repo
watch:
  - path: docs/
"#;
        let config: MdsyncConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.remote.branch, "mdsync");
        assert_eq!(config.remote.auth, "system");
        assert_eq!(config.sync.debounce_ms, 3000);
        assert_eq!(config.sync.ref_check_interval_s, 5);
        assert_eq!(config.sync.commit_prefix, "mdsync:");
    }
}
