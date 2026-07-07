// Path: app/src/preview/core/preview_apply.ts
// Description: Apply preview outputs to renderers.

import { createLogger } from "../../obs/log";
import {
  applyPreviewMaterialMaps,
  buildPreviewTextureUrls,
} from "./backend";
import { canApplyLatest } from "./preview_event_state";
import type { PreviewRuntime } from "./preview_runtime";
import type { PreviewBackend, ResultPayload } from "../types/types";

const logger = createLogger("ui.preview");

export const applyPreview = async (runtime: PreviewRuntime, payload: ResultPayload) => {
  if (!runtime.backend) {
    return;
  }
  runtime.loadToken += 1;
  const token = runtime.loadToken;
  const currentBackend = runtime.backend;
  const backendKind: PreviewBackend = currentBackend.kind;
  const urls = buildPreviewTextureUrls(payload, backendKind);
  logger.info("texture_load_start", {
    request_id: payload.request_id,
    backend: backendKind,
    output_dir_io: payload.output_dir_io,
    base_color_url: urls.baseColor,
  });
  try {
    await applyPreviewMaterialMaps(currentBackend, urls);
    if (token !== runtime.loadToken || payload.request_id !== runtime.eventState.activeRequestId) {
      return;
    }
    logger.info("texture_load_success", {
      request_id: payload.request_id,
      backend: backendKind,
    });
  } catch (error) {
    if (token !== runtime.loadToken) {
      return;
    }
    let errorMessage = error instanceof Error ? error.message : String(error);
    if (error instanceof Event) {
      const target = error.target as HTMLImageElement | null;
      if (target?.src) {
        errorMessage = `Image load error: ${target.src}`;
      } else {
        errorMessage = "Image load error (no src).";
      }
    }
    logger.error("texture_load_failed", {
      request_id: payload.request_id,
      backend: backendKind,
      error: errorMessage,
    });
  }
};

export const maybeApplyLatest = (runtime: PreviewRuntime) => {
  if (!runtime.backend || !canApplyLatest(runtime.eventState)) {
    return;
  }
  const latest = runtime.eventState.latestResult;
  if (!latest) {
    return;
  }
  void applyPreview(runtime, latest);
};
