// Path: crates/textureportal_cli/src/args.rs
// Description: Clap argument contract for textureportal-cli.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "textureportal-cli")]
#[command(about = "Derive TexturePortal PBR textures without the desktop app UI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Derive PBR maps from one image or every image in a directory.
    Derive(DeriveArgs),
    /// Print the Rust-owned material profile catalog.
    Profiles(ProfilesArgs),
}

#[derive(Args, Debug)]
pub struct ProfilesArgs {
    /// Emit machine-readable JSON.
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct DeriveArgs {
    /// Input image or directory containing images.
    pub input: PathBuf,

    /// Output root. Each input writes to <root>/<input_stem>_Output/.
    #[arg(long)]
    pub output_root: Option<PathBuf>,

    /// Exact output directory for a single input file.
    #[arg(long)]
    pub output_dir: Option<PathBuf>,

    /// Read a complete SurfaceIntent JSON object from a path, or '-' for stdin.
    #[arg(long)]
    pub intent_json: Option<String>,

    /// Emit only final machine-readable JSON to stdout.
    #[arg(long)]
    pub json: bool,

    /// Directory for CLI NDJSON logs. Defaults to TEXTUREPORTAL_LOG_DIR or ./logs.
    #[arg(long)]
    pub log_dir: Option<PathBuf>,

    #[arg(long)]
    pub source: Option<SourceModeArg>,
    #[arg(long)]
    pub profile: Option<MaterialProfileArg>,
    #[arg(long)]
    pub semantics: Option<MaterialSemanticsArg>,
    #[arg(long)]
    pub tile_span_m: Option<f32>,
    #[arg(long)]
    pub tile_span_x_m: Option<f32>,
    #[arg(long)]
    pub tile_span_y_m: Option<f32>,
    #[arg(long)]
    pub relief_m: Option<f32>,
    #[arg(long)]
    pub ao_distance_m: Option<f32>,
    #[arg(long)]
    pub roughness: Option<f32>,
    #[arg(long)]
    pub roughness_variation: Option<f32>,
    #[arg(long)]
    pub polarity: Option<StructurePolarityArg>,
    #[arg(long)]
    pub backend: Option<ComputeBackendArg>,
    #[arg(long)]
    pub metallic_mask: Option<PathBuf>,
    #[arg(long)]
    pub metallic_mask_white_is_metal: bool,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
#[clap(rename_all = "snake_case")]
pub enum SourceModeArg {
    Albedo,
    LitCapture,
    Auto,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
#[clap(rename_all = "snake_case")]
pub enum MaterialProfileArg {
    UnclassifiedGeneric,
    DryBark,
    DryWood,
    MatteStone,
    MatteGround,
    SatinPlastic,
    CleanMetal,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
#[clap(rename_all = "snake_case")]
pub enum MaterialSemanticsArg {
    Dielectric,
    Conductor,
    Mixed,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
#[clap(rename_all = "snake_case")]
pub enum StructurePolarityArg {
    LightIsHigh,
    DarkIsHigh,
    Auto,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
#[clap(rename_all = "snake_case")]
pub enum ComputeBackendArg {
    Auto,
    Cpu,
    Gpu,
}

impl DeriveArgs {
    pub fn has_intent_flags(&self) -> bool {
        self.source.is_some()
            || self.profile.is_some()
            || self.semantics.is_some()
            || self.tile_span_m.is_some()
            || self.tile_span_x_m.is_some()
            || self.tile_span_y_m.is_some()
            || self.relief_m.is_some()
            || self.ao_distance_m.is_some()
            || self.roughness.is_some()
            || self.roughness_variation.is_some()
            || self.polarity.is_some()
            || self.backend.is_some()
            || self.metallic_mask.is_some()
            || self.metallic_mask_white_is_metal
    }
}
