// Path: app/src/platform/runtime.ts
// Description: Runtime detection for Tauri and browser web builds.

export const isTauriRuntime = (): boolean =>
  typeof window !== "undefined" && typeof window.__TAURI_INTERNALS__ !== "undefined";

export const isWebRuntime = (): boolean => !isTauriRuntime();
