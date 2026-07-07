// Path: app/src/tile_checker/index.ts
// Description: Tile checker module entry.

import { createLogger } from "../obs/log";
import { applySize, createTileCheckerRuntime } from "./core/runtime";
import { hydrateTileCheckerEventState } from "./core/event_state";
import { maybeApplyLatest } from "./core/apply";
import { setupTileCheckerListeners } from "./core/listeners";
import { createCanvas2dTileCheckerRenderer } from "./canvas2d/renderer";
import { createWebgpuTileCheckerRenderer } from "./webgpu/renderer";
import type { TileCheckerBackendKind } from "./types";

const logger = createLogger("ui.tile_checker");

const resolveBackend = async (host: HTMLElement) => {
  const search = new URLSearchParams(window.location.search);
  const stored = localStorage.getItem("textureportal_webgpu");
  const wantsWebgpu =
    search.get("webgpu") === "1" ||
    window.__textureportalWebgpu === true ||
    stored === "1" ||
    (search.get("webgpu") !== "0" && stored !== "0");

  if (wantsWebgpu && "gpu" in navigator) {
    try {
      return {
        kind: "webgpu" as const,
        renderer: await createWebgpuTileCheckerRenderer(host),
      };
    } catch (error) {
      logger.warn("webgpu_init_failed", { error: error instanceof Error ? error.message : String(error) });
    }
  }
  return {
    kind: "canvas2d" as const,
    renderer: createCanvas2dTileCheckerRenderer(host),
  };
};

const backendKind = (backend: { kind: TileCheckerBackendKind }) => backend.kind;

export const initTileChecker = () => {
  const host = document.querySelector<HTMLElement>(".tile-checker-canvas");
  if (!host) {
    return;
  }
  const scoreLabel = document.querySelector<HTMLElement>("#tile-score-value");
  const scoreEdgeLabel = document.querySelector<HTMLElement>("#tile-score-edge");
  const scoreBandLabel = document.querySelector<HTMLElement>("#tile-score-band");
  const scoreContinuityLabel = document.querySelector<HTMLElement>("#tile-score-continuity");
  const scoreFrameLabel = document.querySelector<HTMLElement>("#tile-score-frame");
  const runtime = createTileCheckerRuntime();
  runtime.scoreLabel = scoreLabel;
  runtime.scoreEdgeLabel = scoreEdgeLabel;
  runtime.scoreBandLabel = scoreBandLabel;
  runtime.scoreContinuityLabel = scoreContinuityLabel;
  runtime.scoreFrameLabel = scoreFrameLabel;

  const resizeObserver = new ResizeObserver((entries) => {
    entries.forEach((entry) => {
      const { width, height } = entry.contentRect;
      applySize(runtime, width, height);
    });
  });
  resizeObserver.observe(host);

  setupTileCheckerListeners(runtime);
  hydrateTileCheckerEventState(runtime.eventState);

  void resolveBackend(host).then((backend) => {
    runtime.backend = backend;
    if (runtime.pendingSize) {
      runtime.backend.renderer.resize(runtime.pendingSize.width, runtime.pendingSize.height);
      runtime.pendingSize = null;
    }
    logger.info("backend_ready", { kind: backendKind(backend) });
    maybeApplyLatest(runtime);
  });
};
