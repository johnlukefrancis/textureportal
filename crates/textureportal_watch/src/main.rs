// Path: crates/textureportal_watch/src/main.rs
// Description: CLI entry point for textureportal_watch.

mod categorizer;
mod config;
mod organizer;
mod parser;
mod watcher;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;

use config::Config;
use organizer::organize_directory;
use watcher::watch_directory;

const CONFIG_SEARCH_PATHS: &[&str] = &[
    "watch_config.toml",
    "crates/textureportal_watch/watch_config.toml",
];

#[derive(Parser, Debug)]
#[command(name = "textureportal_watch")]
#[command(about = "Watches for Midjourney downloads and organizes them by texture category")]
struct Args {
    /// Path to the config file (auto-detects if not specified)
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Process existing files once and exit (don't watch)
    #[arg(long)]
    once: bool,

    /// Show what would happen without making changes
    #[arg(long)]
    dry_run: bool,
}

fn find_config() -> Option<PathBuf> {
    for path in CONFIG_SEARCH_PATHS {
        let p = PathBuf::from(path);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn main() -> Result<()> {
    let args = Args::parse();

    let config_path = args
        .config
        .or_else(find_config)
        .context("No config file found. Create watch_config.toml or use -c <path>")?;

    println!("Using config: {}", config_path.display());
    let config = Config::load(&config_path)?;

    println!("TexturePortal Watch");
    println!("==================");

    if args.dry_run {
        println!("Mode: DRY RUN (no files will be moved)\n");
    }

    if args.once {
        run_once(&config, args.dry_run)
    } else {
        watch_directory(&config, args.dry_run)
    }
}

fn run_once(config: &Config, dry_run: bool) -> Result<()> {
    println!("Processing: {}", config.watch_dir.display());
    println!("Output:     {}\n", config.output_dir.display());

    let (organized, skipped) = organize_directory(&config.watch_dir, config, dry_run)?;

    println!("\nComplete!");
    println!("  Organized: {}", organized);
    println!("  Skipped:   {}", skipped);

    Ok(())
}
