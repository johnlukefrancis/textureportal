// Path: crates/textureportal_cli/src/main.rs
// Description: Headless TexturePortal CLI entry point.

mod args;
mod derive_cmd;
mod intent;
mod logger;
mod profiles;

use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;

use args::{Cli, Command};

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("textureportal-cli: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode> {
    match Cli::parse().command {
        Command::Derive(args) => derive_cmd::run(args),
        Command::Profiles(args) => profiles::run(args),
    }
}
