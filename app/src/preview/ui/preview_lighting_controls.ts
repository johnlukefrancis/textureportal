// Path: app/src/preview/ui/preview_lighting_controls.ts
// Description: Preview lighting control bindings.

import { createLogger } from "../../obs/log";
import { createThrottledLog } from "../../obs/log_throttle";
import { DEFAULT_LIGHTING, type PreviewLightingMode } from "../types/lighting_types";
import { applyLighting } from "../core/preview_runtime";
import type { PreviewRuntime } from "../core/preview_runtime";

const logger = createLogger("ui.preview");

const formatIntensity = (value: number) => value.toFixed(2);
const formatMode = (mode: PreviewLightingMode) =>
  mode.charAt(0).toUpperCase() + mode.slice(1);

/** Setup collapse toggle for lighting panel */
const setupLightingToggle = () => {
  const panel = document.querySelector<HTMLElement>(".preview-lighting");
  const toggle = document.querySelector<HTMLButtonElement>(".preview-lighting-toggle");

  if (!panel || !toggle) return;

  toggle.addEventListener("click", () => {
    const isCollapsed = panel.classList.toggle("is-collapsed");
    toggle.setAttribute("aria-expanded", String(!isCollapsed));
  });
};

export const setupPreviewLightingControls = (runtime: PreviewRuntime) => {
  setupLightingToggle();

  const modeButton = document.querySelector<HTMLButtonElement>("#preview-lighting-mode");
  const intensityInput = document.querySelector<HTMLInputElement>(
    "#preview-lighting-intensity",
  );
  const intensityValue = document.querySelector<HTMLOutputElement>(
    "#preview-lighting-intensity-value",
  );
  const exposureInput = document.querySelector<HTMLInputElement>("#preview-exposure");
  const exposureValue = document.querySelector<HTMLOutputElement>(
    "#preview-exposure-value",
  );

  if (
    !modeButton ||
    !intensityInput ||
    !intensityValue ||
    !exposureInput ||
    !exposureValue
  ) {
    return;
  }

  intensityInput.value = DEFAULT_LIGHTING.intensity.toString();
  intensityValue.textContent = formatIntensity(DEFAULT_LIGHTING.intensity);
  exposureInput.value = DEFAULT_LIGHTING.exposure.toString();
  exposureValue.textContent = formatIntensity(DEFAULT_LIGHTING.exposure);

  const modes: PreviewLightingMode[] = ["studio", "soft", "dramatic"];
  let modeIndex = Math.max(0, modes.indexOf(DEFAULT_LIGHTING.mode));
  modeButton.textContent = `Lighting: ${formatMode(modes[modeIndex])}`;

  const logLighting = createThrottledLog(
    (msg, fields) => logger.info(msg, fields),
    300,
  );

  const updateLighting = () => {
    const mode = modes[modeIndex];
    const intensity = Number.parseFloat(intensityInput.value);
    const exposure = Number.parseFloat(exposureInput.value);
    runtime.lighting = {
      mode,
      intensity: Number.isFinite(intensity) ? intensity : DEFAULT_LIGHTING.intensity,
      exposure: Number.isFinite(exposure) ? exposure : DEFAULT_LIGHTING.exposure,
    };
    intensityValue.textContent = formatIntensity(runtime.lighting.intensity);
    exposureValue.textContent = formatIntensity(runtime.lighting.exposure);
    logLighting("lighting_change", {
      mode: runtime.lighting.mode,
      intensity: runtime.lighting.intensity,
      exposure: runtime.lighting.exposure,
    });
    applyLighting(runtime);
  };

  modeButton.addEventListener("click", () => {
    modeIndex = (modeIndex + 1) % modes.length;
    modeButton.textContent = `Lighting: ${formatMode(modes[modeIndex])}`;
    logger.info("lighting_mode_change", { mode: modes[modeIndex] });
    updateLighting();
  });
  intensityInput.addEventListener("input", updateLighting);
  exposureInput.addEventListener("input", updateLighting);
  updateLighting();
};
