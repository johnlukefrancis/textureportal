#!/usr/bin/env node
// Path: scripts/packaging/prepare_cli_external_bin.mjs
// Description: Build and stage the textureportal-cli external binary for Tauri bundling.

import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(__dirname, "../..");

const platformInfo = resolvePlatformInfo();
const targetDir = resolveTargetDir();
const releaseDir = path.join(targetDir, "release");
const binaryName = `textureportal-cli${platformInfo.exe}`;
const source = path.join(releaseDir, binaryName);
const tauriBinDir = path.join(root, "src-tauri", "binaries");
const tauriDest = path.join(
  tauriBinDir,
  `textureportal-cli-${platformInfo.triple}${platformInfo.exe}`,
);

run("cargo", ["build", "--release", "--bin", "textureportal-cli"]);

if (!existsSync(source)) {
  throw new Error(`expected CLI binary was not built: ${source}`);
}

mkdirSync(tauriBinDir, { recursive: true });
copyFileSync(source, tauriDest);
console.log(`staged ${path.relative(root, tauriDest)}`);

function run(command, args) {
  const result = spawnSync(command, args, {
    cwd: root,
    stdio: "inherit",
    shell: process.platform === "win32",
  });
  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(" ")} failed`);
  }
}

function resolveTargetDir() {
  const configured = process.env.CARGO_TARGET_DIR;
  if (configured && configured.trim()) {
    return path.isAbsolute(configured)
      ? configured
      : path.resolve(root, configured);
  }
  return path.join(root, ".build", "target");
}

function resolvePlatformInfo() {
  const arch = process.arch === "arm64" ? "aarch64" : "x86_64";
  if (process.platform === "win32") {
    return { triple: `${arch}-pc-windows-msvc`, exe: ".exe" };
  }
  if (process.platform === "darwin") {
    return { triple: `${arch}-apple-darwin`, exe: "" };
  }
  if (process.platform === "linux") {
    return { triple: `${arch}-unknown-linux-gnu`, exe: "" };
  }
  throw new Error(`unsupported platform for CLI external binary: ${process.platform}`);
}
