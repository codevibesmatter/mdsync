use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum MdsyncError {
    #[error("config error: {0}")]
    Config(String),

    #[error("git error: {0}")]
    Git(#[from] git2::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("sync conflict in {files:?}")]
    Conflict { files: Vec<PathBuf> },

    #[error("network error: {0}")]
    Network(String),

    #[error("hash store corrupted, performing full re-sync")]
    HashStoreCorrupted,

    #[error("remote branch '{branch}' not found, recreating")]
    RemoteBranchMissing { branch: String },
}
