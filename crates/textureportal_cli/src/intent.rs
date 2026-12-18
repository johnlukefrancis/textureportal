use std::io::Read;

use anyhow::{bail, Context, Result};
use textureportal_core::{
    profile_defaults, ComputeBackend, DeriveEngine, ExplicitMetallicMask, MaterialProfileId,
    MaterialSemantics, SourceMode, StructurePolarity, SurfaceIntent,
};

use crate::args::{
    ComputeBackendArg, DeriveArgs, DeriveEngineArg, MaterialProfileArg, MaterialSemanticsArg,
    SourceModeArg, StructurePolarityArg,
};

pub fn resolve_intent(args: &DeriveArgs) -> Result<SurfaceIntent> {
    if let Some(path) = &args.intent_json {
        if args.has_intent_flags() {
            bail!("--intent-json cannot be combined with individual SurfaceIntent flags");
        }
        return read_intent_json(path);
    }

    let mut intent = args
        .profile
        .map(|profile| profile_defaults(profile.into()))
        .unwrap_or_default();

    if let Some(source) = args.source {
        intent.source_mode = source.into();
    }
    if let Some(semantics) = args.semantics {
        intent.material_semantics = semantics.into();
    }
    if let Some(span) = args.tile_span_m {
        intent.tile_span_m.x_m = span;
        intent.tile_span_m.y_m = span;
    }
    if let Some(span) = args.tile_span_x_m {
        intent.tile_span_m.x_m = span;
    }
    if let Some(span) = args.tile_span_y_m {
        intent.tile_span_m.y_m = span;
    }
    if let Some(relief) = args.relief_m {
        intent.relief_amplitude_m = relief;
    }
    if let Some(distance) = args.ao_distance_m {
        intent.ao_distance_m = distance;
    }
    if let Some(roughness) = args.roughness {
        intent.roughness_prior.baseline = roughness;
    }
    if let Some(variation) = args.roughness_variation {
        intent.roughness_prior.variation = variation;
    }
    if let Some(polarity) = args.polarity {
        intent.structure_polarity = polarity.into();
    }
    if let Some(backend) = args.backend {
        intent.compute_backend = backend.into();
    }
    if let Some(engine) = args.engine {
        intent.engine = engine.into();
    }
    if let Some(mask) = &args.metallic_mask {
        intent.metallic_mask = Some(ExplicitMetallicMask {
            path: mask.to_string_lossy().to_string(),
            white_is_metal: args.metallic_mask_white_is_metal,
        });
    }

    Ok(intent)
}

fn read_intent_json(path: &str) -> Result<SurfaceIntent> {
    let mut content = String::new();
    if path == "-" {
        std::io::stdin()
            .read_to_string(&mut content)
            .context("failed to read SurfaceIntent JSON from stdin")?;
    } else {
        content = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read SurfaceIntent JSON from {path}"))?;
    }
    serde_json::from_str(&content).context("failed to parse SurfaceIntent JSON")
}

impl From<SourceModeArg> for SourceMode {
    fn from(value: SourceModeArg) -> Self {
        match value {
            SourceModeArg::Albedo => Self::Albedo,
            SourceModeArg::LitCapture => Self::LitCapture,
            SourceModeArg::Auto => Self::Auto,
        }
    }
}

impl From<MaterialProfileArg> for MaterialProfileId {
    fn from(value: MaterialProfileArg) -> Self {
        match value {
            MaterialProfileArg::UnclassifiedGeneric => Self::UnclassifiedGeneric,
            MaterialProfileArg::DryBark => Self::DryBark,
            MaterialProfileArg::DryWood => Self::DryWood,
            MaterialProfileArg::MatteStone => Self::MatteStone,
            MaterialProfileArg::MatteGround => Self::MatteGround,
            MaterialProfileArg::SatinPlastic => Self::SatinPlastic,
            MaterialProfileArg::CleanMetal => Self::CleanMetal,
        }
    }
}

impl From<MaterialSemanticsArg> for MaterialSemantics {
    fn from(value: MaterialSemanticsArg) -> Self {
        match value {
            MaterialSemanticsArg::Dielectric => Self::Dielectric,
            MaterialSemanticsArg::Conductor => Self::Conductor,
            MaterialSemanticsArg::Mixed => Self::Mixed,
        }
    }
}

impl From<StructurePolarityArg> for StructurePolarity {
    fn from(value: StructurePolarityArg) -> Self {
        match value {
            StructurePolarityArg::LightIsHigh => Self::LightIsHigh,
            StructurePolarityArg::DarkIsHigh => Self::DarkIsHigh,
            StructurePolarityArg::Auto => Self::Auto,
        }
    }
}

impl From<ComputeBackendArg> for ComputeBackend {
    fn from(value: ComputeBackendArg) -> Self {
        match value {
            ComputeBackendArg::Auto => Self::Auto,
            ComputeBackendArg::Cpu => Self::Cpu,
            ComputeBackendArg::Gpu => Self::Gpu,
        }
    }
}

impl From<DeriveEngineArg> for DeriveEngine {
    fn from(value: DeriveEngineArg) -> Self {
        match value {
            DeriveEngineArg::Auto => Self::Auto,
            DeriveEngineArg::Neural => Self::Neural,
            DeriveEngineArg::Algorithmic => Self::Algorithmic,
        }
    }
}
