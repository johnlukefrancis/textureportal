// Path: app/src/tile_checker/core/runtime.ts
// Description: Tile checker runtime logic.

import { createTileCheckerEventState, type TileCheckerEventState } from "./event_state";
import type { Canvas2dTileCheckerRenderer } from "../canvas2d/renderer";
import type { WebgpuTileCheckerRenderer } from "../webgpu/renderer";
import type { TileabilityReport } from "../types";

export type TileCheckerBackend =
  | { kind: "webgpu"; renderer: WebgpuTileCheckerRenderer }
  | { kind: "canvas2d"; renderer: Canvas2dTileCheckerRenderer };

export type TileCheckerRuntime = {
  backend: TileCheckerBackend | null;
  eventState: TileCheckerEventState;
  pendingSize: { width: number; height: number } | null;
  loadToken: number;
  scoreLabel: HTMLElement | null;
  scoreEdgeLabel: HTMLElement | null;
  scoreBandLabel: HTMLElement | null;
  scoreContinuityLabel: HTMLElement | null;
  scoreFrameLabel: HTMLElement | null;
  tileabilityReport: TileabilityReport | null;
};

type TileabilityListener = (report: TileabilityReport | null) => void;

let latestTileabilityReport: TileabilityReport | null = null;
const listeners = new Set<TileabilityListener>();

export const createTileCheckerRuntime = (): TileCheckerRuntime => ({
  backend: null,
  eventState: createTileCheckerEventState(),
  pendingSize: null,
  loadToken: 0,
  scoreLabel: null,
  scoreEdgeLabel: null,
  scoreBandLabel: null,
  scoreContinuityLabel: null,
  scoreFrameLabel: null,
  tileabilityReport: null,
});

export const applySize = (runtime: TileCheckerRuntime, width: number, height: number) => {
  if (!runtime.backend) {
    runtime.pendingSize = { width, height };
    return;
  }
  runtime.backend.renderer.resize(width, height);
};

export const setTileabilityReport = (report: TileabilityReport | null) => {
  latestTileabilityReport = report;
  listeners.forEach((listener) => listener(report));
};

export const getTileabilityReport = (): TileabilityReport | null => latestTileabilityReport;

export const onTileabilityReportChange = (listener: TileabilityListener) => {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
};
