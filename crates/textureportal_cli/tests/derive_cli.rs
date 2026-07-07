// Path: crates/textureportal_cli/tests/derive_cli.rs
// Description: CLI integration tests for headless derivation.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn unique_temp_dir(label: &str) -> PathBuf {
    let mut dir = std::env::temp_dir();
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("time")
        .as_nanos();
    dir.push(format!("textureportal_cli_{label}_{nonce}"));
    dir
}

fn write_png(path: &Path) {
    let img = image::RgbImage::from_fn(8, 8, |x, y| {
        let v = (80 + ((x + y) % 5) * 20) as u8;
        image::Rgb([v, 180_u8.saturating_sub(v / 2), 96])
    });
    img.save(path).expect("save png");
}

#[test]
fn derive_single_file_json_writes_product_set() {
    let temp = unique_temp_dir("single");
    fs::create_dir_all(&temp).expect("create temp");
    let input = temp.join("source.png");
    write_png(&input);
    let output_root = temp.join("out_root");
    let logs = temp.join("logs");

    let output = Command::new(env!("CARGO_BIN_EXE_textureportal-cli"))
        .args([
            "derive",
            input.to_str().expect("input str"),
            "--output-root",
            output_root.to_str().expect("output root str"),
            "--backend",
            "cpu",
            "--log-dir",
            logs.to_str().expect("logs str"),
            "--json",
        ])
        .output()
        .expect("run cli");

    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("parse cli json");
    assert_eq!(value["schema"], "textureportal_cli_run_result_v1");
    assert_eq!(value["status"], "ok");
    let out_dir = output_root.join("source_Output");
    for name in [
        "BaseColor.png",
        "Normal.png",
        "AO.png",
        "Roughness.png",
        "Metallic.png",
        "ORM.png",
        "Height.png",
        "TexturePortalMaterial.json",
    ] {
        assert!(out_dir.join(name).exists(), "missing {name}");
    }
    assert!(logs.join("run_latest.txt").exists());

    let _ = fs::remove_dir_all(&temp);
}

#[test]
fn derive_directory_reports_partial_failure() {
    let temp = unique_temp_dir("partial");
    let input_dir = temp.join("inputs");
    fs::create_dir_all(&input_dir).expect("create inputs");
    write_png(&input_dir.join("good.png"));
    fs::write(input_dir.join("bad.png"), b"not an image").expect("write bad");
    let output_root = temp.join("out_root");
    let logs = temp.join("logs");

    let output = Command::new(env!("CARGO_BIN_EXE_textureportal-cli"))
        .args([
            "derive",
            input_dir.to_str().expect("input str"),
            "--output-root",
            output_root.to_str().expect("output root str"),
            "--backend",
            "cpu",
            "--log-dir",
            logs.to_str().expect("logs str"),
            "--json",
        ])
        .output()
        .expect("run cli");

    assert!(!output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("parse cli json");
    assert_eq!(value["status"], "partial_failure");
    assert_eq!(value["runs"].as_array().expect("runs").len(), 2);
    assert!(output_root
        .join("good_Output")
        .join("BaseColor.png")
        .exists());

    let _ = fs::remove_dir_all(&temp);
}
