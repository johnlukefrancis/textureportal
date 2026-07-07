// Path: app/src/preview/core/preview_event_state.ts
// Description: Preview event state store.

import { getRunState } from "../../state/run_state";
import type { ResultPayload, StatusPayload } from "../types/types";

export type PreviewEventState = {
  activeRequestId: string | null;
  latestStatus: StatusPayload["state"] | null;
  latestResult: ResultPayload | null;
};

export const createPreviewEventState = (): PreviewEventState => ({
  activeRequestId: null,
  latestStatus: null,
  latestResult: null,
});

export const hydratePreviewEventState = (state: PreviewEventState) => {
  const runState = getRunState();
  if (runState.result) {
    state.latestResult = runState.result;
    state.activeRequestId = runState.result.request_id;
  }
  if (runState.status && runState.status.request_id === state.activeRequestId) {
    state.latestStatus = runState.status.state;
  }
};

export const shouldAcceptRequest = (state: PreviewEventState, requestId: string) =>
  !state.activeRequestId || requestId === state.activeRequestId;

export const handleStatusEvent = (state: PreviewEventState, payload: StatusPayload) => {
  if (payload.state === "processing") {
    state.activeRequestId = payload.request_id;
    state.latestStatus = payload.state;
    state.latestResult = null;
    return true;
  }
  if (!shouldAcceptRequest(state, payload.request_id)) {
    return false;
  }
  state.latestStatus = payload.state;
  return true;
};

export const handleResultEvent = (state: PreviewEventState, payload: ResultPayload) => {
  if (!state.activeRequestId) {
    state.activeRequestId = payload.request_id;
  }
  if (!shouldAcceptRequest(state, payload.request_id)) {
    return false;
  }
  state.latestResult = payload;
  return true;
};

export const canApplyLatest = (state: PreviewEventState) => {
  if (!state.latestResult || !state.activeRequestId) {
    return false;
  }
  if (state.latestResult.request_id !== state.activeRequestId) {
    return false;
  }
  return state.latestStatus === "done";
};
