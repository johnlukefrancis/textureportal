// Path: app/src/tile_checker/core/listeners.ts
// Description: Tile checker event listeners.

import { listen } from "@tauri-apps/api/event";

import { maybeApplyLatest } from "./apply";
import { handleResultEvent, handleStatusEvent } from "./event_state";
import type { TileCheckerRuntime } from "./runtime";
import type { TileCheckerResultPayload, TileCheckerStatusPayload } from "../types";

const handleStatus = (runtime: TileCheckerRuntime, payload: TileCheckerStatusPayload) => {
  if (!handleStatusEvent(runtime.eventState, payload)) {
    return;
  }
  if (payload.state === "done") {
    maybeApplyLatest(runtime);
  }
};

const handleResult = (runtime: TileCheckerRuntime, payload: TileCheckerResultPayload) => {
  if (!handleResultEvent(runtime.eventState, payload)) {
    return;
  }
  maybeApplyLatest(runtime);
};

export const setupTileCheckerListeners = (runtime: TileCheckerRuntime) => {
  listen<TileCheckerStatusPayload>("textureportal-status", (event) => {
    const payload = event.payload;
    if (!payload) {
      return;
    }
    handleStatus(runtime, payload);
  });

  listen<TileCheckerResultPayload>("textureportal-result", (event) => {
    const payload = event.payload;
    if (!payload) {
      return;
    }
    handleResult(runtime, payload);
  });
};
