// Path: app/src/tile_checker/core/event_state.ts
// Description: Tile checker event state store.

import { getRunState } from "../../state/run_state";
import type {
  TileCheckerResultPayload,
  TileCheckerStatusPayload,
  TileCheckerStatusState,
} from "../types";

export type TileCheckerEventState = {
  activeRequestId: string | null;
  pendingRequestId: string | null;
  pendingStatus: TileCheckerStatusState | null;
  latestStatus: TileCheckerStatusState | null;
  latestResult: TileCheckerResultPayload | null;
};

const isStatusState = (value: string): value is TileCheckerStatusState =>
  value === "processing" || value === "saving" || value === "done" || value === "error";

export const createTileCheckerEventState = (): TileCheckerEventState => ({
  activeRequestId: null,
  pendingRequestId: null,
  pendingStatus: null,
  latestStatus: null,
  latestResult: null,
});

export const hydrateTileCheckerEventState = (state: TileCheckerEventState) => {
  const runState = getRunState();
  if (runState.result) {
    state.latestResult = runState.result;
    state.activeRequestId = runState.result.request_id;
  }
  if (
    runState.status &&
    runState.status.request_id === state.activeRequestId &&
    isStatusState(runState.status.state)
  ) {
    state.latestStatus = runState.status.state;
  }
};

export const handleStatusEvent = (
  state: TileCheckerEventState,
  payload: TileCheckerStatusPayload,
) => {
  if (payload.state === "processing") {
    state.pendingRequestId = payload.request_id;
    state.pendingStatus = payload.state;
    return true;
  }

  if (state.activeRequestId) {
    if (payload.request_id !== state.activeRequestId) {
      if (state.pendingRequestId && payload.request_id === state.pendingRequestId) {
        state.pendingStatus = payload.state;
        return true;
      }
      return false;
    }
    state.latestStatus = payload.state;
    return true;
  }

  if (state.pendingRequestId && payload.request_id === state.pendingRequestId) {
    state.pendingStatus = payload.state;
    return true;
  }

  return false;
};

export const handleResultEvent = (
  state: TileCheckerEventState,
  payload: TileCheckerResultPayload,
) => {
  const matchesPending =
    Boolean(state.pendingRequestId) && payload.request_id === state.pendingRequestId;
  const shouldAdopt = matchesPending || !state.activeRequestId;

  if (shouldAdopt) {
    const previousActive = state.activeRequestId;
    state.activeRequestId = payload.request_id;
    if (matchesPending) {
      state.latestStatus = state.pendingStatus;
    } else if (previousActive && previousActive !== payload.request_id) {
      state.latestStatus = null;
    }
    state.pendingRequestId = null;
    state.pendingStatus = null;
  }

  if (state.activeRequestId !== payload.request_id) {
    return false;
  }
  state.latestResult = payload;
  return true;
};

export const canApplyLatest = (state: TileCheckerEventState) => {
  if (!state.latestResult || !state.activeRequestId) {
    return false;
  }
  if (state.latestResult.request_id !== state.activeRequestId) {
    return false;
  }
  return state.latestStatus === "done";
};
