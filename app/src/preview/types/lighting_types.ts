// Path: app/src/preview/types/lighting_types.ts
// Description: Preview lighting type definitions.

export type PreviewLightingMode = "studio" | "soft" | "dramatic";

export type PreviewLightingSettings = {
  mode: PreviewLightingMode;
  intensity: number;
  exposure: number;
};

export const DEFAULT_LIGHTING: PreviewLightingSettings = {
  mode: "soft",
  intensity: 1.5,
  exposure: 0.9,
};

export const lightingModeToIndex = (mode: PreviewLightingMode): number => {
  switch (mode) {
    case "soft":
      return 1;
    case "dramatic":
      return 2;
    case "studio":
    default:
      return 0;
  }
};
