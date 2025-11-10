use anyhow::{Context, Result};
use colored::Colorize;
use notify::{Event, EventKind, RecursiveMode, Watcher};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use crate::hash_store::HashStore;

/// File watcher that monitors for tampering
pub struct FileWatcher {
    watch_dir: PathBuf,
    hash_store: Arc<Mutex<HashStore>>,
    db_path: PathBuf,
    verbose: bool,
}

impl FileWatcher {
    /// Create a new file watcher
    pub fn new(
        watch_dir: PathBuf,
        hash_store: Arc<Mutex<HashStore>>,
        db_path: PathBuf,
        verbose: bool,
    ) -> Result<Self> {
        Ok(Self {
            watch_dir,
            hash_store,
            db_path,
            verbose,
        })
    }

    /// Start watching for file changes
    pub async fn watch(&mut self) -> Result<()> {
        let (tx, mut rx) = mpsc::channel(100);
        let hash_store = self.hash_store.clone();
        let db_path = self.db_path.clone();
        let verbose = self.verbose;

        // Spawn async task to handle file events
        tokio::spawn(async move {
            while let Some(event) = rx.recv().await {
                if let Err(e) = Self::handle_event(event, &hash_store, &db_path, verbose).await {
                    eprintln!("{} {}", "Error handling event:".bright_red(), e);
                }
            }
        });

        // Create file system watcher
        let tx_clone = tx.clone();
        let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            match res {
                Ok(event) => {
                    // Send event to async handler
                    if let Err(e) = tx_clone.blocking_send(event) {
                        eprintln!("{} {}", "Failed to send event:".bright_red(), e);
                    }
                }
                Err(e) => eprintln!("{} {}", "Watch error:".bright_red(), e),
            }
        })
        .context("Failed to create file watcher")?;

        // Start watching the directory
        watcher
            .watch(&self.watch_dir, RecursiveMode::Recursive)
            .context("Failed to watch directory")?;

        // Keep the watcher alive
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
    }

    /// Handle a file system event
    async fn handle_event(
        event: Event,
        hash_store: &Arc<Mutex<HashStore>>,
        db_path: &Path,
        verbose: bool,
    ) -> Result<()> {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) => {
                for path in event.paths {
                    if path.is_file() && !Self::should_ignore(&path, db_path) {
                        Self::check_file_integrity(&path, hash_store, db_path, verbose).await?;
                    }
                }
            }
            EventKind::Remove(_) => {
                for path in event.paths {
                    if !Self::should_ignore(&path, db_path) {
                        Self::handle_file_removal(&path, hash_store, db_path, verbose).await?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Check if a file should be ignored
    fn should_ignore(path: &Path, db_path: &Path) -> bool {
        // Ignore hidden files and the hash database itself
        if let Some(file_name) = path.file_name() {
            let name = file_name.to_string_lossy();
            return name.starts_with('.') || path == db_path;
        }
        false
    }

    /// Check file integrity against stored hash
    async fn check_file_integrity(
        path: &Path,
        hash_store: &Arc<Mutex<HashStore>>,
        db_path: &Path,
        verbose: bool,
    ) -> Result<()> {
        let current_hash = Self::calculate_hash(path)?;

        let mut store = hash_store.lock().unwrap();

        if let Some(stored) = store.get(path) {
            if stored.hash != current_hash {
                // TAMPERING DETECTED!
                println!(
                    "\n{} {}",
                    "⚠️  TAMPERING DETECTED:".bright_red().bold(),
                    path.display()
                );
                println!(
                    "   {} {}",
                    "Expected:".bright_yellow(),
                    &stored.hash[..16]
                );
                println!(
                    "   {} {}",
                    "Found:   ".bright_yellow(),
                    &current_hash[..16]
                );
                println!();

                // Update to new hash
                store.update(path.to_path_buf(), current_hash);
            } else if verbose {
                println!(
                    "{} {} {}",
                    "✓".bright_green(),
                    "Verified:".bright_green(),
                    path.display()
                );
            }
        } else {
            // New file detected
            println!(
                "{} {} {}",
                "➕".bright_blue(),
                "New file detected:".bright_blue(),
                path.display()
            );
            store.update(path.to_path_buf(), current_hash);
        }

        // Save updated hash store
        drop(store); // Release lock before async operation
        let store = hash_store.lock().unwrap();
        store.save(db_path)?;

        Ok(())
    }

    /// Handle file removal
    async fn handle_file_removal(
        path: &Path,
        hash_store: &Arc<Mutex<HashStore>>,
        db_path: &Path,
        _verbose: bool,
    ) -> Result<()> {
        let mut store = hash_store.lock().unwrap();

        if store.contains(path) {
            store.remove(path);
            println!(
                "{} {} {}",
                "➖".bright_magenta(),
                "File removed:".bright_magenta(),
                path.display()
            );

            // Save updated hash store
            store.save(db_path)?;
        }

        Ok(())
    }

    /// Calculate SHA-256 hash of a file
    fn calculate_hash(path: &Path) -> Result<String> {
        let contents = fs::read(path)
            .context(format!("Failed to read file: {}", path.display()))?;

        let mut hasher = Sha256::new();
        hasher.update(&contents);
        let result = hasher.finalize();

        Ok(format!("{:x}", result))
    }
}
