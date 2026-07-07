// Path: app/src/platform/gpu_diagnostics.ts
// Description: Browser GPU diagnostic types returned by the TexturePortal WASM worker.

export type GpuAdapterDiagnostics = {
  name: string;
  vendor: number;
  device: number;
  device_type: string;
  backend: string;
  driver: string;
  driver_info: string;
};

export type BrowserGpuDiagnostics = {
  globalScope: string;
  secureContext: boolean | null;
  crossOriginIsolated: boolean | null;
  webgpuApiPresent: boolean;
  contextInitialized: boolean;
  contextAvailable: boolean;
  adapter: GpuAdapterDiagnostics | null;
  failureReason: string | null;
};
