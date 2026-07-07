// Path: app/src/platform/worker_protocol.ts
// Description: Typed messages for browser WASM work executed off the UI thread.

import type { TileabilityReport } from "../gen/textureportal_contract";
import type { BrowserGpuDiagnostics } from "./gpu_diagnostics";
import type { WasmDeriveResult } from "./wasm";

export type DeriveWorkerRequest = {
  type: "derive";
  id: string;
  inputName: string;
  inputBytes: Uint8Array;
  intentJson: string;
};

export type TileabilityWorkerRequest = {
  type: "tileability";
  id: string;
  inputBytes: Uint8Array;
};

export type GpuDiagnosticsWorkerRequest = {
  type: "gpu-diagnostics";
  id: string;
};

export type ZipArtifactPayload = {
  name: string;
  bytes: Uint8Array;
};

export type ZipWorkerRequest = {
  type: "zip";
  id: string;
  files: ZipArtifactPayload[];
};

export type TexturePortalWorkerRequest =
  | DeriveWorkerRequest
  | TileabilityWorkerRequest
  | GpuDiagnosticsWorkerRequest
  | ZipWorkerRequest;

export type DeriveWorkerSuccess = {
  type: "derive:success";
  id: string;
  output: WasmDeriveResult;
  diagnostics: BrowserGpuDiagnostics;
};

export type TileabilityWorkerSuccess = {
  type: "tileability:success";
  id: string;
  report: TileabilityReport;
};

export type GpuDiagnosticsWorkerSuccess = {
  type: "gpu-diagnostics:success";
  id: string;
  diagnostics: BrowserGpuDiagnostics;
};

export type ZipWorkerSuccess = {
  type: "zip:success";
  id: string;
  bytes: Uint8Array;
};

export type WorkerFailure = {
  type: "derive:error" | "tileability:error" | "gpu-diagnostics:error" | "zip:error";
  id: string;
  error: string;
  diagnostics?: BrowserGpuDiagnostics;
};

export type TexturePortalWorkerResponse =
  | DeriveWorkerSuccess
  | TileabilityWorkerSuccess
  | GpuDiagnosticsWorkerSuccess
  | ZipWorkerSuccess
  | WorkerFailure;
