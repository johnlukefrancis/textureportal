// Path: app/src/ipc/output_root.ts
// Description: IPC wrappers for output root commands.

import { invoke } from "@tauri-apps/api/core";

export interface OutputRootInfo {
  effective_path: string | null;
  source: string;
  env_value: string | null;
  sync_warning: string | null;
}

export const getOutputRoot = (): Promise<OutputRootInfo> =>
  invoke<OutputRootInfo>("get_output_root");

export const setOutputRoot = (path: string | null): Promise<OutputRootInfo> =>
  invoke<OutputRootInfo>("set_output_root", { path });

export const openOutputRoot = (): Promise<string> =>
  invoke<string>("open_output_root");

export const pickOutputRoot = (): Promise<string | null> =>
  invoke<string | null>("pick_output_root");
