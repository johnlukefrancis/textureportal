// Path: app/src/platform/textureportal_worker.ts
// Description: Browser WASM worker for TexturePortal derive and analysis work.

import { loadTexturePortalWasm, type WasmDeriveResult } from "./wasm";
import { zipSync } from "fflate";
import type { BrowserGpuDiagnostics } from "./gpu_diagnostics";
import type {
  DeriveWorkerRequest,
  GpuDiagnosticsWorkerRequest,
  TexturePortalWorkerRequest,
  TexturePortalWorkerResponse,
  TileabilityWorkerRequest,
  ZipWorkerRequest,
} from "./worker_protocol";

type WorkerPostTarget = {
  postMessage: (message: TexturePortalWorkerResponse, transfer?: Transferable[]) => void;
};

const workerTarget = globalThis as unknown as WorkerPostTarget;

globalThis.addEventListener("message", (event: MessageEvent<TexturePortalWorkerRequest>) => {
  void handleRequest(event.data);
});

const handleRequest = async (request: TexturePortalWorkerRequest): Promise<void> => {
  switch (request.type) {
    case "derive":
      await handleDerive(request);
      return;
    case "tileability":
      await handleTileability(request);
      return;
    case "gpu-diagnostics":
      await handleGpuDiagnostics(request);
      return;
    case "zip":
      handleZip(request);
      return;
  }
};

const handleDerive = async (request: DeriveWorkerRequest): Promise<void> => {
  let diagnostics: BrowserGpuDiagnostics | undefined;
  try {
    const wasm = await loadTexturePortalWasm();
    diagnostics = await wasm.gpu_diagnostics();
    const output = await wasm.derive_texture(
      request.inputName,
      request.inputBytes,
      request.intentJson,
    );
    diagnostics = await wasm.gpu_diagnostics();
    workerTarget.postMessage(
      {
        type: "derive:success",
        id: request.id,
        output,
        diagnostics,
      },
      artifactTransfers(output),
    );
  } catch (error) {
    workerTarget.postMessage({
      type: "derive:error",
      id: request.id,
      error: errorMessage(error),
      diagnostics,
    });
  }
};

const handleTileability = async (request: TileabilityWorkerRequest): Promise<void> => {
  try {
    const wasm = await loadTexturePortalWasm();
    const report = wasm.analyze_tileability_bytes(request.inputBytes);
    workerTarget.postMessage({
      type: "tileability:success",
      id: request.id,
      report,
    });
  } catch (error) {
    workerTarget.postMessage({
      type: "tileability:error",
      id: request.id,
      error: errorMessage(error),
    });
  }
};

const handleGpuDiagnostics = async (request: GpuDiagnosticsWorkerRequest): Promise<void> => {
  try {
    const wasm = await loadTexturePortalWasm();
    workerTarget.postMessage({
      type: "gpu-diagnostics:success",
      id: request.id,
      diagnostics: await wasm.gpu_diagnostics(),
    });
  } catch (error) {
    workerTarget.postMessage({
      type: "gpu-diagnostics:error",
      id: request.id,
      error: errorMessage(error),
    });
  }
};

const handleZip = (request: ZipWorkerRequest): void => {
  try {
    const files: Record<string, Uint8Array> = {};
    for (const file of request.files) {
      files[file.name] = file.bytes;
    }
    const bytes = zipSync(files, { level: 6 });
    workerTarget.postMessage(
      {
        type: "zip:success",
        id: request.id,
        bytes,
      },
      bytes.buffer instanceof ArrayBuffer ? [bytes.buffer] : [],
    );
  } catch (error) {
    workerTarget.postMessage({
      type: "zip:error",
      id: request.id,
      error: errorMessage(error),
    });
  }
};

const artifactTransfers = (output: WasmDeriveResult): Transferable[] =>
  output.artifacts
    .map((artifact) => artifact.bytes.buffer)
    .filter((buffer): buffer is ArrayBuffer => buffer instanceof ArrayBuffer);

const errorMessage = (error: unknown): string =>
  error instanceof Error ? error.message : String(error);
