// Path: src-tauri/src/bin/textureportal.rs
// Description: Binary entry point with Windows subsystem config.

// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    textureportal_lib::run()
}
