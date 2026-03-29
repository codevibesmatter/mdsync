use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Content hash store — tracks SHA-256 hashes of synced files to prevent loops.
#[derive(Debug, Default)]
pub struct HashStore {
    hashes: HashMap<PathBuf, String>,
    path: PathBuf,
}

impl HashStore {
    /// Load hash store from disk. If file is corrupted, returns empty store.
    pub fn load(mdsync_dir: &Path) -> Self {
        let path = mdsync_dir.join("hashes.json");
        let hashes = match std::fs::read_to_string(&path) {
            Ok(contents) => match serde_json::from_str(&contents) {
                Ok(h) => h,
                Err(e) => {
                    tracing::warn!("hash store corrupted, will re-sync all files: {e}");
                    HashMap::new()
                }
            },
            Err(_) => HashMap::new(),
        };
        Self { hashes, path }
    }

    /// Compute SHA-256 hash of file contents.
    pub fn compute_hash(content: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(content);
        format!("{:x}", hasher.finalize())
    }

    /// Check if a file has changed since last sync.
    pub fn has_changed(&self, rel_path: &Path, content: &[u8]) -> bool {
        let new_hash = Self::compute_hash(content);
        match self.hashes.get(rel_path) {
            Some(stored) => stored != &new_hash,
            None => true,
        }
    }

    /// Update the stored hash for a file.
    pub fn update(&mut self, rel_path: PathBuf, content: &[u8]) {
        let hash = Self::compute_hash(content);
        self.hashes.insert(rel_path, hash);
    }

    /// Remove a file's hash entry (file was deleted).
    pub fn remove(&mut self, rel_path: &Path) {
        self.hashes.remove(rel_path);
    }

    /// Persist hash store to disk using atomic write (tmp + rename).
    pub fn save(&self) -> anyhow::Result<()> {
        let tmp_path = self.path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(&self.hashes)?;
        std::fs::write(&tmp_path, &json)?;
        std::fs::rename(&tmp_path, &self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn hash_computation() {
        let hash = HashStore::compute_hash(b"hello world");
        assert_eq!(hash.len(), 64); // SHA-256 hex string
    }

    #[test]
    fn unchanged_file_detected() {
        let mut store = HashStore::default();
        let path = PathBuf::from("docs/test.md");
        let content = b"# Test\nSome content";
        store.update(path.clone(), content);
        assert!(!store.has_changed(&path, content));
    }

    #[test]
    fn changed_file_detected() {
        let mut store = HashStore::default();
        let path = PathBuf::from("docs/test.md");
        store.update(path.clone(), b"original");
        assert!(store.has_changed(&path, b"modified"));
    }

    #[test]
    fn new_file_is_changed() {
        let store = HashStore::default();
        let path = PathBuf::from("docs/new.md");
        assert!(store.has_changed(&path, b"content"));
    }

    #[test]
    fn removed_file() {
        let mut store = HashStore::default();
        let path = PathBuf::from("docs/test.md");
        store.update(path.clone(), b"content");
        store.remove(&path);
        assert!(store.has_changed(&path, b"content"));
    }
}
