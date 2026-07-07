#!/usr/bin/env node
// Path: scripts/web/build_wasm.mjs
// Description: Build TexturePortal's browser WASM package into public assets.

import { access, mkdir, rm } from "node:fs/promises";
import { resolve } from "node:path";
import { spawnSync } from "node:child_process";

const root = resolve(import.meta.dirname, "../..");
const outDir = resolve(root, "assets/public/wasm");
const buildTmpDir = resolve(root, ".build/tmp");
const wasmCandidates = [
  resolve(root, ".build/target/wasm32-unknown-unknown/release/textureportal_wasm.wasm"),
  resolve(root, "target/wasm32-unknown-unknown/release/textureportal_wasm.wasm"),
];

const run = (command, args) => {
  const result = spawnSync(command, args, {
    cwd: root,
    stdio: "inherit",
    shell: process.platform === "win32",
  });
  if (result.status !== 0) {
    process.exit(result.status ?? 1);
  }
};

await rm(outDir, { recursive: true, force: true });
await mkdir(outDir, { recursive: true });
await mkdir(buildTmpDir, { recursive: true });

run("cargo", [
  "build",
  "-p",
  "textureportal_wasm",
  "--release",
  "--target",
  "wasm32-unknown-unknown",
]);

let wasmInput = null;
for (const candidate of wasmCandidates) {
  try {
    await access(candidate);
    wasmInput = candidate;
    break;
  } catch {
    // Try the next candidate.
  }
}
if (!wasmInput) {
  console.error("textureportal_wasm.wasm was not produced in a known target directory.");
  process.exit(1);
}

run("wasm-bindgen", [
  wasmInput,
  "--target",
  "web",
  "--out-dir",
  outDir,
  "--no-typescript",
]);
