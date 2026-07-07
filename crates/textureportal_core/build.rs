// Path: crates/textureportal_core/build.rs
// Description: Build metadata export for core runtime diagnostics.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    emit_env("TEXTUREPORTAL_CORE_PROFILE", "PROFILE");
    emit_env("TEXTUREPORTAL_CORE_OPT_LEVEL", "OPT_LEVEL");
    emit_env("TEXTUREPORTAL_CORE_DEBUG", "DEBUG");
}

fn emit_env(output: &str, input: &str) {
    let value = std::env::var(input).unwrap_or_else(|_| "unknown".to_string());
    println!("cargo:rustc-env={output}={value}");
}
