// Path: app/src/vite-env.d.ts
// Description: Vite environment type declarations.

/// <reference types="vite/client" />

declare interface Window {
  __textureportalToast?: boolean;
  __textureportalDebug?: boolean;
  __textureportalWebgpu?: boolean;
  __tp_initialized?: boolean;
  __TAURI_INTERNALS__?: unknown;
}
