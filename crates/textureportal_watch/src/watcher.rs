// Path: crates/textureportal_watch/src/watcher.rs
// Description: Watch directory for new files and organize.

use anyhow::{Context, Result};
use notify::{
    Config as NotifyConfig, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use crate::config::Config;
use crate::organizer::organize_file;

pub fn watch_directory(config: &Config, dry_run: bool) -> Result<()> {
    let (tx, rx) = channel();

    let mut watcher = RecommendedWatcher::new(
        move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                let _ = tx.send(event);
            }
        },
        NotifyConfig::default().with_poll_interval(Duration::from_secs(1)),
    )
    .context("Failed to create file watcher")?;

    watcher
        .watch(&config.watch_dir, RecursiveMode::NonRecursive)
        .with_context(|| format!("Failed to watch directory: {}", config.watch_dir.display()))?;

    println!("Watching: {}", config.watch_dir.display());
    println!("Output:   {}", config.output_dir.display());
    println!("Press Ctrl+C to stop\n");

    process_events(rx, config, dry_run)
}

fn process_events(rx: Receiver<Event>, config: &Config, dry_run: bool) -> Result<()> {
    while let Ok(event) = rx.recv() {
        handle_event(event, config, dry_run);
    }
    Ok(())
}

fn handle_event(event: Event, config: &Config, dry_run: bool) {
    let dominated = matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_));

    if !dominated {
        return;
    }

    for path in event.paths {
        if !path.is_file() {
            continue;
        }

        if !is_image_file(&path) {
            continue;
        }

        if let Err(e) = debounce_and_process(&path, config, dry_run) {
            eprintln!("Error processing {}: {}", path.display(), e);
        }
    }
}

fn is_image_file(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp")
}

fn debounce_and_process(path: &Path, config: &Config, dry_run: bool) -> Result<()> {
    std::thread::sleep(Duration::from_millis(500));

    if !path.exists() {
        return Ok(());
    }

    match organize_file(path, config, dry_run) {
        Ok(true) => {}
        Ok(false) => {
            println!("Skipped (not Midjourney format): {}", path.display());
        }
        Err(e) => {
            eprintln!("Failed to organize {}: {}", path.display(), e);
        }
    }

    Ok(())
}
