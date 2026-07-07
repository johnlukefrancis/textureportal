// Path: app/src/platform/tauri.ts
// Description: Lazy Tauri API wrappers so browser builds do not touch Tauri globals.

import { isTauriRuntime } from "./runtime";
import type { DragDropEvent } from "@tauri-apps/api/window";

export const invokeTauri = async <T>(command: string, args?: Record<string, unknown>): Promise<T> => {
  if (!isTauriRuntime()) {
    throw new Error(`Tauri command unavailable in browser: ${command}`);
  }
  const tauri = await import("@tauri-apps/api/core");
  return tauri.invoke<T>(command, args);
};

export const onNativeDragDrop = async (
  handler: (event: { payload: DragDropEvent }) => void,
): Promise<() => void> => {
  if (!isTauriRuntime()) {
    return () => {};
  }
  const tauri = await import("@tauri-apps/api/window");
  return tauri.getCurrentWindow().onDragDropEvent(handler);
};
