# 🔐 Secure File Watcher

A high-performance file integrity monitoring system written in Rust that watches file hashes for tampering. This project showcases systems-level file I/O, concurrency, and memory safety.

## Features

- **Real-time Monitoring**: Watches directories for file changes using efficient file system notifications
- **Hash-based Integrity**: Uses SHA-256 cryptographic hashing to detect file tampering
- **Concurrent Processing**: Leverages Tokio async runtime for high-performance concurrent operations
- **Safe & Efficient**: Built with Rust's memory safety guarantees and zero-cost abstractions
- **Persistent Storage**: Maintains a JSON database of file hashes for integrity verification
- **User-friendly Output**: Color-coded console output for easy monitoring

## Technical Highlights

This project demonstrates:

- **Systems Programming**: Direct file I/O operations and file system watching
- **Concurrency**: Async/await patterns with Tokio for handling multiple file events
- **Cryptography**: SHA-256 hashing for tamper detection
- **Error Handling**: Comprehensive error handling with `anyhow` crate
- **Type Safety**: Strongly typed hash storage with serialization
- **Testing**: Unit tests for core functionality

## Installation

### Prerequisites

- Rust 1.70 or later
- Cargo (comes with Rust)

### Building from Source

```bash
# Clone the repository
git clone <repository-url>
cd secure-file-watcher

# Build the project
cargo build --release

# The binary will be in target/release/secure-file-watcher
```

## Usage

### Initialize Hash Database

Before monitoring, you need to initialize the hash database for your files:

```bash
# Initialize for current directory
cargo run -- --init

# Initialize for a specific directory
cargo run -- --watch-dir /path/to/watch --init

# Verbose output during initialization
cargo run -- --watch-dir /path/to/watch --init --verbose
```

### Start Monitoring

Once initialized, start the file watcher:

```bash
# Watch current directory
cargo run

# Watch a specific directory
cargo run -- --watch-dir /path/to/watch

# Use a custom database path
cargo run -- --watch-dir /path/to/watch --db-path /path/to/hashes.json

# Verbose mode
cargo run -- --watch-dir /path/to/watch --verbose
```

### Command Line Options

```
Options:
  -w, --watch-dir <WATCH_DIR>  Directory to watch for file changes [default: .]
  -d, --db-path <DB_PATH>      Path to store hash database [default: .file_hashes.json]
  -i, --init                   Initialize hash database for existing files
  -v, --verbose                Verbose output
  -h, --help                   Print help
  -V, --version                Print version
```

## How It Works

1. **Initialization Phase**:
   - Scans all files in the specified directory
   - Calculates SHA-256 hash for each file
   - Stores hashes in a JSON database

2. **Monitoring Phase**:
   - Uses `notify` crate to watch for file system events
   - Detects file creation, modification, and deletion
   - Calculates hash of changed files
   - Compares against stored hash
   - Alerts on tampering detection
   - Updates hash database

3. **Concurrency Model**:
   - File system watcher runs on a separate thread
   - Events are sent via async channel to Tokio runtime
   - Hash calculations and verification happen asynchronously
   - Thread-safe hash store protected by Mutex

## Architecture

```
src/
├── main.rs          # Entry point, CLI parsing, initialization
├── hash_store.rs    # Thread-safe hash storage with persistence
└── watcher.rs       # File system watching and integrity checking
```

### Key Components

- **HashStore**: Thread-safe storage for file hashes with JSON serialization
- **FileWatcher**: Async file system watcher with event handling
- **Hash Calculation**: SHA-256 cryptographic hashing of file contents

## Example Output

```
🔐 Secure File Watcher - File Integrity Monitor
==================================================

Initializing hash database for: /home/user/documents
  ✓ file1.txt
  ✓ file2.txt
  ✓ data.json

✓ Initialization complete!

Watching directory: /home/user/documents
Press Ctrl+C to stop...

➕ New file detected: file3.txt
✓ Verified: file1.txt

⚠️  TAMPERING DETECTED: file2.txt
   Expected: a3d7f8e2b1c9...
   Found:    f9e2c1b8a7d3...

➖ File removed: old_file.txt
```

## Security Considerations

- Uses SHA-256, a cryptographically secure hash function
- Detects any modification to file contents
- Hidden files (starting with `.`) are ignored by default
- Hash database itself is excluded from monitoring
- Thread-safe operations prevent race conditions

## Testing

Run the test suite:

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_calculate_file_hash
```

## Performance

- **Efficient**: Only recalculates hashes when files change
- **Scalable**: Async design handles many files concurrently
- **Low Overhead**: File system notifications prevent polling
- **Fast Hashing**: SHA-256 implementation optimized for performance

## Future Enhancements

- [ ] Support for multiple hash algorithms (SHA-512, BLAKE3)
- [ ] File exclusion patterns (glob support)
- [ ] Email/webhook notifications on tampering
- [ ] Scheduled integrity scans
- [ ] Incremental hashing for large files
- [ ] Compressed hash database
- [ ] Integration with system logging

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Author

**jusso-dev**

## Acknowledgments

- Built with [Rust](https://www.rust-lang.org/)
- File watching via [notify](https://github.com/notify-rs/notify)
- Async runtime by [Tokio](https://tokio.rs/)
- Hashing with [sha2](https://github.com/RustCrypto/hashes)
