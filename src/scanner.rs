use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use bytesize::ByteSize;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use walkdir::WalkDir;

use crate::hasher::sha256_file;

pub struct FileEntry {
    pub path: PathBuf,
    pub size: u64,
}

pub struct DuplicateGroup {
    pub hash: String,
    pub size: u64,
    pub paths: Vec<PathBuf>,
}

/// Walk `root`, collect all regular files above `min_size`, hash them in
/// parallel, and group by content hash.
pub fn find_duplicates(root: &Path, min_size: u64) -> Result<Vec<DuplicateGroup>> {
    let files = collect_files(root, min_size)?;

    // Size-based pre-filter: hashing is expensive — skip unique sizes early
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for f in files {
        by_size.entry(f.size).or_default().push(f.path);
    }
    let candidates: Vec<(u64, Vec<PathBuf>)> = by_size
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .collect();

    let total: usize = candidates.iter().map(|(_, v)| v.len()).sum();
    let pb = ProgressBar::new(total as u64);
    pb.set_style(
        ProgressStyle::with_template("[{elapsed_precise}] {bar:40} {pos}/{len} files hashed")?
            .progress_chars("=> "),
    );

    // Hash candidate files in parallel (rayon work-stealing pool)
    let mut by_hash: HashMap<String, (u64, Vec<PathBuf>)> = HashMap::new();
    for (size, paths) in candidates {
        let hashed: Vec<(String, PathBuf)> = paths
            .into_par_iter()
            .filter_map(|p| {
                let h = sha256_file(&p).ok()?;
                pb.inc(1);
                Some((h, p))
            })
            .collect();

        for (hash, path) in hashed {
            by_hash.entry(hash).or_insert_with(|| (size, Vec::new())).1.push(path);
        }
    }

    pb.finish_and_clear();

    let mut groups: Vec<DuplicateGroup> = by_hash
        .into_iter()
        .filter(|(_, (_, paths))| paths.len() > 1)
        .map(|(hash, (size, paths))| DuplicateGroup { hash, size, paths })
        .collect();

    groups.sort_by(|a, b| b.size.cmp(&a.size)); // largest files first
    Ok(groups)
}

/// Recursively walk `root` and return metadata for regular files >= `min_size`.
fn collect_files(root: &Path, min_size: u64) -> Result<Vec<FileEntry>> {
    let entries: Vec<FileEntry> = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            let size = meta.len();
            if size < min_size { return None; }
            Some(FileEntry { path: e.into_path(), size })
        })
        .collect();
    Ok(entries)
}

pub fn wasted_space(groups: &[DuplicateGroup]) -> u64 {
    groups.iter().map(|g| g.size * (g.paths.len() as u64 - 1)).sum()
}

pub fn format_size(bytes: u64) -> String {
    ByteSize(bytes).to_string()
}
