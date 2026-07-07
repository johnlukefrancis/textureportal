// Path: src-tauri/build.rs
// Description: Tauri build script for native app packaging.

fn main() {
    emit_build_env();
    tauri_build::build()
}

fn emit_build_env() {
    println!("cargo:rerun-if-changed=build.rs");
    emit_env("TEXTUREPORTAL_APP_PROFILE", "PROFILE");
    emit_env("TEXTUREPORTAL_APP_OPT_LEVEL", "OPT_LEVEL");
    emit_env("TEXTUREPORTAL_APP_DEBUG", "DEBUG");
    println!(
        "cargo:rustc-env=TEXTUREPORTAL_GIT_REVISION={}",
        git_revision()
    );
}

fn emit_env(output: &str, input: &str) {
    let value = std::env::var(input).unwrap_or_else(|_| "unknown".to_string());
    println!("cargo:rustc-env={output}={value}");
}

fn git_revision() -> String {
    std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|revision| revision.trim().to_string())
        .filter(|revision| !revision.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}
