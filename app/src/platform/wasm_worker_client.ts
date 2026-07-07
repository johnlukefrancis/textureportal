// Path: app/src/platform/wasm_worker_client.ts
// Description: Main-thread client for TexturePortal browser WASM worker jobs.

import type { SurfaceIntent, TileabilityReport } from "../gen/textureportal_contract";
import type { BrowserGpuDiagnostics } from "./gpu_diagnostics";
import type { WasmDeriveResult } from "./wasm";
import type {
  DeriveWorkerRequest,
  GpuDiagnosticsWorkerRequest,
  TexturePortalWorkerResponse,
  TileabilityWorkerRequest,
  ZipArtifactPayload,
  ZipWorkerRequest,
} from "./worker_protocol";

export type WorkerDeriveResult = {
  output: WasmDeriveResult;
  diagnostics: BrowserGpuDiagnostics;
};

export class BrowserWasmWorkerError extends Error {
  readonly diagnostics: BrowserGpuDiagnostics | null;

  constructor(message: string, diagnostics?: BrowserGpuDiagnostics) {
    super(message);
    this.name = "BrowserWasmWorkerError";
    this.diagnostics = diagnostics ?? null;
  }
}

type PendingRequest =
  | {
      kind: "derive";
      resolve: (result: WorkerDeriveResult) => void;
      reject: (error: Error) => void;
    }
  | {
      kind: "tileability";
      resolve: (result: TileabilityReport) => void;
      reject: (error: Error) => void;
    }
  | {
      kind: "gpu-diagnostics";
      resolve: (result: BrowserGpuDiagnostics) => void;
      reject: (error: Error) => void;
    }
  | {
      kind: "zip";
      resolve: (result: Uint8Array) => void;
      reject: (error: Error) => void;
    };

type WorkerState = {
  worker: Worker;
  pending: Map<string, PendingRequest>;
};

let workerState: WorkerState | null = null;
let requestSequence = 0;

export const deriveTextureInWorker = async (
  requestId: string,
  inputName: string,
  inputBytes: Uint8Array,
  intent: SurfaceIntent,
): Promise<WorkerDeriveResult> => {
  resetActiveWorker(new BrowserWasmWorkerError("Browser derive superseded by a newer request."));
  const request: DeriveWorkerRequest = {
    type: "derive",
    id: requestId,
    inputName,
    inputBytes,
    intentJson: JSON.stringify(intent),
  };
  return sendDerive(request, transferListForBytes(inputBytes));
};

export const analyzeTileabilityInWorker = async (
  inputBytes: Uint8Array,
): Promise<TileabilityReport> => {
  const ownedBytes = new Uint8Array(inputBytes);
  const request: TileabilityWorkerRequest = {
    type: "tileability",
    id: createWorkerRequestId("tile"),
    inputBytes: ownedBytes,
  };
  return sendTileability(request, transferListForBytes(ownedBytes));
};

export const getBrowserGpuDiagnostics = async (): Promise<BrowserGpuDiagnostics> => {
  const request: GpuDiagnosticsWorkerRequest = {
    type: "gpu-diagnostics",
    id: createWorkerRequestId("gpu"),
  };
  return sendGpuDiagnostics(request);
};

export const createZipInWorker = async (
  files: ZipArtifactPayload[],
): Promise<Uint8Array> => {
  const request: ZipWorkerRequest = {
    type: "zip",
    id: createWorkerRequestId("zip"),
    files,
  };
  return sendZip(request, transferListForFiles(files));
};

const sendDerive = (
  request: DeriveWorkerRequest,
  transfer: Transferable[],
): Promise<WorkerDeriveResult> =>
  new Promise((resolve, reject) => {
    postRequest(request.id, { kind: "derive", resolve, reject }, request, transfer);
  });

const sendTileability = (
  request: TileabilityWorkerRequest,
  transfer: Transferable[],
): Promise<TileabilityReport> =>
  new Promise((resolve, reject) => {
    postRequest(request.id, { kind: "tileability", resolve, reject }, request, transfer);
  });

const sendGpuDiagnostics = (
  request: GpuDiagnosticsWorkerRequest,
): Promise<BrowserGpuDiagnostics> =>
  new Promise((resolve, reject) => {
    postRequest(request.id, { kind: "gpu-diagnostics", resolve, reject }, request, []);
  });

const sendZip = (
  request: ZipWorkerRequest,
  transfer: Transferable[],
): Promise<Uint8Array> =>
  new Promise((resolve, reject) => {
    postRequest(request.id, { kind: "zip", resolve, reject }, request, transfer);
  });

const postRequest = (
  id: string,
  pending: PendingRequest,
  request:
    | DeriveWorkerRequest
    | TileabilityWorkerRequest
    | GpuDiagnosticsWorkerRequest
    | ZipWorkerRequest,
  transfer: Transferable[],
): void => {
  const state = ensureWorker();
  state.pending.set(id, pending);
  try {
    state.worker.postMessage(request, transfer);
  } catch (error) {
    state.pending.delete(id);
    pending.reject(error instanceof Error ? error : new Error(String(error)));
  }
};

const ensureWorker = (): WorkerState => {
  if (workerState) {
    return workerState;
  }

  const worker = new Worker(new URL("./textureportal_worker.ts", import.meta.url), {
    type: "module",
    name: "textureportal-wasm-worker",
  });
  const pending = new Map<string, PendingRequest>();
  const state: WorkerState = { worker, pending };
  worker.addEventListener("message", (event: MessageEvent<TexturePortalWorkerResponse>) => {
    handleWorkerMessage(state, event.data);
  });
  worker.addEventListener("error", (event) => {
    failWorker(state, new BrowserWasmWorkerError(event.message));
  });
  worker.addEventListener("messageerror", () => {
    failWorker(
      state,
      new BrowserWasmWorkerError("TexturePortal worker message could not be cloned."),
    );
  });
  workerState = state;
  return state;
};

const handleWorkerMessage = (
  state: WorkerState,
  response: TexturePortalWorkerResponse,
): void => {
  const pending = state.pending.get(response.id);
  if (!pending) {
    return;
  }
  state.pending.delete(response.id);

  switch (response.type) {
    case "derive:success":
      if (pending.kind === "derive") {
        pending.resolve({
          output: response.output,
          diagnostics: response.diagnostics,
        });
      }
      return;
    case "tileability:success":
      if (pending.kind === "tileability") {
        pending.resolve(response.report);
      }
      return;
    case "gpu-diagnostics:success":
      if (pending.kind === "gpu-diagnostics") {
        pending.resolve(response.diagnostics);
      }
      return;
    case "zip:success":
      if (pending.kind === "zip") {
        pending.resolve(response.bytes);
      }
      return;
    case "derive:error":
    case "tileability:error":
    case "gpu-diagnostics:error":
    case "zip:error":
      pending.reject(new BrowserWasmWorkerError(response.error, response.diagnostics));
      return;
  }
};

const resetActiveWorker = (reason: Error): void => {
  if (!workerState || workerState.pending.size === 0) {
    return;
  }
  const state = workerState;
  workerState = null;
  state.worker.terminate();
  rejectAll(state, reason);
};

const rejectAll = (state: WorkerState, reason: Error): void => {
  for (const pending of state.pending.values()) {
    pending.reject(reason);
  }
  state.pending.clear();
};

const failWorker = (state: WorkerState, reason: Error): void => {
  if (workerState === state) {
    workerState = null;
  }
  state.worker.terminate();
  rejectAll(state, reason);
};

const transferListForBytes = (bytes: Uint8Array): Transferable[] =>
  bytes.buffer instanceof ArrayBuffer ? [bytes.buffer] : [];

const transferListForFiles = (files: ZipArtifactPayload[]): Transferable[] =>
  files
    .map((file) => file.bytes.buffer)
    .filter((buffer): buffer is ArrayBuffer => buffer instanceof ArrayBuffer);

const createWorkerRequestId = (prefix: string): string => {
  requestSequence += 1;
  return `${prefix}-${Date.now().toString(36)}-${requestSequence.toString(36)}`;
};
