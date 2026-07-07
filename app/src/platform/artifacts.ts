// Path: app/src/platform/artifacts.ts
// Description: Browser artifact registry, URL resolution, and downloads.

import { appendProtocolPath, buildProtocolBases } from "../shared/protocol_urls";
import { isTauriRuntime } from "./runtime";
import type { WasmArtifact } from "./wasm";
import { createZipInWorker } from "./wasm_worker_client";
import type { ZipArtifactPayload } from "./worker_protocol";

type RegisteredArtifact = WasmArtifact & {
  url: string;
};

type RegisteredRun = {
  sourceName: string;
  artifacts: Map<string, RegisteredArtifact>;
};

const registry = new Map<string, RegisteredRun>();
let activeRequestId: string | null = null;

export const registerWebArtifacts = (
  requestId: string,
  sourceName: string,
  artifacts: WasmArtifact[],
): void => {
  for (const existingRequestId of Array.from(registry.keys())) {
    if (existingRequestId !== requestId) {
      revokeWebArtifacts(existingRequestId);
    }
  }
  const entry = new Map<string, RegisteredArtifact>();
  for (const artifact of artifacts) {
    const blob = new Blob([artifact.bytes], { type: artifact.mediaType });
    entry.set(artifact.name, {
      ...artifact,
      url: URL.createObjectURL(blob),
    });
  }
  registry.set(requestId, { sourceName, artifacts: entry });
  activeRequestId = requestId;
};

export const revokeWebArtifacts = (requestId: string): void => {
  const run = registry.get(requestId);
  if (!run) {
    return;
  }
  for (const artifact of run.artifacts.values()) {
    URL.revokeObjectURL(artifact.url);
  }
  registry.delete(requestId);
  if (activeRequestId === requestId) {
    activeRequestId = null;
  }
};

export const getArtifact = (requestId: string, name: string): RegisteredArtifact | null =>
  registry.get(requestId)?.artifacts.get(name) ?? null;

export const buildOutputUrlCandidates = (requestId: string, fileName: string): string[] => {
  if (isTauriRuntime()) {
    return appendProtocolPath(buildProtocolBases("tp-out", requestId), fileName);
  }
  const artifact = getArtifact(requestId, fileName);
  return artifact ? [artifact.url] : [];
};

export const downloadArtifact = (requestId: string, name: string): void => {
  const artifact = getArtifact(requestId, name);
  if (!artifact) {
    throw new Error(`No browser artifact for ${name}`);
  }
  downloadBytes(downloadNameForArtifact(requestId, artifact.name), artifact.mediaType, artifact.bytes);
};

export const downloadArtifactZip = async (requestId: string): Promise<void> => {
  const run = registry.get(requestId);
  if (!run || run.artifacts.size === 0) {
    throw new Error("No browser artifacts to download.");
  }
  const files: ZipArtifactPayload[] = Array.from(run.artifacts.values(), (artifact) => ({
    name: artifact.name,
    bytes: new Uint8Array(artifact.bytes),
  }));
  const zipBytes = await createZipInWorker(files);
  downloadBytes(`${sourceStem(run.sourceName)}_TexturePortal.zip`, "application/zip", zipBytes);
};

const downloadNameForArtifact = (requestId: string, artifactName: string): string => {
  const run = registry.get(requestId);
  if (!run) {
    return artifactName;
  }
  return `${sourceStem(run.sourceName)}_${artifactName}`;
};

const sourceStem = (sourceName: string): string => {
  const base = sourceName.split(/[\\/]/u).pop() ?? sourceName;
  const withoutExtension = base.replace(/\.[^.]*$/u, "");
  const cleaned = withoutExtension
    .replace(/[^A-Za-z0-9._-]+/gu, "_")
    .replace(/^_+|_+$/gu, "");
  return cleaned.length > 0 ? cleaned : "texture";
};

const downloadBytes = (name: string, mediaType: string, bytes: Uint8Array): void => {
  const blob = new Blob([bytes], { type: mediaType });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = name;
  document.body.append(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 0);
};
