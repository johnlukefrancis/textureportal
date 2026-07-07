// Path: app/src/preview/core/preview_setup.ts
// Description: Preview setup and initialization.

import { createLogger } from "../../obs/log";
import { resolvePreviewBackend } from "./backend";
import { maybeApplyLatest } from "./preview_apply";
import { hydratePreviewEventState } from "./preview_event_state";
import { applyGeometry, applyLighting } from "./preview_runtime";
import type { PreviewRuntime } from "./preview_runtime";

const logger = createLogger("ui.preview.backend");

export const setupPreviewBackend = (runtime: PreviewRuntime, host: HTMLElement) => {
  hydratePreviewEventState(runtime.eventState);
  void resolvePreviewBackend(host).then((resolution) => {
    runtime.backend = resolution.backend;
    logger.info("backend_resolved", {
      requested: resolution.requested,
      active: resolution.backend.kind,
      init_error: resolution.initError ?? null,
    });
    applyGeometry(runtime);
    applyLighting(runtime);
    if (runtime.pendingSize) {
      runtime.backend.renderer.resize(runtime.pendingSize.width, runtime.pendingSize.height);
      runtime.pendingSize = null;
    }
    maybeApplyLatest(runtime);
  });
};
