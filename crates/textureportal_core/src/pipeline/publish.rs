// Path: crates/textureportal_core/src/pipeline/publish.rs
// Description: Staged output publish and rollback helpers.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::io::error::{Result, TexturePortalError};
use crate::pipeline::api::OutputPaths;

pub(crate) fn stage_dir_for(paths: &OutputPaths) -> Result<PathBuf> {
    sibling_work_dir(paths, ".textureportal_staging")
}

pub(crate) fn paths_in_dir(paths: &OutputPaths, dir: &Path) -> Result<OutputPaths> {
    Ok(OutputPaths {
        base_color: path_in_dir(&paths.base_color, dir)?,
        normal: path_in_dir(&paths.normal, dir)?,
        ao: path_in_dir(&paths.ao, dir)?,
        roughness: path_in_dir(&paths.roughness, dir)?,
        metallic: path_in_dir(&paths.metallic, dir)?,
        orm: path_in_dir(&paths.orm, dir)?,
        height: path_in_dir(&paths.height, dir)?,
        metadata: path_in_dir(&paths.metadata, dir)?,
    })
}

pub(crate) fn publish_staged_files(
    stage_paths: &OutputPaths,
    final_paths: &OutputPaths,
) -> Result<()> {
    let backup_dir = sibling_work_dir(final_paths, ".textureportal_backup")?;
    std::fs::create_dir(&backup_dir)?;
    let stage = ordered_paths(stage_paths);
    let final_files = ordered_paths(final_paths);
    let mut backups: Vec<(PathBuf, PathBuf)> = Vec::new();
    for final_path in final_files {
        if final_path.exists() {
            let backup_path = path_in_dir(final_path, &backup_dir)?;
            if let Err(err) = std::fs::rename(final_path, &backup_path) {
                rollback_publish(&[], &backups);
                let _ = std::fs::remove_dir_all(&backup_dir);
                return Err(TexturePortalError::from(err));
            }
            backups.push((backup_path, final_path.clone()));
        }
    }

    let mut moved_finals = Vec::new();
    for (stage_path, final_path) in stage.iter().zip(ordered_paths(final_paths).iter()) {
        if let Err(err) = std::fs::rename(*stage_path, *final_path) {
            rollback_publish(&moved_finals, &backups);
            let _ = std::fs::remove_dir_all(&backup_dir);
            return Err(TexturePortalError::from(err));
        }
        moved_finals.push((*final_path).clone());
    }

    std::fs::remove_dir_all(&backup_dir).map_err(TexturePortalError::from)
}

fn sibling_work_dir(paths: &OutputPaths, prefix: &str) -> Result<PathBuf> {
    let parent = paths.metadata.parent().ok_or_else(|| {
        TexturePortalError::InvalidInput("output metadata path has no parent directory".into())
    })?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|err| TexturePortalError::InvalidInput(format!("system clock error: {err}")))?;
    Ok(parent.join(format!(
        "{prefix}_{}_{}",
        std::process::id(),
        now.as_nanos()
    )))
}

fn path_in_dir(path: &Path, dir: &Path) -> Result<PathBuf> {
    let filename = path.file_name().ok_or_else(|| {
        TexturePortalError::InvalidInput(format!("output path has no filename: {}", path.display()))
    })?;
    Ok(dir.join(filename))
}

fn rollback_publish(moved_finals: &[PathBuf], backups: &[(PathBuf, PathBuf)]) {
    for final_path in moved_finals.iter().rev() {
        let _ = std::fs::remove_file(final_path);
    }
    for (backup_path, final_path) in backups.iter().rev() {
        let _ = std::fs::rename(backup_path, final_path);
    }
}

fn ordered_paths(paths: &OutputPaths) -> [&PathBuf; 8] {
    [
        &paths.base_color,
        &paths.normal,
        &paths.ao,
        &paths.roughness,
        &paths.metallic,
        &paths.orm,
        &paths.height,
        &paths.metadata,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_temp_dir(label: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time")
            .as_nanos();
        dir.push(format!("textureportal_publish_{label}_{nonce}"));
        dir
    }

    fn paths(dir: &Path) -> OutputPaths {
        OutputPaths {
            base_color: dir.join("BaseColor.png"),
            normal: dir.join("Normal.png"),
            ao: dir.join("AO.png"),
            roughness: dir.join("Roughness.png"),
            metallic: dir.join("Metallic.png"),
            orm: dir.join("ORM.png"),
            height: dir.join("Height.png"),
            metadata: dir.join("TexturePortalMaterial.json"),
        }
    }

    fn write_set(paths: &OutputPaths, marker: &str) {
        for path in ordered_paths(paths) {
            std::fs::write(path, marker).expect("write marker");
        }
    }

    #[test]
    fn publish_replaces_complete_set() {
        let temp = unique_temp_dir("replace");
        let stage_dir = temp.join("stage");
        let final_dir = temp.join("final");
        std::fs::create_dir_all(&stage_dir).expect("stage dir");
        std::fs::create_dir_all(&final_dir).expect("final dir");
        let stage = paths(&stage_dir);
        let final_paths = paths(&final_dir);
        write_set(&stage, "new");
        write_set(&final_paths, "old");

        publish_staged_files(&stage, &final_paths).expect("publish");

        for path in ordered_paths(&final_paths) {
            assert_eq!(std::fs::read_to_string(path).expect("read final"), "new");
        }
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn failed_publish_restores_previous_complete_set() {
        let temp = unique_temp_dir("rollback");
        let stage_dir = temp.join("stage");
        let final_dir = temp.join("final");
        std::fs::create_dir_all(&stage_dir).expect("stage dir");
        std::fs::create_dir_all(&final_dir).expect("final dir");
        let stage = paths(&stage_dir);
        let final_paths = paths(&final_dir);
        write_set(&stage, "new");
        write_set(&final_paths, "old");
        std::fs::remove_file(&stage.height).expect("remove staged height");

        publish_staged_files(&stage, &final_paths).expect_err("publish must fail");

        for path in ordered_paths(&final_paths) {
            assert_eq!(std::fs::read_to_string(path).expect("read final"), "old");
        }
        let _ = std::fs::remove_dir_all(&temp);
    }
}
