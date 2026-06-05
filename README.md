# dupefind

CLI tool that finds duplicate files by SHA-256 content hash, with parallel scanning and an optional delete mode.

## Why this project

Demonstrates Rust patterns often discussed in systems-engineering interviews:

| Pattern | Where |
|---|---|
| Ownership + borrowing (`&Path`, moves) | `scanner.rs`, `hasher.rs` |
| `Result<T>` propagation with `?` | throughout |
| `anyhow::Result` for ergonomic error context | `main.rs` |
| `rayon` data-parallelism (`par_iter`) | `scanner.rs:find_duplicates` |
| Streaming SHA-256 without full-file allocation | `hasher.rs` |
| `clap::derive` for type-safe CLI args | `main.rs:Args` |
| `HashMap` grouping + early size-filter | `scanner.rs` (size pre-filter before hash) |
| `indicatif` progress bar | `scanner.rs` |

## Algorithm

1. Walk directory recursively (`walkdir`)
2. **Size pre-filter**: only hash files whose size is shared by ≥2 others — hashing is I/O-expensive
3. **Parallel hash**: `rayon` work-stealing pool hashes candidates concurrently
4. **Group by hash**: files with identical SHA-256 are duplicates
5. Sort groups by wasted space (largest first)

## Install & Run

```bash
# Install Rust: https://rustup.rs
cargo build --release

# Scan current directory
./target/release/dupefind

# Scan a specific folder, show only top 5 groups
./target/release/dupefind ~/Downloads --top 5

# Delete duplicates (keeps lexicographically first path per group)
./target/release/dupefind ~/Downloads --delete

# Ignore files smaller than 1 MB
./target/release/dupefind ~/Downloads --min-size 1048576
```

## Example output

```
Scanning "./test-data"  (min size: 1 B)

Found 2 group(s) — 4.5 MB wasted

  Group 1 [2.3 MB]  hash: 9f86d081884c
    [ keep ] ./test-data/photo.jpg
    [ dup  ] ./test-data/backup/photo.jpg
    [ dup  ] ./test-data/archive/photo-copy.jpg

  Group 2 [2.2 MB]  hash: a87ff679a2f3
    [ keep ] ./test-data/report.pdf
    [ dup  ] ./test-data/old/report.pdf
```
