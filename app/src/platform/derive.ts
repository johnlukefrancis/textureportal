// Path: app/src/platform/derive.ts
// Description: Shared derive client for Tauri filesystem and browser WASM runs.

import type {
  GenerateMapsResponse,
  OutputPaths,
  OutputPathsIo,
  StatusPayload,
  SurfaceIntent,
  TileabilityReport,
} from "../gen/textureportal_contract";
import { createLogger } from "../obs/log";
import { emitAppEvent } from "./events";
import { getArtifact, registerWebArtifacts } from "./artifacts";
import { isTauriRuntime } from "./runtime";
import { invokeTauri } from "./tauri";
import type { BrowserGpuDiagnostics } from "./gpu_diagnostics";
import {
  BrowserWasmWorkerError,
  analyzeTileabilityInWorker,
  deriveTextureInWorker,
} from "./wasm_worker_client";
import type { WasmDeriveResult } from "./wasm";

export type TextureInput =
  | { kind: "path"; path: string }
  | { kind: "file"; file: File };

const outputFileNames = {
  base_color: "BaseColor.png",
  normal: "Normal.png",
  ao: "AO.png",
  roughness: "Roughness.png",
  metallic: "Metallic.png",
  orm: "ORM.png",
  height: "Height.png",
  metadata: "TexturePortalMaterial.json",
} as const;

export const generateMaps = async (
  input: TextureInput,
  intent: SurfaceIntent,
): Promise<GenerateMapsResponse> => {
  if (isTauriRuntime()) {
    if (input.kind !== "path") {
      throw new Error("Tauri derive requires a filesystem path.");
    }
    return invokeTauri<GenerateMapsResponse>("generate_maps", {
      inputPath: input.path,
      intent,
    });
  }

  if (input.kind !== "file") {
    throw new Error("Browser derive requires a File.");
  }

  const requestId = createRequestId();
  const inputName = input.file.name;
  emitStatus({ state: "processing", request_id: requestId, input_path: inputName, output_dir: null, error: null });

  try {
    const bytes = new Uint8Array(await input.file.arrayBuffer());
    const { output, diagnostics } = await deriveTextureInWorker(requestId, inputName, bytes, intent);
    logBrowserDiagnostics(requestId, inputName, output, diagnostics);
    registerWebArtifacts(requestId, inputName, output.artifacts);

    const outputPaths = buildBrowserOutputPaths(requestId);
    const response: GenerateMapsResponse = {
      request_id: requestId,
      input_path: inputName,
      output_dir: "browser-memory",
      output_dir_io: "browser-memory",
      output_paths: outputPaths,
      output_paths_io: buildBrowserOutputPathsIo(outputPaths),
      stats: output.stats,
      duration_ms: output.durationMs,
      surface_intent: output.surfaceIntent,
    };
    emitAppEvent<GenerateMapsResponse>("textureportal-result", response);
    emitStatus({ state: "done", request_id: requestId, input_path: inputName, output_dir: null, error: null });
    return response;
  } catch (error) {
    if (error instanceof BrowserWasmWorkerError && error.diagnostics) {
      logBrowserWorkerError(requestId, inputName, error, error.diagnostics);
    }
    emitStatus({
      state: "error",
      request_id: requestId,
      input_path: inputName,
      output_dir: null,
      error: error instanceof Error ? error.message : String(error),
    });
    throw error;
  }
};

export const analyzeTileability = async (requestId: string): Promise<TileabilityReport> => {
  if (isTauriRuntime()) {
    return invokeTauri<TileabilityReport>("analyze_tileability", { requestId });
  }
  const artifact = getArtifact(requestId, "BaseColor.png");
  if (!artifact) {
    throw new Error(`No BaseColor artifact for request ${requestId}`);
  }
  return analyzeTileabilityInWorker(artifact.bytes);
};

const emitStatus = (payload: StatusPayload): void => {
  emitAppEvent<StatusPayload>("textureportal-status", payload);
};

const createRequestId = (): string => {
  const time = Date.now().toString(36);
  const random = Math.random().toString(36).slice(2, 10);
  return `web-${time}-${random}`;
};

const buildBrowserOutputPaths = (requestId: string): OutputPaths => ({
  base_color: `browser-memory://${requestId}/${outputFileNames.base_color}`,
  normal: `browser-memory://${requestId}/${outputFileNames.normal}`,
  ao: `browser-memory://${requestId}/${outputFileNames.ao}`,
  roughness: `browser-memory://${requestId}/${outputFileNames.roughness}`,
  metallic: `browser-memory://${requestId}/${outputFileNames.metallic}`,
  orm: `browser-memory://${requestId}/${outputFileNames.orm}`,
  height: `browser-memory://${requestId}/${outputFileNames.height}`,
  metadata: `browser-memory://${requestId}/${outputFileNames.metadata}`,
});

const buildBrowserOutputPathsIo = (paths: OutputPaths): OutputPathsIo => ({
  base_color: paths.base_color,
  normal: paths.normal,
  ao: paths.ao,
  roughness: paths.roughness,
  metallic: paths.metallic,
  orm: paths.orm,
  height: paths.height,
  metadata: paths.metadata,
});

const logBrowserDiagnostics = (
  requestId: string,
  inputName: string,
  output: WasmDeriveResult,
  diagnostics: BrowserGpuDiagnostics,
): void => {
  const logger = createLogger("platform.browser_worker", { request_id: requestId });
  const effective = output.metadata.effective_intent;
  const fields = {
    input_name: inputName,
    requested_compute_backend: effective.requested_compute_backend,
    executed_compute_backend: effective.executed_compute_backend,
    gpu_accelerated_ops: effective.gpu_accelerated_ops,
    cpu_fallback_ops: effective.cpu_fallback_ops,
    webgpu_api_present: diagnostics.webgpuApiPresent,
    context_available: diagnostics.contextAvailable,
    global_scope: diagnostics.globalScope,
    secure_context: diagnostics.secureContext,
    cross_origin_isolated: diagnostics.crossOriginIsolated,
    adapter_name: diagnostics.adapter?.name ?? null,
    adapter_backend: diagnostics.adapter?.backend ?? null,
    failure_reason: diagnostics.failureReason,
  };
  logger.info("browser derive completed in worker", fields);
  if (
    effective.requested_compute_backend !== "cpu" &&
    effective.executed_compute_backend === "cpu"
  ) {
    logger.warn("browser derive used CPU fallback", fields);
  }
};

const logBrowserWorkerError = (
  requestId: string,
  inputName: string,
  error: BrowserWasmWorkerError,
  diagnostics: BrowserGpuDiagnostics,
): void => {
  createLogger("platform.browser_worker", { request_id: requestId }).warn(
    "browser worker derive failed",
    {
      input_name: inputName,
      error: error.message,
      webgpu_api_present: diagnostics.webgpuApiPresent,
      context_available: diagnostics.contextAvailable,
      global_scope: diagnostics.globalScope,
      failure_reason: diagnostics.failureReason,
    },
  );
};
