use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Thread-safe storage for file hashes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HashStore {
    /// Map of file paths to their SHA-256 hashes
    hashes: HashMap<PathBuf, FileHash>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHash {
    pub hash: String,
    pub last_checked: String,
}

impl HashStore {
    /// Create a new empty hash store
    pub fn new() -> Self {
        Self {
            hashes: HashMap::new(),
        }
    }

    /// Load hash store from file or create new if it doesn't exist
    pub fn load_or_create(path: &Path) -> Result<Self> {
        if path.exists() {
            let contents = fs::read_to_string(path)
                .context("Failed to read hash store file")?;
            let store: HashStore = serde_json::from_str(&contents)
                .context("Failed to parse hash store JSON")?;
            Ok(store)
        } else {
            Ok(Self::new())
        }
    }

    /// Save hash store to file
    pub fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(&self)
            .context("Failed to serialize hash store")?;
        fs::write(path, json)
            .context("Failed to write hash store file")?;
        Ok(())
    }

    /// Update or insert a file hash
    pub fn update(&mut self, path: PathBuf, hash: String) {
        let file_hash = FileHash {
            hash,
            last_checked: chrono::Local::now().to_rfc3339(),
        };
        self.hashes.insert(path, file_hash);
    }

    /// Get the stored hash for a file
    pub fn get(&self, path: &Path) -> Option<&FileHash> {
        self.hashes.get(path)
    }

    /// Remove a file from the hash store
    pub fn remove(&mut self, path: &Path) -> Option<FileHash> {
        self.hashes.remove(path)
    }

    /// Check if a file is being tracked
    pub fn contains(&self, path: &Path) -> bool {
        self.hashes.contains_key(path)
    }

    /// Get the number of tracked files
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.hashes.len()
    }

    /// Check if the store is empty
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.hashes.is_empty()
    }
}

impl Default for HashStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_store_operations() {
        let mut store = HashStore::new();
        let path = PathBuf::from("/test/file.txt");
        let hash = "abc123".to_string();

        // Test insert
        store.update(path.clone(), hash.clone());
        assert!(store.contains(&path));
        assert_eq!(store.len(), 1);

        // Test get
        let stored = store.get(&path).unwrap();
        assert_eq!(stored.hash, hash);

        // Test remove
        let removed = store.remove(&path);
        assert!(removed.is_some());
        assert!(!store.contains(&path));
        assert_eq!(store.len(), 0);
    }
}
