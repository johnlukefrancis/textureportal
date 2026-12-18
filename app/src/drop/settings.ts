import { createLogger } from "../obs/log";
import type { MaterialProfileId, SurfaceIntent } from "../gen/textureportal_contract";
import { isTauriRuntime } from "../platform/runtime";
import {
  DEFAULT_PROFILE_INDEX,
  DEFAULTS,
  PROFILE_DEFAULTS,
  PROFILE_DISPLAY,
  PROFILE_VALUES,
} from "./settings_defaults";
import { setupModeButton, setupSlider } from "./settings_controls";

type DropSettings = {
  getIntent: () => SurfaceIntent;
  reset: () => void;
  applyIntent: (intent: SurfaceIntent) => void;
  setRegenerateEnabled: (enabled: boolean) => void;
  onRegenerate: (handler: () => void) => void;
  onReset: (handler: () => void) => void;
};

const logger = createLogger("ui.drop.settings");

const sourceValues: SurfaceIntent["source_mode"][] = ["auto", "albedo", "lit_capture"];
const sourceDisplay = ["Auto", "Albedo", "Lit"];
const semanticsValues: SurfaceIntent["material_semantics"][] = ["dielectric", "conductor", "mixed"];
const semanticsDisplay = ["Dielectric", "Conductor", "Mixed"];
const polarityValues: SurfaceIntent["structure_polarity"][] = [
  "light_is_high",
  "dark_is_high",
  "auto",
];
const polarityDisplay = ["Light High", "Dark High", "Auto"];
const computeValues: SurfaceIntent["compute_backend"][] = ["auto", "gpu", "cpu"];
const computeDisplay = ["Auto", "GPU", "CPU"];

const defaultIndex = <T extends string>(values: T[], value: T) => {
  const index = values.indexOf(value);
  return index < 0 ? 0 : index;
};

export const initDropSettings = (): DropSettings => {
  const tileSpan = setupSlider("tile-span", "tile-span-value", DEFAULTS.tile_span_m.x_m, 2);
  const relief = setupSlider(
    "relief-amplitude",
    "relief-amplitude-value",
    DEFAULTS.relief_amplitude_m,
    3,
  );
  const aoDistance = setupSlider("ao-distance", "ao-distance-value", DEFAULTS.ao_distance_m, 3);
  const roughnessBaseline = setupSlider(
    "roughness-baseline",
    "roughness-baseline-value",
    DEFAULTS.roughness_prior.baseline,
    2,
  );
  const roughnessVariation = setupSlider(
    "roughness-variation",
    "roughness-variation-value",
    DEFAULTS.roughness_prior.variation,
    2,
  );
  const engineValues: SurfaceIntent["engine"][] = isTauriRuntime()
    ? ["auto", "neural", "algorithmic"]
    : ["auto", "algorithmic"];
  const engineDisplay = isTauriRuntime() ? ["Auto", "Neural", "Classic"] : ["Auto", "Classic"];
  const engine = setupModeButton({
    id: "engine-mode",
    label: "Engine",
    values: engineValues,
    display: engineDisplay,
    defaultIndex: defaultIndex(engineValues, DEFAULTS.engine),
  });
  const source = setupModeButton({
    id: "source-mode",
    label: "Source",
    values: sourceValues,
    display: sourceDisplay,
    defaultIndex: defaultIndex(sourceValues, DEFAULTS.source_mode),
  });
  const profile = setupModeButton({
    id: "material-profile",
    label: "Profile",
    values: PROFILE_VALUES,
    display: PROFILE_DISPLAY,
    defaultIndex: DEFAULT_PROFILE_INDEX,
    onChange: (profileId) => {
      applyProfileDefaults(profileId);
    },
  });
  const semantics = setupModeButton({
    id: "material-semantics",
    label: "Metal",
    values: semanticsValues,
    display: semanticsDisplay,
    defaultIndex: defaultIndex(semanticsValues, DEFAULTS.material_semantics),
  });
  const polarity = setupModeButton({
    id: "structure-polarity",
    label: "Polarity",
    values: polarityValues,
    display: polarityDisplay,
    defaultIndex: defaultIndex(polarityValues, DEFAULTS.structure_polarity),
  });
  const compute = setupModeButton({
    id: "compute-mode",
    label: "Compute",
    values: computeValues,
    display: computeDisplay,
    defaultIndex: defaultIndex(computeValues, DEFAULTS.compute_backend),
  });
  const maskPath = document.querySelector<HTMLInputElement>("#metallic-mask-path");
  const regenerate = document.querySelector<HTMLButtonElement>("#settings-regenerate");
  const reset = document.querySelector<HTMLButtonElement>("#settings-reset");
  if (!maskPath || !regenerate || !reset) {
    throw new Error("Missing settings controls.");
  }

  const clearProfileOverrides = () => {
    tileSpan.setOverridden(false);
    relief.setOverridden(false);
    aoDistance.setOverridden(false);
    roughnessBaseline.setOverridden(false);
    roughnessVariation.setOverridden(false);
    semantics.setOverridden(false);
    polarity.setOverridden(false);
  };

  const applyProfileDefaults = (profileId: MaterialProfileId) => {
    const defaults = PROFILE_DEFAULTS[profileId];
    tileSpan.setValue(defaults.tile_span_m.x_m);
    relief.setValue(defaults.relief_amplitude_m);
    aoDistance.setValue(defaults.ao_distance_m);
    roughnessBaseline.setValue(defaults.roughness_prior.baseline);
    roughnessVariation.setValue(defaults.roughness_prior.variation);
    semantics.setValue(defaults.material_semantics);
    polarity.setValue(defaults.structure_polarity);
    if (defaults.material_semantics !== "mixed") {
      maskPath.value = "";
    }
    profile.setOverridden(false);
    clearProfileOverrides();
  };

  const getIntent = (): SurfaceIntent => {
    const mask = maskPath.value.trim();
    return {
      source_mode: source.getValue(),
      material_profile: profile.getValue(),
      material_semantics: semantics.getValue(),
      tile_span_m: {
        x_m: tileSpan.getValue(),
        y_m: tileSpan.getValue(),
      },
      relief_amplitude_m: relief.getValue(),
      structure_polarity: polarity.getValue(),
      ao_distance_m: aoDistance.getValue(),
      roughness_prior: {
        baseline: roughnessBaseline.getValue(),
        variation: roughnessVariation.getValue(),
      },
      metallic_mask: mask ? { path: mask, white_is_metal: true } : null,
      compute_backend: compute.getValue(),
      engine: engine.getValue(),
    };
  };

  const resetAll = () => {
    logger.info("settings_reset");
    tileSpan.setValue(DEFAULTS.tile_span_m.x_m);
    relief.setValue(DEFAULTS.relief_amplitude_m);
    aoDistance.setValue(DEFAULTS.ao_distance_m);
    roughnessBaseline.setValue(DEFAULTS.roughness_prior.baseline);
    roughnessVariation.setValue(DEFAULTS.roughness_prior.variation);
    engine.reset();
    source.reset();
    profile.reset();
    semantics.reset();
    polarity.reset();
    compute.reset();
    maskPath.value = "";
    clearProfileOverrides();
  };

  return {
    getIntent,
    reset: resetAll,
    applyIntent: (intent) => {
      tileSpan.setValue(intent.tile_span_m.x_m);
      relief.setValue(intent.relief_amplitude_m);
      aoDistance.setValue(intent.ao_distance_m);
      roughnessBaseline.setValue(intent.roughness_prior.baseline);
      roughnessVariation.setValue(intent.roughness_prior.variation);
      engine.setValue(intent.engine);
      source.setValue(intent.source_mode);
      profile.setValue(intent.material_profile);
      semantics.setValue(intent.material_semantics);
      polarity.setValue(intent.structure_polarity);
      compute.setValue(intent.compute_backend);
      maskPath.value = intent.metallic_mask?.path ?? "";
      markProfileOverrides(intent);
    },
    setRegenerateEnabled: (enabled) => {
      regenerate.disabled = !enabled;
    },
    onRegenerate: (handler) => {
      regenerate.addEventListener("click", () => {
        logger.info("regenerate_requested");
        handler();
      });
    },
    onReset: (handler) => {
      reset.addEventListener("click", handler);
    },
  };

  function markProfileOverrides(intent: SurfaceIntent) {
    const defaults = PROFILE_DEFAULTS[intent.material_profile];
    const numberDiffers = (a: number, b: number) => Math.abs(a - b) > 0.000001;
    tileSpan.setOverridden(
      numberDiffers(intent.tile_span_m.x_m, defaults.tile_span_m.x_m) ||
        numberDiffers(intent.tile_span_m.y_m, defaults.tile_span_m.y_m),
    );
    relief.setOverridden(numberDiffers(intent.relief_amplitude_m, defaults.relief_amplitude_m));
    aoDistance.setOverridden(numberDiffers(intent.ao_distance_m, defaults.ao_distance_m));
    roughnessBaseline.setOverridden(
      numberDiffers(intent.roughness_prior.baseline, defaults.roughness_prior.baseline),
    );
    roughnessVariation.setOverridden(
      numberDiffers(intent.roughness_prior.variation, defaults.roughness_prior.variation),
    );
    semantics.setOverridden(intent.material_semantics !== defaults.material_semantics);
    polarity.setOverridden(intent.structure_polarity !== defaults.structure_polarity);
    profile.setOverridden(false);
  }
};

export type { DropSettings };
