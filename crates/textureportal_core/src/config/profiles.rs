// Path: crates/textureportal_core/src/config/profiles.rs
// Description: Rust-owned material profile catalog and defaults.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::options::{
    ComputeBackend, MaterialProfileId, MaterialSemantics, PhysicalTileSpan, RoughnessPrior,
    SourceMode, StructurePolarity, SurfaceIntent,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export_to = "textureportal_contract.d.ts")]
pub struct MaterialProfileCatalogEntry {
    pub id: MaterialProfileId,
    pub label: String,
    pub display: String,
    pub defaults: SurfaceIntent,
    pub fidelity_requires_confirmation: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct ProfileDefaults {
    pub tile_span_m: PhysicalTileSpan,
    pub relief_amplitude_m: f32,
    pub structure_polarity: StructurePolarity,
    pub ao_distance_m: f32,
    pub roughness_prior: RoughnessPrior,
    pub default_semantics: MaterialSemantics,
    pub fidelity_requires_confirmation: bool,
}

pub const PROFILE_CATALOG_VERSION: &str = "surface_profiles_v2";

pub fn profile_defaults(profile: MaterialProfileId) -> SurfaceIntent {
    let values = profile_values(profile);
    SurfaceIntent {
        source_mode: SourceMode::Albedo,
        material_profile: profile,
        material_semantics: values.default_semantics,
        tile_span_m: values.tile_span_m,
        relief_amplitude_m: values.relief_amplitude_m,
        structure_polarity: values.structure_polarity,
        ao_distance_m: values.ao_distance_m,
        roughness_prior: values.roughness_prior,
        metallic_mask: None,
        compute_backend: ComputeBackend::Auto,
    }
}

pub fn material_profile_catalog() -> Vec<MaterialProfileCatalogEntry> {
    catalog_rows()
        .iter()
        .map(|row| MaterialProfileCatalogEntry {
            id: row.id,
            label: row.label.to_string(),
            display: row.display.to_string(),
            defaults: profile_defaults(row.id),
            fidelity_requires_confirmation: profile_values(row.id).fidelity_requires_confirmation,
        })
        .collect()
}

pub fn profile_values(profile: MaterialProfileId) -> ProfileDefaults {
    match profile {
        MaterialProfileId::UnclassifiedGeneric => ProfileDefaults {
            tile_span_m: PhysicalTileSpan { x_m: 1.0, y_m: 1.0 },
            relief_amplitude_m: 0.014,
            structure_polarity: StructurePolarity::Auto,
            ao_distance_m: 0.035,
            roughness_prior: RoughnessPrior {
                baseline: 0.65,
                variation: 0.08,
            },
            default_semantics: MaterialSemantics::Dielectric,
            fidelity_requires_confirmation: true,
        },
        MaterialProfileId::DryBark => ProfileDefaults {
            tile_span_m: PhysicalTileSpan { x_m: 1.2, y_m: 1.2 },
            relief_amplitude_m: 0.035,
            structure_polarity: StructurePolarity::DarkIsHigh,
            ao_distance_m: 0.055,
            roughness_prior: RoughnessPrior {
                baseline: 0.78,
                variation: 0.16,
            },
            default_semantics: MaterialSemantics::Dielectric,
            fidelity_requires_confirmation: false,
        },
        MaterialProfileId::DryWood => ProfileDefaults {
            tile_span_m: PhysicalTileSpan { x_m: 1.0, y_m: 1.0 },
            relief_amplitude_m: 0.018,
            structure_polarity: StructurePolarity::LightIsHigh,
            ao_distance_m: 0.035,
            roughness_prior: RoughnessPrior {
                baseline: 0.64,
                variation: 0.12,
            },
            default_semantics: MaterialSemantics::Dielectric,
            fidelity_requires_confirmation: false,
        },
        MaterialProfileId::MatteStone | MaterialProfileId::MatteGround => ProfileDefaults {
            tile_span_m: PhysicalTileSpan { x_m: 1.0, y_m: 1.0 },
            relief_amplitude_m: 0.025,
            structure_polarity: StructurePolarity::LightIsHigh,
            ao_distance_m: 0.05,
            roughness_prior: RoughnessPrior {
                baseline: 0.74,
                variation: 0.14,
            },
            default_semantics: MaterialSemantics::Dielectric,
            fidelity_requires_confirmation: false,
        },
        MaterialProfileId::SatinPlastic => ProfileDefaults {
            tile_span_m: PhysicalTileSpan {
                x_m: 0.35,
                y_m: 0.35,
            },
            relief_amplitude_m: 0.004,
            structure_polarity: StructurePolarity::LightIsHigh,
            ao_distance_m: 0.01,
            roughness_prior: RoughnessPrior {
                baseline: 0.42,
                variation: 0.05,
            },
            default_semantics: MaterialSemantics::Dielectric,
            fidelity_requires_confirmation: false,
        },
        MaterialProfileId::CleanMetal => ProfileDefaults {
            tile_span_m: PhysicalTileSpan {
                x_m: 0.35,
                y_m: 0.35,
            },
            relief_amplitude_m: 0.003,
            structure_polarity: StructurePolarity::LightIsHigh,
            ao_distance_m: 0.008,
            roughness_prior: RoughnessPrior {
                baseline: 0.28,
                variation: 0.05,
            },
            default_semantics: MaterialSemantics::Conductor,
            fidelity_requires_confirmation: false,
        },
    }
}

struct CatalogRow {
    id: MaterialProfileId,
    label: &'static str,
    display: &'static str,
}

fn catalog_rows() -> &'static [CatalogRow] {
    &[
        CatalogRow {
            id: MaterialProfileId::UnclassifiedGeneric,
            label: "Generic",
            display: "Generic",
        },
        CatalogRow {
            id: MaterialProfileId::DryBark,
            label: "Dry Bark",
            display: "Bark",
        },
        CatalogRow {
            id: MaterialProfileId::DryWood,
            label: "Dry Wood",
            display: "Wood",
        },
        CatalogRow {
            id: MaterialProfileId::MatteStone,
            label: "Matte Stone",
            display: "Stone",
        },
        CatalogRow {
            id: MaterialProfileId::MatteGround,
            label: "Matte Ground",
            display: "Ground",
        },
        CatalogRow {
            id: MaterialProfileId::SatinPlastic,
            label: "Satin Plastic",
            display: "Plastic",
        },
        CatalogRow {
            id: MaterialProfileId::CleanMetal,
            label: "Clean Metal",
            display: "Metal",
        },
    ]
}
