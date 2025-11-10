use anyhow::{Context, Result};
use clap::Parser;
use colored::Colorize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

mod hash_store;
mod watcher;

use hash_store::HashStore;
use watcher::FileWatcher;

/// Secure File Watcher - Monitors file integrity by tracking SHA-256 hashes
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Directory to watch for file changes
    #[arg(short, long, default_value = ".")]
    watch_dir: PathBuf,

    /// Path to store hash database
    #[arg(short, long, default_value = ".file_hashes.json")]
    db_path: PathBuf,

    /// Initialize hash database for existing files
    #[arg(short, long, default_value_t = false)]
    init: bool,

    /// Verbose output
    #[arg(short, long, default_value_t = false)]
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    println!(
        "{}",
        "🔐 Secure File Watcher - File Integrity Monitor".bright_cyan().bold()
    );
    println!("{}", "=".repeat(50).bright_cyan());

    // Initialize hash store
    let mut hash_store = HashStore::load_or_create(&args.db_path)
        .context("Failed to load hash store")?;

    // Initialize mode: scan all files and store their hashes
    if args.init {
        println!(
            "\n{} {}",
            "Initializing hash database for:".bright_yellow(),
            args.watch_dir.display()
        );
        initialize_hashes(&args.watch_dir, &mut hash_store, args.verbose)?;
        hash_store.save(&args.db_path)
            .context("Failed to save hash store")?;
        println!("\n{}", "✓ Initialization complete!".bright_green().bold());
        return Ok(());
    }

    // Start file watcher
    let hash_store = Arc::new(Mutex::new(hash_store));
    let db_path = args.db_path.clone();

    println!(
        "\n{} {}",
        "Watching directory:".bright_yellow(),
        args.watch_dir.display()
    );
    println!("{}", "Press Ctrl+C to stop...\n".bright_black());

    let mut file_watcher = FileWatcher::new(
        args.watch_dir,
        hash_store.clone(),
        db_path,
        args.verbose,
    )?;

    file_watcher.watch().await?;

    Ok(())
}

/// Initialize hashes for all files in the directory
fn initialize_hashes(dir: &Path, hash_store: &mut HashStore, verbose: bool) -> Result<()> {
    let entries = fs::read_dir(dir)
        .context(format!("Failed to read directory: {}", dir.display()))?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if let Some(file_name) = path.file_name() {
                // Skip hidden files and the hash database
                if file_name.to_string_lossy().starts_with('.') {
                    continue;
                }
            }

            match calculate_file_hash(&path) {
                Ok(hash) => {
                    hash_store.update(path.clone(), hash.clone());
                    if verbose {
                        println!(
                            "  {} {} {}",
                            "✓".bright_green(),
                            path.display(),
                            format!("[{}]", &hash[..16]).bright_black()
                        );
                    } else {
                        println!("  {} {}", "✓".bright_green(), path.display());
                    }
                }
                Err(e) => {
                    eprintln!(
                        "  {} {} {}",
                        "✗".bright_red(),
                        path.display(),
                        format!("({})", e).bright_red()
                    );
                }
            }
        } else if path.is_dir() {
            // Recursively process subdirectories
            initialize_hashes(&path, hash_store, verbose)?;
        }
    }

    Ok(())
}

/// Calculate SHA-256 hash of a file
fn calculate_file_hash(path: &Path) -> Result<String> {
    let contents = fs::read(path)
        .context(format!("Failed to read file: {}", path.display()))?;

    let mut hasher = Sha256::new();
    hasher.update(&contents);
    let result = hasher.finalize();

    Ok(format!("{:x}", result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_calculate_file_hash() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "test content").unwrap();

        let hash = calculate_file_hash(temp_file.path()).unwrap();
        assert_eq!(hash.len(), 64); // SHA-256 produces 64 hex characters
    }

    #[test]
    fn test_hash_consistency() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "consistent content").unwrap();

        let hash1 = calculate_file_hash(temp_file.path()).unwrap();
        let hash2 = calculate_file_hash(temp_file.path()).unwrap();

        assert_eq!(hash1, hash2);
    }
}
