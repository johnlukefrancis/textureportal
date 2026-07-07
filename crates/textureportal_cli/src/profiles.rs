// Path: crates/textureportal_cli/src/profiles.rs
// Description: Material profile catalog command.

use std::process::ExitCode;

use anyhow::Result;

use crate::args::ProfilesArgs;

pub fn run(args: ProfilesArgs) -> Result<ExitCode> {
    let catalog = textureportal_core::material_profile_catalog();
    if args.json {
        println!("{}", serde_json::to_string_pretty(&catalog)?);
    } else {
        for profile in catalog {
            println!("{:?}\t{}", profile.id, profile.label);
        }
    }
    Ok(ExitCode::SUCCESS)
}
