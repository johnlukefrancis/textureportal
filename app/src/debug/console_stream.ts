// Path: app/src/debug/console_stream.ts
// Description: Fetch log snapshot and subscribe to live log stream.

import type { AppLogEntry } from "../gen/textureportal_contract";
import { listenAppEvent } from "../platform/events";
import { isTauriRuntime } from "../platform/runtime";
import { invokeTauri } from "../platform/tauri";

export type StreamCallbacks = {
  onSnapshot: (entries: AppLogEntry[]) => void;
  onEntry: (entry: AppLogEntry) => void;
  onLogPath: (path: string) => void;
};

/** Fetch snapshot, subscribe to live events. Returns unlisten function. */
export async function startStream(callbacks: StreamCallbacks): Promise<() => void> {
  if (!isTauriRuntime()) {
    callbacks.onLogPath("browser-memory");
    callbacks.onSnapshot([]);
    return listenAppEvent<AppLogEntry>("textureportal-log", (event) => {
      callbacks.onEntry(event.payload);
    });
  }

  const path = await invokeTauri<string>("obs_log_path");
  callbacks.onLogPath(path);

  const snapshot = await invokeTauri<AppLogEntry[]>("obs_log_snapshot", { max: 2000 });
  callbacks.onSnapshot(snapshot);

  const unlisten = await listenAppEvent<AppLogEntry>("textureportal-log", (event) => {
    if (event.payload) {
      callbacks.onEntry(event.payload);
    }
  });

  return unlisten;
}
