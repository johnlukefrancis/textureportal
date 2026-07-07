// Path: app/src/platform/wasm.ts
// Description: Browser WASM loader for TexturePortal core exports.

import type {
  DeriveStats,
  MaterialMetadataSidecar,
  MaterialProfileCatalogEntry,
  SurfaceIntent,
  TileabilityReport,
} from "../gen/textureportal_contract";
import type { BrowserGpuDiagnostics } from "./gpu_diagnostics";

export type WasmArtifact = {
  name: string;
  mediaType: string;
  bytes: Uint8Array;
};

export type WasmDeriveResult = {
  artifacts: WasmArtifact[];
  metadata: MaterialMetadataSidecar;
  stats: DeriveStats;
  surfaceIntent: SurfaceIntent;
  durationMs: number;
};

type TexturePortalWasmModule = {
  default: (init?: string | URL | { module_or_path: string | URL }) => Promise<void>;
  derive_texture: (
    inputName: string,
    inputBytes: Uint8Array,
    intentJson: string,
  ) => Promise<WasmDeriveResult>;
  analyze_tileability_bytes: (inputBytes: Uint8Array) => TileabilityReport;
  default_surface_intent: () => SurfaceIntent;
  material_profiles: () => MaterialProfileCatalogEntry[];
  gpu_diagnostics: () => Promise<BrowserGpuDiagnostics>;
};

let wasmModulePromise: Promise<TexturePortalWasmModule> | null = null;

export const loadTexturePortalWasm = async (): Promise<TexturePortalWasmModule> => {
  wasmModulePromise ??= (async () => {
    const origin = globalThis.location.origin;
    const configuredBase = `${origin}${import.meta.env.BASE_URL}wasm`;
    const rootBase = `${origin}/wasm`;
    const candidates = Array.from(new Set([configuredBase, rootBase]));
    let lastError: unknown = null;
    for (const wasmBase of candidates) {
      try {
        const module = (await import(
          /* @vite-ignore */ `${wasmBase}/textureportal_wasm.js`
        )) as TexturePortalWasmModule;
        await module.default({ module_or_path: `${wasmBase}/textureportal_wasm_bg.wasm` });
        return module;
      } catch (error) {
        lastError = error;
      }
    }
    throw lastError ?? new Error("TexturePortal WASM module failed to load.");
  })();
  return wasmModulePromise;
};
