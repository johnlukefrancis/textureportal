// Path: app/src/preview/types/inspection_types.ts
// Description: Preview map inspection mode definitions.

export type PreviewInspectionMode =
  | "material"
  | "base_color"
  | "normal"
  | "ao"
  | "roughness"
  | "metallic"
  | "height";

export const INSPECTION_MODES: PreviewInspectionMode[] = [
  "material",
  "base_color",
  "normal",
  "ao",
  "roughness",
  "metallic",
  "height",
];

export const inspectionModeLabel = (mode: PreviewInspectionMode): string => {
  switch (mode) {
    case "base_color":
      return "Base";
    case "normal":
      return "Normal";
    case "ao":
      return "AO";
    case "roughness":
      return "Rough";
    case "metallic":
      return "Metal";
    case "height":
      return "Height";
    case "material":
    default:
      return "Material";
  }
};
