# TexturePortal

TexturePortal is a fast Rust/TypeScript tool for deterministic PBR texture
extraction, live material preview, tileability scoring, and CLI batch workflows.

Drop in a source texture, derive a full PBR map set, inspect it in the viewer,
then check how well the base texture repeats before moving it into an engine.
The app is available as a local Tauri desktop tool and has a client-side web
build that runs the Rust core through WASM.

![TexturePortal viewer screenshot](assets/screenshots/viewer.png)

## Highlights

- Fast local PBR extraction from one source image.
- Deterministic exports for BaseColor, Normal DX, AO, Roughness, Metallic, ORM,
  Height, and `TexturePortalMaterial.json`.
- Live preview surface for inspecting the latest derived material.
- Tile Checker with repeated BaseColor view and tileability scoring for edge
  continuity, high-frequency bands, continuity, and frame consistency.
- `textureportal-cli` for terminal, agent, and directory batch workflows.
- Browser build with local file processing, in-memory artifacts, and map/zip
  downloads.

![TexturePortal tile checker screenshot](assets/screenshots/tile_checker.png)

## App Surfaces

TexturePortal is local-first. Textures are processed on the machine running the
app, and generated artifacts stay out of the repository.

- **Web app:** accepts local image files in the browser, runs the Rust core via
  WASM, previews Blob URL outputs, scores tileability, and downloads individual
  maps or a zip.
- **Desktop app:** uses Tauri for native file paths, output folders, and local
  workflow conveniences.
- **CLI:** runs the same core derivation path for terminal, agent, and directory
  batch workflows.

`compute:auto` prefers GPU acceleration when WebGPU/native GPU execution is
available and records explicit CPU fallback in the output metadata when it is
not.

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

## Web Build

Prerequisites:

- Rust stable toolchain with the `wasm32-unknown-unknown` target
- Node.js and pnpm
- `wasm-bindgen-cli`

Install dependencies with pnpm, then run `pnpm run build:web`. The script builds
the Rust WASM package, copies the wasm-bindgen output into the Vite public asset
folder, and writes the static web app to `dist/`.

## Desktop Build

Prerequisites:

- Rust stable toolchain
- Node.js and pnpm
- Tauri 2 requirements for your operating system

Install dependencies with pnpm, then use the package scripts in `package.json`
for development and builds. The main desktop app script is `tauri:dev`;
production desktop bundles use `tauri:build`.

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
- Cloud uploads, accounts, or server-side texture storage.
- Browser access to local output folders or shell workflows; those stay in the
  desktop app and CLI.

## License

TexturePortal is released under the MIT License. Third-party dependencies keep
their own licenses.
