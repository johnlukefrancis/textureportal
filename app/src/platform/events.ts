// Path: app/src/platform/events.ts
// Description: Shared event bus for Tauri events and browser-local events.

import { isTauriRuntime } from "./runtime";

export type AppEvent<T> = {
  payload: T;
};

export type Unlisten = () => void;

type Listener = (event: AppEvent<unknown>) => void;

const localListeners = new Map<string, Set<Listener>>();

export const listenAppEvent = async <T>(
  name: string,
  handler: (event: AppEvent<T>) => void,
): Promise<Unlisten> => {
  if (isTauriRuntime()) {
    const tauri = await import("@tauri-apps/api/event");
    return tauri.listen<T>(name, handler);
  }

  const listeners = localListeners.get(name) ?? new Set<Listener>();
  const listener: Listener = (event) => handler(event as AppEvent<T>);
  listeners.add(listener);
  localListeners.set(name, listeners);
  return () => {
    listeners.delete(listener);
    if (listeners.size === 0) {
      localListeners.delete(name);
    }
  };
};

export const emitAppEvent = <T>(name: string, payload: T): void => {
  const listeners = localListeners.get(name);
  if (!listeners) {
    return;
  }
  const event: AppEvent<T> = { payload };
  for (const listener of Array.from(listeners)) {
    try {
      listener(event as AppEvent<unknown>);
    } catch (error) {
      listeners.delete(listener);
      reportLocalListenerFailure(name, error);
    }
  }
  if (listeners.size === 0) {
    localListeners.delete(name);
  }
};

const reportLocalListenerFailure = (name: string, error: unknown): void => {
  console.error(`TexturePortal local event listener failed for "${name}"; listener removed.`, error);
};
