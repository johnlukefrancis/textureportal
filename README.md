# TexturePortal

TexturePortal is a fast local Tauri/Rust app for deterministic PBR texture
extraction, live material preview, tileability scoring, and CLI batch workflows.

Drop in a source texture, derive a full PBR map set, inspect it in the viewer,
then check how well the base texture repeats before moving it into an engine.

![TexturePortal viewer screenshot](media/screenshots/viewer.png)

## Highlights

- Fast local PBR extraction from one source image.
- Deterministic exports for BaseColor, Normal DX, AO, Roughness, Metallic, ORM,
  Height, and `TexturePortalMaterial.json`.
- Live preview surface for inspecting the latest derived material.
- Tile Checker with repeated BaseColor view and tileability scoring for edge
  continuity, high-frequency bands, continuity, and frame consistency.
- `textureportal-cli` for terminal, agent, and directory batch workflows.

![TexturePortal tile checker screenshot](media/screenshots/tile_checker.png)

## Local-First Workflow

TexturePortal is built for local texture work. It runs as a desktop app, writes
outputs to your filesystem, and keeps generated artifacts out of the repository.
Use the UI for interactive inspection and the CLI when you want repeatable
terminal or batch runs.

## What It Exports

Each derive run writes a generic PBR set:

- `BaseColor.png`
- `Normal.png`
- `AO.png`
- `Roughness.png`
- `Metallic.png`
- `ORM.png`
- `Height.png`
- `TexturePortalMaterial.json`

By default, outputs are written next to the input as
`<input_stem>_Output/`. The app can also use an explicit output root.

## Build Locally

Prerequisites:

- Rust stable toolchain
- Node.js and pnpm
- Tauri 2 requirements for your operating system

Install dependencies with pnpm, then use the package scripts in `package.json`
for development and builds. The main app script is `tauri:dev`; production
bundles use `tauri:build`.

This repository includes a Tauri desktop app, Rust workspace crates for the core
pipeline, and a CLI crate. The important source folders are:

- `app/` - TypeScript/Vite frontend
- `src-tauri/` - Tauri shell and app commands
- `crates/textureportal_core/` - deterministic PBR pipeline
- `crates/textureportal_cli/` - headless derivation CLI

## CLI And Headless Use

`textureportal-cli` runs the same core derivation path without opening the app.
It accepts a single image or a directory of images, supports JSON output for
automation, and can use CPU, GPU, or automatic backend selection.

During development, run the Cargo package `textureportal_cli` and pass `derive`
an image or folder plus an optional output root. Directory mode is useful for
agent and batch workflows even though batching is not exposed in the desktop UI
yet.

## Unreal Import Notes

- Import BaseColor with sRGB enabled.
- Import Normal as a normal map using DirectX orientation.
- Import ORM/masks with sRGB disabled.
- Use the exported `TexturePortalMaterial.json` as a lightweight sidecar for
  pipeline context, not as an Unreal asset.

## What Is Not Included

- Local source texture libraries.
- Generated PBR outputs.
- Logs or packaged binaries.
- A hosted browser demo; TexturePortal is a local Tauri desktop app.

## License

TexturePortal is released under the MIT License. Third-party dependencies keep
their own licenses.
