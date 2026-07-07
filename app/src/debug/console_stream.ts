// Path: app/src/debug/console_stream.ts
// Description: Fetch log snapshot and subscribe to live log stream.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { AppLogEntry } from "../gen/textureportal_contract";

export type StreamCallbacks = {
  onSnapshot: (entries: AppLogEntry[]) => void;
  onEntry: (entry: AppLogEntry) => void;
  onLogPath: (path: string) => void;
};

/** Fetch snapshot, subscribe to live events. Returns unlisten function. */
export async function startStream(callbacks: StreamCallbacks): Promise<() => void> {
  const path = await invoke<string>("obs_log_path");
  callbacks.onLogPath(path);

  const snapshot = await invoke<AppLogEntry[]>("obs_log_snapshot", { max: 2000 });
  callbacks.onSnapshot(snapshot);

  const unlisten = await listen<AppLogEntry>("textureportal-log", (event) => {
    if (event.payload) {
      callbacks.onEntry(event.payload);
    }
  });

  return unlisten;
}
