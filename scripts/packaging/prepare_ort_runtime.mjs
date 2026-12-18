#!/usr/bin/env node

import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(__dirname, "../..");
const destDir = path.join(root, "src-tauri", "runtime-win");

if (process.platform !== "win32") {
  console.log("skipping Windows ORT runtime staging on non-Windows host");
  process.exit(0);
}

const requiredOrtDlls = [
  "onnxruntime.dll",
  "DirectML.dll",
  "onnxruntime_providers_shared.dll",
];

const requiredVcDlls = [
  "msvcp140.dll",
  "msvcp140_1.dll",
  "vcruntime140.dll",
  "vcruntime140_1.dll",
];

const ortSearchDirs = [
  process.env.TEXTUREPORTAL_ORT_RUNTIME_DIR,
  process.env.LOCALAPPDATA ? path.join(process.env.LOCALAPPDATA, "TexturePortal") : null,
  path.join(root, "src-tauri", "runtime-win"),
].filter((dir) => typeof dir === "string" && dir.trim().length > 0);

const ortSourceDir = ortSearchDirs.find((dir) =>
  requiredOrtDlls.every((dll) => existsSync(path.join(dir, dll))),
);

if (!ortSourceDir) {
  throw new Error(
    `missing ONNX Runtime + DirectML DLLs (${requiredOrtDlls.join(", ")}). Checked: ${ortSearchDirs.join(", ")}`,
  );
}

const systemRoot = process.env.SystemRoot || "C:\\Windows";
const vcSearchDirs = [
  process.env.TEXTUREPORTAL_VCRT_DIR,
  path.join(systemRoot, "System32"),
  ortSourceDir,
].filter((dir) => typeof dir === "string" && dir.trim().length > 0);

const vcSourceDir = vcSearchDirs.find((dir) =>
  requiredVcDlls.every((dll) => existsSync(path.join(dir, dll))),
);

if (!vcSourceDir) {
  throw new Error(
    `missing Visual C++ runtime DLLs (${requiredVcDlls.join(", ")}). Checked: ${vcSearchDirs.join(", ")}`,
  );
}

mkdirSync(destDir, { recursive: true });
for (const dll of requiredOrtDlls) {
  const src = path.join(ortSourceDir, dll);
  const dst = path.join(destDir, dll);
  if (path.resolve(src) !== path.resolve(dst)) {
    copyFileSync(src, dst);
  }
  console.log(`staged ${path.relative(root, dst)}`);
}

for (const dll of requiredVcDlls) {
  const src = path.join(vcSourceDir, dll);
  const dst = path.join(destDir, dll);
  if (path.resolve(src) !== path.resolve(dst)) {
    copyFileSync(src, dst);
  }
  console.log(`staged ${path.relative(root, dst)}`);
}

const licensesSrc = path.join(root, "THIRD_PARTY_LICENSES.txt");
if (!existsSync(licensesSrc)) {
  throw new Error(`missing THIRD_PARTY_LICENSES.txt at ${licensesSrc}`);
}
const licensesDst = path.join(destDir, "THIRD_PARTY_LICENSES.txt");
copyFileSync(licensesSrc, licensesDst);
console.log(`staged ${path.relative(root, licensesDst)}`);
