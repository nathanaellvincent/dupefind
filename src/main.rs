mod hasher;
mod scanner;

use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use colored::Colorize;

use scanner::{find_duplicates, format_size, wasted_space};

#[derive(Parser, Debug)]
#[command(
    name = "dupefind",
    version,
    about = "Find duplicate files by SHA-256 content hash",
    long_about = None
)]
struct Args {
    /// Directory to scan (defaults to current directory)
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Delete duplicates — keeps the lexicographically first path, removes the rest
    #[arg(long, short = 'd')]
    delete: bool,

    /// Minimum file size in bytes to consider
    #[arg(long, default_value = "1")]
    min_size: u64,

    /// Show only the top N groups (0 = all)
    #[arg(long, default_value = "0")]
    top: usize,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if !args.path.is_dir() {
        eprintln!("{} {:?} is not a directory", "error:".red().bold(), args.path);
        std::process::exit(1);
    }

    println!("{} {:?}  (min size: {})",
        "Scanning".cyan().bold(), args.path, format_size(args.min_size));

    let mut groups = find_duplicates(&args.path, args.min_size)?;

    if groups.is_empty() {
        println!("{}", "No duplicates found.".green());
        return Ok(());
    }

    if args.top > 0 {
        groups.truncate(args.top);
    }

    let wasted = wasted_space(&groups);

    println!("\n{} {} group(s) — {} wasted\n",
        "Found".yellow().bold(), groups.len(), format_size(wasted).red());

    for (i, group) in groups.iter().enumerate() {
        println!("  {} [{}]  hash: {}",
            format!("Group {}", i + 1).bold(),
            format_size(group.size).cyan(),
            &group.hash[..12]);

        let mut sorted_paths = group.paths.clone();
        sorted_paths.sort();

        for (j, path) in sorted_paths.iter().enumerate() {
            let label = if j == 0 { " keep ".green() } else { " dup  ".red() };
            println!("    [{}] {}", label, path.display());
        }

        if args.delete {
            for path in sorted_paths.iter().skip(1) {
                match fs::remove_file(path) {
                    Ok(_)  => println!("    {} {}", "deleted".red(), path.display()),
                    Err(e) => eprintln!("    {} {}: {}", "error".red(), path.display(), e),
                }
            }
        }
        println!();
    }

    if !args.delete && groups.iter().any(|g| g.paths.len() > 1) {
        println!("{}", "Run with --delete to remove duplicates (keeps first path per group)."
            .bright_black());
    }

    Ok(())
}
