// Path: crates/textureportal_core/examples/material_fidelity_evidence/pbr_corpus.rs
// Description: Tracked PBR corpus evidence runner for frozen producer baselines.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use textureportal_core::{derive_pbr_maps, MaterialMetadataSidecar};

use super::pbr_compact_metrics::{compact_metrics, CompactCaseMetrics};
use super::pbr_corpus_manifest::{intent_for_case, CorpusCase, CorpusManifest};
use super::pbr_corpus_stats::{decoded_stats_for_output, IndependentMapStats};

const MANIFEST_PATH: &str = "crates/textureportal_core/tests/fixtures/pbr_corpus/cases.json";
const MAPS: &[&str] = &[
    "BaseColor.png",
    "Height.png",
    "Normal.png",
    "AO.png",
    "Roughness.png",
    "Metallic.png",
    "ORM.png",
];

#[derive(Serialize)]
struct CorpusEvidenceSummary {
    schema: String,
    manifest_path: String,
    cases: Vec<CaseEvidenceSummary>,
    reproducibility: ReproducibilitySummary,
}

#[derive(Serialize)]
struct CaseEvidenceSummary {
    id: String,
    input: String,
    original_repo_path: String,
    source_hash_sha256: String,
    run_1_hashes: BTreeMap<String, String>,
    run_2_hashes: BTreeMap<String, String>,
    cpu_hashes_reproduced: bool,
    timings_ms: textureportal_core::DeriveTimings,
    band_decisions: textureportal_core::DetailFidelityRecord,
    compact_metrics: CompactCaseMetrics,
    independent_stats_path: String,
    compact_metrics_path: String,
    sidecar_disagreements: Vec<String>,
}

#[derive(Serialize)]
struct ReproducibilitySummary {
    cpu_map_hashes_match_second_run: bool,
    mismatches: Vec<String>,
}

pub fn run_pbr_corpus(output_root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let manifest_path = repo_path(MANIFEST_PATH)?;
    let manifest: CorpusManifest = serde_json::from_reader(fs::File::open(&manifest_path)?)?;
    let fixture_root = manifest_path
        .parent()
        .ok_or("manifest must have a parent directory")?;
    fs::create_dir_all(output_root)?;
    let compact_root = output_root.join("compact");
    fs::create_dir_all(&compact_root)?;
    copy_manifest(&manifest_path, &compact_root)?;

    let mut cases = Vec::new();
    let mut mismatches = Vec::new();
    for case in &manifest.cases {
        let run_1 = derive_case(case, fixture_root, output_root, "run_1")?;
        let run_2 = derive_case(case, fixture_root, output_root, "run_2")?;
        let case_match = run_1.hashes == run_2.hashes;
        if !case_match {
            mismatches.push(case.id.clone());
        }
        let compact_case = compact_root.join("cases").join(&case.id);
        fs::create_dir_all(&compact_case)?;
        copy_case_evidence(&run_1.output_dir, &compact_case)?;
        let stats_path = compact_case.join("independent_stats.json");
        let independent_stats = independent_stats(&run_1.output_dir, &run_1.hashes)?;
        let sidecar_disagreements = collect_disagreements(&independent_stats);
        write_json(&stats_path, &independent_stats)?;
        let metrics_path = compact_case.join("compact_metrics.json");
        let metrics = compact_metrics(
            &fixture_root.join(&case.input),
            &run_1.output_dir,
            &independent_stats,
            run_1.timings.clone(),
        )?;
        write_json(&metrics_path, &metrics)?;
        cases.push(CaseEvidenceSummary {
            id: case.id.clone(),
            input: case.input.clone(),
            original_repo_path: case.original_repo_path.clone(),
            source_hash_sha256: case.source_hash_sha256.clone(),
            run_1_hashes: run_1.hashes,
            run_2_hashes: run_2.hashes,
            cpu_hashes_reproduced: case_match,
            timings_ms: run_1.timings,
            band_decisions: run_1.detail_fidelity,
            compact_metrics: metrics,
            independent_stats_path: compact_relative(&stats_path, output_root),
            compact_metrics_path: compact_relative(&metrics_path, output_root),
            sidecar_disagreements,
        });
    }
    let reproduced = mismatches.is_empty();
    let summary = CorpusEvidenceSummary {
        schema: "textureportal_pbr_corpus_evidence_v1".to_string(),
        manifest_path: MANIFEST_PATH.to_string(),
        cases,
        reproducibility: ReproducibilitySummary {
            cpu_map_hashes_match_second_run: reproduced,
            mismatches,
        },
    };
    write_json(
        &output_root.join("pbr_corpus_evidence_summary.json"),
        &summary,
    )?;
    write_json(
        &compact_root.join("pbr_corpus_evidence_summary.json"),
        &summary,
    )?;
    if !reproduced {
        return Err("second CPU run produced different map hashes".into());
    }
    Ok(())
}

struct CaseRun {
    output_dir: PathBuf,
    hashes: BTreeMap<String, String>,
    timings: textureportal_core::DeriveTimings,
    detail_fidelity: textureportal_core::DetailFidelityRecord,
}

fn derive_case(
    case: &CorpusCase,
    fixture_root: &Path,
    output_root: &Path,
    run_name: &str,
) -> Result<CaseRun, Box<dyn std::error::Error>> {
    let input = fixture_root.join(&case.input);
    let output_dir = output_root
        .join(run_name)
        .join(format!("{}_Output", case.id));
    let result = derive_pbr_maps(&input, &output_dir, intent_for_case(case)?)?;
    super::write_visual_evidence(&output_dir)?;
    let hashes = map_hashes(&output_dir)?;
    Ok(CaseRun {
        output_dir,
        hashes,
        timings: result.stats.timings,
        detail_fidelity: result.stats.detail_fidelity,
    })
}

fn independent_stats(
    output_dir: &Path,
    hashes: &BTreeMap<String, String>,
) -> Result<Vec<IndependentMapStats>, Box<dyn std::error::Error>> {
    let sidecar: MaterialMetadataSidecar = serde_json::from_reader(fs::File::open(
        output_dir.join("TexturePortalMaterial.json"),
    )?)?;
    MAPS.iter()
        .map(|map| {
            decoded_stats_for_output(
                output_dir,
                map,
                &sidecar,
                hashes.get(*map).cloned().unwrap_or_default(),
            )
        })
        .collect()
}

fn map_hashes(output_dir: &Path) -> Result<BTreeMap<String, String>, Box<dyn std::error::Error>> {
    let mut hashes = BTreeMap::new();
    for map in MAPS {
        hashes.insert((*map).to_string(), file_hash_fnv64(&output_dir.join(map))?);
    }
    Ok(hashes)
}

fn file_hash_fnv64(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let mut file = fs::File::open(path)?;
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut buf = [0_u8; 8192];
    loop {
        let len = file.read(&mut buf)?;
        if len == 0 {
            break;
        }
        for byte in &buf[..len] {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x1000_0000_01b3);
        }
    }
    Ok(format!("{hash:016x}"))
}

fn copy_manifest(
    manifest_path: &Path,
    compact_root: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    fs::copy(manifest_path, compact_root.join("cases.json"))?;
    Ok(())
}

fn copy_case_evidence(src: &Path, dest: &Path) -> Result<(), Box<dyn std::error::Error>> {
    for file in [
        "TexturePortalMaterial.json",
        "BandDecisions.png",
        "contact_sheet.png",
    ] {
        fs::copy(src.join(file), dest.join(file))?;
    }
    Ok(())
}

fn collect_disagreements(stats: &[IndependentMapStats]) -> Vec<String> {
    stats
        .iter()
        .flat_map(|map| map.sidecar_disagreements.iter().cloned())
        .collect()
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), Box<dyn std::error::Error>> {
    let file = fs::File::create(path)?;
    serde_json::to_writer_pretty(file, value)?;
    Ok(())
}

fn repo_path(path: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let cwd = std::env::current_dir()?;
    for ancestor in cwd.ancestors() {
        let candidate = ancestor.join(path);
        if candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(format!("could not find repo path {path} from {}", cwd.display()).into())
}

fn compact_relative(path: &Path, output_root: &Path) -> String {
    path.strip_prefix(output_root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
