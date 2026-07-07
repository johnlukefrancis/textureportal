// Path: app/src/preview/three/lighting.ts
// Description: Three.js preview lighting rig and environment setup.

import * as THREE from "three";
import type { PreviewLightingSettings } from "../types/lighting_types";

type LightPreset = {
  ambient: number;
  hemi: number;
  key: { direction: THREE.Vector3; color: THREE.Color; intensity: number };
  fill: { direction: THREE.Vector3; color: THREE.Color; intensity: number };
  rim: { direction: THREE.Vector3; color: THREE.Color; intensity: number };
  back: { direction: THREE.Vector3; color: THREE.Color; intensity: number };
};

export type PreviewLightingRig = {
  envTexture: THREE.DataTexture;
  setLighting: (settings: PreviewLightingSettings) => void;
};

const ENV_BASE_INTENSITY = 0.08;
const ENV_INTENSITY_SCALE = 0.05;
const AMBIENT_SHARE = 0.6;
const HEMI_SHARE = 1.0;

const createPreset = (
  keyDir: [number, number, number],
  fillDir: [number, number, number],
  rimDir: [number, number, number],
  keyColor: [number, number, number],
  fillColor: [number, number, number],
  rimColor: [number, number, number],
  backColor: [number, number, number],
): LightPreset => ({
  ambient: AMBIENT_SHARE,
  hemi: HEMI_SHARE,
  key: {
    direction: new THREE.Vector3(...keyDir).normalize(),
    color: new THREE.Color(...keyColor),
    intensity: 1,
  },
  fill: {
    direction: new THREE.Vector3(...fillDir).normalize(),
    color: new THREE.Color(...fillColor),
    intensity: 1,
  },
  rim: {
    direction: new THREE.Vector3(...rimDir).normalize(),
    color: new THREE.Color(...rimColor),
    intensity: 1,
  },
  back: {
    direction: new THREE.Vector3(...keyDir).normalize().negate(),
    color: new THREE.Color(...backColor),
    intensity: 0.65,
  },
});

const LIGHT_PRESETS: Record<PreviewLightingSettings["mode"], LightPreset> = {
  studio: createPreset(
    [0.6, 0.7, 0.4],
    [-0.4, 0.3, -0.6],
    [0.0, -0.6, -0.8],
    [1.0, 1.0, 1.0],
    [0.45, 0.6, 0.9],
    [0.6, 0.6, 0.6],
    [0.5, 0.55, 0.6],
  ),
  soft: createPreset(
    [0.4, 0.8, 0.2],
    [-0.2, 0.2, -0.7],
    [0.0, -0.4, -0.8],
    [1.0, 1.0, 1.0],
    [0.5, 0.65, 0.95],
    [0.5, 0.5, 0.5],
    [0.45, 0.55, 0.65],
  ),
  dramatic: createPreset(
    [0.7, 0.5, 0.2],
    [-0.2, 0.1, -0.9],
    [0.0, -0.8, -0.4],
    [1.0, 0.95, 0.9],
    [0.35, 0.45, 0.7],
    [0.35, 0.35, 0.35],
    [0.35, 0.4, 0.45],
  ),
};

const createGradientEnvironmentTexture = (): THREE.DataTexture => {
  const width = 32;
  const height = 16;
  const data = new Uint8Array(width * height * 4);
  const sky = new THREE.Color(0.38, 0.46, 0.58);
  const ground = new THREE.Color(0.05, 0.06, 0.08);
  const color = new THREE.Color();

  for (let y = 0; y < height; y += 1) {
    const t = 1 - y / (height - 1);
    color.copy(ground).lerp(sky, t).convertLinearToSRGB();
    const r = Math.min(255, Math.max(0, Math.round(color.r * 255)));
    const g = Math.min(255, Math.max(0, Math.round(color.g * 255)));
    const b = Math.min(255, Math.max(0, Math.round(color.b * 255)));
    for (let x = 0; x < width; x += 1) {
      const index = (y * width + x) * 4;
      data[index] = r;
      data[index + 1] = g;
      data[index + 2] = b;
      data[index + 3] = 255;
    }
  }

  const texture = new THREE.DataTexture(data, width, height, THREE.RGBAFormat);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.mapping = THREE.EquirectangularReflectionMapping;
  texture.wrapS = THREE.ClampToEdgeWrapping;
  texture.wrapT = THREE.ClampToEdgeWrapping;
  texture.magFilter = THREE.LinearFilter;
  texture.minFilter = THREE.LinearFilter;
  texture.needsUpdate = true;
  return texture;
};

export const createPreviewLightingRig = (
  scene: THREE.Scene,
  renderer: THREE.WebGLRenderer,
): PreviewLightingRig => {
  const envTexture = createGradientEnvironmentTexture();
  scene.environment = envTexture;

  const ambient = new THREE.AmbientLight(0xffffff, 0.18);
  scene.add(ambient);
  const hemi = new THREE.HemisphereLight(0xffffff, 0x1e2a3a, 0.65);
  scene.add(hemi);
  const key = new THREE.DirectionalLight(0xffffff, 1.1);
  scene.add(key);
  const fill = new THREE.DirectionalLight(0x7aa0ff, 0.5);
  scene.add(fill);
  const rim = new THREE.DirectionalLight(0xffffff, 0.35);
  scene.add(rim);
  const back = new THREE.DirectionalLight(0x9fb8ff, 0.2);
  scene.add(back);

  const directionalTarget = new THREE.Object3D();
  directionalTarget.position.set(0, 0, 0);
  scene.add(directionalTarget);

  const applyDirectional = (
    light: THREE.DirectionalLight,
    config: { direction: THREE.Vector3; color: THREE.Color; intensity: number },
    intensity: number,
  ) => {
    light.position.copy(config.direction);
    light.target = directionalTarget;
    light.color.copy(config.color);
    light.intensity = config.intensity * intensity;
  };

  const setLighting = (settings: PreviewLightingSettings) => {
    const intensity = Number.isFinite(settings.intensity) ? settings.intensity : 1;
    renderer.toneMappingExposure = Number.isFinite(settings.exposure)
      ? settings.exposure
      : 1.1;
    const preset = LIGHT_PRESETS[settings.mode] ?? LIGHT_PRESETS.studio;
    const envIntensity = ENV_BASE_INTENSITY + ENV_INTENSITY_SCALE * intensity;
    ambient.intensity = preset.ambient * envIntensity;
    hemi.intensity = preset.hemi * envIntensity;
    applyDirectional(key, preset.key, intensity);
    applyDirectional(fill, preset.fill, intensity);
    applyDirectional(rim, preset.rim, intensity);
    applyDirectional(back, preset.back, intensity);
  };

  return { envTexture, setLighting };
};
