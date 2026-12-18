# TexturePortal

[Download for Windows](https://johnlukefrancis.com/textureportal/) · [Try in the browser](https://texture-portal.com)

TexturePortal turns a single photo into tileable PBR material maps (`BaseColor`,
`Normal`, `AO`, `Roughness`, `Metallic`, `ORM`, `Height`), previews the result
as a 3D material, and scores how well the texture tiles.

It ships with two local engines:

- **Neural (Windows desktop & CLI):** runs a local neural PBR model on your
  DirectX 12 GPU (NVIDIA, AMD, or Intel) with automatic CPU fallback. The
  ~24 MB Windows installer bundles ONNX Runtime and DirectML and fetches the
  807 MB Neural model once on first launch while the Classic engine works
  immediately.
- **Classic (browser & instant desktop fallback):** zero-model deterministic
  pipeline running locally in your browser via WebGPU/WASM at
  <https://texture-portal.com>, with no account or server upload.

![TexturePortal viewer screenshot](assets/screenshots/viewer.png)

## Highlights

- Browser PBR extraction from one source image using the Rust core through
  WASM.
- Deterministic exports for BaseColor, Normal DX, AO, Roughness, Metallic, ORM,
  Height, and `TexturePortalMaterial.json`.
- Live preview surface for inspecting the latest derived material.
- Tile Checker with repeated BaseColor view and tileability scoring for edge
  continuity, high-frequency bands, continuity, and frame consistency.
- `compute:auto` prefers WebGPU when available and records GPU/CPU fallback
  truthfully in metadata.
- Map and zip downloads from the browser.
- `textureportal-cli` for local terminal, agent, and directory batch workflows.

![TexturePortal tile checker screenshot](assets/screenshots/tile_checker.png)

## App Surfaces

TexturePortal processes textures on the machine running it, and generated
artifacts stay out of the repository.

- **Web app:** the primary public surface at
  <https://texture-portal.com>. It accepts local image files in the browser,
  runs the Rust core via WASM/WebGPU with CPU fallback, previews Blob URL
  outputs, scores tileability, and downloads individual maps or a zip.
- **Desktop app:** uses Tauri for native file paths, output folders, and local
  workflow conveniences.
- **CLI:** runs the same core derivation path for terminal, agent, and directory
  batch workflows.

## What It Exports

Each derive run exports a generic PBR set:

- `BaseColor.png`
- `Normal.png`
- `AO.png`
- `Roughness.png`
- `Metallic.png`
- `ORM.png`
- `Height.png`
- `TexturePortalMaterial.json`

The web app downloads these as individual files or a zip. The desktop app and
CLI write them to local output folders; by default, native outputs are written
next to the input as `<input_stem>_Output/`, and the app can also use an
explicit output root.

## Use The Web App

Open <https://texture-portal.com> in a modern browser. Chrome and Edge currently
have the best WebGPU support. If WebGPU is unavailable, TexturePortal falls back
to CPU and records that in `TexturePortalMaterial.json`.

No account, upload server, or cloud storage is used.

## Local Development

Prerequisites:

- Rust stable toolchain with the `wasm32-unknown-unknown` target
- Node.js and pnpm
- `wasm-bindgen-cli`
- Tauri 2 requirements if you are running the desktop app

Install dependencies with pnpm.

Useful scripts:

- `pnpm run dev` - Vite dev server for the frontend.
- `pnpm run build:web` - build the Rust WASM package and static web app into
  `dist/`.
- `pnpm run preview:web` - preview the production web build locally.
- `pnpm tauri:dev` - run the desktop app during development.
- `pnpm tauri:build` - build desktop bundles.

The important source folders are:

- `app/` - TypeScript/Vite frontend
- `src-tauri/` - Tauri shell and app commands
- `crates/textureportal_core/` - deterministic PBR pipeline
- `crates/textureportal_cli/` - headless derivation CLI

## CLI And Headless Use

`textureportal-cli` runs the same core derivation path without opening the app.
It accepts a single image or a directory of images, supports JSON output for
automation, and can use CPU, GPU, or automatic backend selection.

Use the CLI when you want repeatable local output folders, automation, agent
workflows, or directory batching. During development, run the Cargo package
`textureportal_cli` and pass `derive` an image or folder plus an optional output
root.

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
- Browser access to local output folders, shell workflows, or directory
  watching; those stay in the desktop app and CLI.
- A promise that desktop packaging is equally tested on every operating system.

## License

TexturePortal is released under the MIT License. Third-party dependencies keep
their own licenses.
