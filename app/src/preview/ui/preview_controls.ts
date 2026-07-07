// Path: app/src/preview/ui/preview_controls.ts
// Description: Preview UI control bindings.

import { createLogger } from "../../obs/log";
import type { GeometryType } from "../types/geometry_types";
import {
  INSPECTION_MODES,
  inspectionModeLabel,
  type PreviewInspectionMode,
} from "../types/inspection_types";

const logger = createLogger("ui.preview");

type GeometryControls = {
  getSelected: () => GeometryType;
  setGeometry: (geometry: GeometryType) => void;
};

export const createInspectionControls = (
  defaultMode: PreviewInspectionMode,
  onChange: (mode: PreviewInspectionMode) => void,
) => {
  const button = document.querySelector<HTMLButtonElement>("#preview-inspection-mode");
  if (!button) {
    return;
  }
  let index = Math.max(0, INSPECTION_MODES.indexOf(defaultMode));
  const apply = () => {
    const mode = INSPECTION_MODES[index];
    button.textContent = `Map: ${inspectionModeLabel(mode)}`;
    button.dataset.value = mode;
    onChange(mode);
  };
  button.addEventListener("click", () => {
    index = (index + 1) % INSPECTION_MODES.length;
    logger.info("inspection_mode_change", { mode: INSPECTION_MODES[index] });
    apply();
  });
  apply();
};

export const createGeometryControls = (
  defaultGeometry: GeometryType,
  onChange: (geometry: GeometryType) => void,
): GeometryControls => {
  const buttons = Array.from(
    document.querySelectorAll<HTMLButtonElement>(".preview-control[data-geometry]"),
  );
  let selected: GeometryType = defaultGeometry;

  const applyGeometry = (next: GeometryType) => {
    selected = next;
    onChange(next);
    buttons.forEach((button) => {
      const active = button.dataset.geometry === next;
      button.classList.toggle("is-active", active);
    });
  };

  buttons.forEach((button) => {
    button.addEventListener("click", () => {
      const next = button.dataset.geometry as GeometryType | undefined;
      if (next) {
        logger.info("geometry_change", { geometry: next });
        applyGeometry(next);
      }
    });
  });

  applyGeometry(defaultGeometry);

  return {
    getSelected: () => selected,
    setGeometry: applyGeometry,
  };
};
