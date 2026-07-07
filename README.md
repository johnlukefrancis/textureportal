# TexturePortal

TexturePortal is a local Tauri/Rust tool for turning a source texture into a
deterministic PBR export set, previewing the result, and checking how well the
texture tiles.

It currently does three things reasonably well:

- Derives BaseColor, Normal DX, AO, Roughness, Metallic, ORM, and Height maps
  from one source image.
- Repeats the latest BaseColor in a Tile Checker and reports tileability scores
  for edge continuity, high-frequency bands, continuity, and frame consistency.
- Provides a headless `textureportal-cli` path for terminal, agent, and batch
  workflows.

![TexturePortal viewer screenshot](media/screenshots/viewer.png)

![TexturePortal tile checker screenshot](media/screenshots/tile_checker.png)

## Current Status

TexturePortal is a working local desktop tool, not a polished commercial
release. The PBR extraction path, Tile Checker, preview, and CLI are the parts
to evaluate. The UI is intentionally compact and dark, with the current focus on
fast local iteration and deterministic saved artifacts.

The app is built around local files. Texture assets, generated outputs, logs,
packaged binaries, and private development notes are intentionally not committed
to this public repo.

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

## Development Basics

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

During development, run the Cargo package `textureportal_cli` and pass the
`derive` command an image or folder plus an optional output root. Directory mode
is useful for agent and batch workflows even though batching is not exposed in
the desktop UI yet.

## Unreal Import Notes

- Import BaseColor with sRGB enabled.
- Import Normal as a normal map using DirectX orientation.
- Import ORM/masks with sRGB disabled.
- Use the exported `TexturePortalMaterial.json` as a lightweight sidecar for
  pipeline context, not as an Unreal asset.

## What Is Not Included

- Local source texture libraries.
- Generated PBR outputs.
- Logs, screenshots used only for debugging, or packaged binaries.
- Internal planning docs and agent workflow files from the private development
  repo.
- A hosted browser demo. TexturePortal is a local Tauri desktop app.

## License

TexturePortal is released under the MIT License. Third-party dependencies keep
their own licenses.
