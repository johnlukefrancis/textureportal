// Path: app/src/state/run_state.ts
// Description: Run state store for active requests.

import type { PathDebugPayload, SavePayload } from "../gen/textureportal_contract";
import { listenAppEvent } from "../platform/events";
import type { ResultPayload, StatusPayload } from "../preview/types/types";

type RunState = {
  status: StatusPayload | null;
  result: ResultPayload | null;
  pathDebug: PathDebugPayload | null;
  save: SavePayload | null;
  baseColorSourcePathIo: string | null;
  baseColorSourceRequestId: string | null;
};

const state: RunState = {
  status: null,
  result: null,
  pathDebug: null,
  save: null,
  baseColorSourcePathIo: null,
  baseColorSourceRequestId: null,
};

export const getRunState = (): RunState => state;

void listenAppEvent<StatusPayload>("textureportal-status", (event) => {
  if (event.payload) {
    state.status = event.payload;
  }
});

void listenAppEvent<ResultPayload>("textureportal-result", (event) => {
  if (event.payload) {
    state.result = event.payload;
    const requestId = event.payload.request_id;
    const baseColorPath = event.payload.output_paths_io?.base_color ?? null;
    state.baseColorSourcePathIo = baseColorPath;
    state.baseColorSourceRequestId = baseColorPath ? requestId : null;
  }
});

void listenAppEvent<PathDebugPayload>("textureportal-path-debug", (event) => {
  if (event.payload) {
    state.pathDebug = event.payload;
  }
});

void listenAppEvent<SavePayload>("textureportal-save", (event) => {
  if (!event.payload) {
    return;
  }
  state.save = event.payload;
  if (
    state.status &&
    state.status.request_id === event.payload.request_id &&
    state.status.state === "saving"
  ) {
    state.status = {
      ...state.status,
      state: "done",
    };
  }
});
