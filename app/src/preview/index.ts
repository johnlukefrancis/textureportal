// Path: app/src/preview/index.ts
// Description: Preview module entry.

import type { GeometryType } from "./types/geometry_types";
import { createGeometryControls, createInspectionControls } from "./ui/preview_controls";
import { setupPreviewLightingControls } from "./ui/preview_lighting_controls";
import {
  applyGeometry,
  applyInspection,
  applySize,
  createPreviewRuntime,
} from "./core/preview_runtime";
import { setupPreviewListeners } from "./core/preview_listeners";
import { setupPreviewBackend } from "./core/preview_setup";

const DEFAULT_GEOMETRY: GeometryType = "sphere";

export const initPreview = () => {
  const canvasHost = document.querySelector<HTMLElement>(".preview-canvas");
  if (!canvasHost) {
    return;
  }

  const runtime = createPreviewRuntime(DEFAULT_GEOMETRY);
  const controls = createGeometryControls(DEFAULT_GEOMETRY, (geometry) => {
    runtime.selectedGeometry = geometry;
    applyGeometry(runtime);
  });
  runtime.selectedGeometry = controls.getSelected();
  createInspectionControls("material", (mode) => {
    runtime.inspectionMode = mode;
    applyInspection(runtime);
  });

  setupPreviewLightingControls(runtime);

  const resizeObserver = new ResizeObserver((entries) => {
    entries.forEach((entry) => {
      const { width, height } = entry.contentRect;
      applySize(runtime, width, height);
    });
  });
  resizeObserver.observe(canvasHost);

  setupPreviewListeners(runtime);
  setupPreviewBackend(runtime, canvasHost);
};
