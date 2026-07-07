// Path: app/src/drop/settings_defaults.ts
// Description: Surface intent defaults loaded from the Rust-owned profile catalog.

import profileCatalogJson from "../gen/material_profile_catalog.json";
import type {
  MaterialProfileCatalogEntry,
  MaterialProfileId,
  SurfaceIntent,
} from "../gen/textureportal_contract";

// TODO(ts-precision): generated JSON imports do not carry the ts-rs contract shape.
export const PROFILE_CATALOG = profileCatalogJson as unknown as MaterialProfileCatalogEntry[];

export const PROFILE_VALUES = PROFILE_CATALOG.map((entry) => entry.id);
export const PROFILE_DISPLAY = PROFILE_CATALOG.map((entry) => entry.display);

const defaultProfile = "unclassified_generic" satisfies MaterialProfileId;
const defaultEntry = PROFILE_CATALOG.find((entry) => entry.id === defaultProfile);
if (!defaultEntry) {
  throw new Error("Generated material profile catalog is missing the generic default.");
}

export const DEFAULTS: SurfaceIntent = defaultEntry.defaults;
export const DEFAULT_PROFILE_INDEX = PROFILE_VALUES.indexOf(defaultProfile);

export const PROFILE_DEFAULTS = Object.fromEntries(
  PROFILE_CATALOG.map((entry) => [entry.id, entry.defaults]),
) as Record<MaterialProfileId, SurfaceIntent>;
