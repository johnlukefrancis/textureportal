// Path: app/src/ipc/output_root.ts
// Description: IPC wrappers for output root commands.

import { invokeTauri } from "../platform/tauri";

export interface OutputRootInfo {
  effective_path: string | null;
  source: string;
  env_value: string | null;
  sync_warning: string | null;
}

export const getOutputRoot = (): Promise<OutputRootInfo> =>
  invokeTauri<OutputRootInfo>("get_output_root");

export const setOutputRoot = (path: string | null): Promise<OutputRootInfo> =>
  invokeTauri<OutputRootInfo>("set_output_root", { path });

export const openOutputRoot = (): Promise<string> =>
  invokeTauri<string>("open_output_root");

export const pickOutputRoot = (): Promise<string | null> =>
  invokeTauri<string | null>("pick_output_root");
