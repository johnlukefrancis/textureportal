// Path: app/src/preview/core/preview_listeners.ts
// Description: Preview event listeners wiring.

import { createLogger } from "../../obs/log";
import { listenAppEvent } from "../../platform/events";

import { maybeApplyLatest } from "./preview_apply";
import { handleResultEvent, handleStatusEvent } from "./preview_event_state";
import type { PreviewRuntime } from "./preview_runtime";
import type { ResultPayload, StatusPayload } from "../types/types";

const logger = createLogger("ui.preview");

const handleStatus = (runtime: PreviewRuntime, payload: StatusPayload) => {
  if (!handleStatusEvent(runtime.eventState, payload)) {
    return;
  }
  logger.info("status_event", { state: payload.state, request_id: payload.request_id });
  if (payload.state === "done") {
    maybeApplyLatest(runtime);
  }
};

const handleResult = (runtime: PreviewRuntime, payload: ResultPayload) => {
  if (!handleResultEvent(runtime.eventState, payload)) {
    return;
  }
  logger.info("result_event", { request_id: payload.request_id });
  maybeApplyLatest(runtime);
};

export const setupPreviewListeners = (runtime: PreviewRuntime) => {
  void listenAppEvent<StatusPayload>("textureportal-status", (event) => {
    const payload = event.payload;
    if (!payload) {
      return;
    }
    handleStatus(runtime, payload);
  });

  void listenAppEvent<ResultPayload>("textureportal-result", (event) => {
    const payload = event.payload;
    if (!payload) {
      return;
    }
    handleResult(runtime, payload);
  });
};
