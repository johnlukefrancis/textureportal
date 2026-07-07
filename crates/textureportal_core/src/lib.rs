// Path: crates/textureportal_core/src/lib.rs
// Description: TexturePortal core crate exports.

pub mod analysis;
pub mod config;
pub mod core;
pub mod derive;
pub mod filters;
pub(crate) mod gpu;
pub mod io;
pub mod pack;
pub mod pipeline;
pub mod runtime_info;
mod time;

pub use config::detail_fidelity::{DetailBandRecord, DetailFidelityRecord};
pub use config::effective_intent::{
    BackendExecution, EffectiveSourceMode, EffectiveStructurePolarity, EffectiveSurfaceIntent,
    MaterialProfileValues, StructurePolarityCandidate,
};
pub use config::options::{
    ComputeBackend, ExplicitMetallicMask, MaterialProfileId, MaterialSemantics, PhysicalTileSpan,
    RoughnessPrior, SourceMode, StructurePolarity, SurfaceIntent,
};
pub use config::profiles::{
    material_profile_catalog, profile_defaults, MaterialProfileCatalogEntry,
    PROFILE_CATALOG_VERSION,
};
pub use config::quality::{
    ArtifactIntegrityRecord, ConfidenceRecord, DeriveQuality, MapStats, MaterialFidelityRecord,
    MaterialMetadataSidecar, NormalStats, QualityIssue, QualitySeverity, QualityVerdict,
    RendererWitnessRecord, MATERIAL_FIDELITY_BENCHMARK_VERSION,
};
pub use config::source_suitability::{
    MapSourceSuitability, SourceEvidenceMetric, SourceSuitabilityLevel, SourceSuitabilityReport,
};
pub use config::stats::{DeriveStats, DeriveTimings};
pub use io::error::{Result, TexturePortalError};
pub use pipeline::api::{derive_pbr_maps, DeriveOutput, OutputPaths};
pub use pipeline::memory::{derive_pbr_maps_memory, MemoryArtifact, MemoryDeriveOutput};
pub use pipeline::save::{save_pending, PendingSave};
pub use pipeline::session::{PipelineSession, SessionOutput};
pub use runtime_info::{
    core_build_info, gpu_adapter_report, rayon_thread_count, CoreBuildInfo, GpuRuntimeDiagnostics,
};
