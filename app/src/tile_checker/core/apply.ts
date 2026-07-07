// Path: app/src/tile_checker/core/apply.ts
// Description: Apply tile checker results to UI.

import { invoke } from "@tauri-apps/api/core";
import { createLogger } from "../../obs/log";

import { canApplyLatest } from "./event_state";
import { buildTileCheckerUrls } from "./urls";
import { setTileabilityReport } from "./runtime";
import type { TileCheckerRuntime } from "./runtime";
import type { TileCheckerResultPayload, TileabilityReport } from "../types";

const logger = createLogger("ui.tile_checker");

const setScoreValue = (
  runtime: TileCheckerRuntime,
  value: string,
  edgeMatch?: string,
  bandMatch?: string,
  continuityMatch?: string,
  frameMatch?: string,
) => {
  if (runtime.scoreLabel) {
    runtime.scoreLabel.textContent = value;
  }
  if (runtime.scoreEdgeLabel) {
    runtime.scoreEdgeLabel.textContent = edgeMatch ?? "--%";
  }
  if (runtime.scoreBandLabel) {
    runtime.scoreBandLabel.textContent = bandMatch ?? "--%";
  }
  if (runtime.scoreContinuityLabel) {
    runtime.scoreContinuityLabel.textContent = continuityMatch ?? "--%";
  }
  if (runtime.scoreFrameLabel) {
    runtime.scoreFrameLabel.textContent = frameMatch ?? "--%";
  }
};

const formatScorePercent = (score: number) => {
  if (!Number.isFinite(score)) {
    return "--%";
  }
  const clamped = Math.max(0, Math.min(100, score));
  return `${Math.round(clamped)}%`;
};

const requestTileabilityScore = async (
  runtime: TileCheckerRuntime,
  requestId: string,
  token: number,
) => {
  try {
    const report = await invoke<TileabilityReport>("analyze_tileability", {
      requestId,
    });
    if (token !== runtime.loadToken || requestId !== runtime.eventState.activeRequestId) {
      return;
    }
    runtime.tileabilityReport = report;
    setTileabilityReport(report);
    setScoreValue(
      runtime,
      formatScorePercent(report.seamless_score_percent),
      formatScorePercent(report.edge_match_score_percent),
      formatScorePercent(report.band_hf_similarity_score_percent),
      formatScorePercent(report.continuity_score_percent),
      formatScorePercent(report.frame_score_percent),
    );
  } catch (error) {
    if (token !== runtime.loadToken) {
      return;
    }
    logger.warn("tileability_score_failed", { error: String(error) });
  }
};

export const applyTileChecker = async (
  runtime: TileCheckerRuntime,
  payload: TileCheckerResultPayload,
) => {
  if (!runtime.backend) {
    return;
  }
  runtime.loadToken += 1;
  const token = runtime.loadToken;
  const backend = runtime.backend;
  const urls = buildTileCheckerUrls(payload);
  setScoreValue(runtime, "--%");
  runtime.tileabilityReport = null;
  setTileabilityReport(null);

  try {
    if (backend.kind === "webgpu") {
      const texture = await backend.renderer.loadTexture(urls.baseColor);
      if (token !== runtime.loadToken || payload.request_id !== runtime.eventState.activeRequestId) {
        texture.destroy();
        return;
      }
      backend.renderer.setTexture(texture);
      void requestTileabilityScore(runtime, payload.request_id, token);
      return;
    }

    const image = await backend.renderer.loadImage(urls.baseColor);
    if (token !== runtime.loadToken || payload.request_id !== runtime.eventState.activeRequestId) {
      return;
    }
    backend.renderer.setImage(image);
    void requestTileabilityScore(runtime, payload.request_id, token);
  } catch (error) {
    if (token !== runtime.loadToken) {
      return;
    }
    logger.error("texture_load_failed", { error: String(error) });
  }
};

export const maybeApplyLatest = (runtime: TileCheckerRuntime) => {
  if (!runtime.backend || !canApplyLatest(runtime.eventState)) {
    return;
  }
  const latest = runtime.eventState.latestResult;
  if (!latest) {
    return;
  }
  void applyTileChecker(runtime, latest);
};
