// Path: app/src/preview/core/preview_runtime.ts
// Description: Preview runtime lifecycle state.

import type { ActiveBackend } from "./backend";
import type { GeometryType } from "../types/geometry_types";
import type { PreviewInspectionMode } from "../types/inspection_types";
import { DEFAULT_LIGHTING, type PreviewLightingSettings } from "../types/lighting_types";
import { createPreviewEventState, type PreviewEventState } from "./preview_event_state";

export type PreviewRuntime = {
  backend: ActiveBackend | null;
  eventState: PreviewEventState;
  selectedGeometry: GeometryType;
  inspectionMode: PreviewInspectionMode;
  pendingSize: { width: number; height: number } | null;
  loadToken: number;
  lighting: PreviewLightingSettings;
};

export const createPreviewRuntime = (defaultGeometry: GeometryType): PreviewRuntime => ({
  backend: null,
  eventState: createPreviewEventState(),
  selectedGeometry: defaultGeometry,
  inspectionMode: "material",
  pendingSize: null,
  loadToken: 0,
  lighting: { ...DEFAULT_LIGHTING },
});

export const applyGeometry = (runtime: PreviewRuntime) => {
  if (!runtime.backend) {
    return;
  }
  runtime.backend.renderer.setGeometry(runtime.selectedGeometry);
};

export const applySize = (runtime: PreviewRuntime, width: number, height: number) => {
  if (!runtime.backend) {
    runtime.pendingSize = { width, height };
    return;
  }
  runtime.backend.renderer.resize(width, height);
};

export const applyLighting = (runtime: PreviewRuntime) => {
  if (!runtime.backend) {
    return;
  }
  runtime.backend.renderer.setLighting(runtime.lighting);
};

export const applyInspection = (runtime: PreviewRuntime) => {
  if (!runtime.backend) {
    return;
  }
  runtime.backend.renderer.setInspectionMode(runtime.inspectionMode);
};
