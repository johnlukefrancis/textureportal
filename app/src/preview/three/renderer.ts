// Path: app/src/preview/three/renderer.ts
// Description: Three.js renderer setup.

import * as THREE from "three";
import { createGeometry, ensureUv2 } from "./geometry";
import {
  applyPreviewMaterialSide,
  materialForInspection,
  type PreviewMaps,
} from "./inspection_materials";
import { createPreviewLightingRig } from "./lighting";
import type { GeometryType } from "../types/geometry_types";
import type { PreviewLightingSettings } from "../types/lighting_types";
import type { PreviewInspectionMode } from "../types/inspection_types";
import { loadPlaceholderBaseColor } from "./textures";

export type PreviewRenderer = {
  renderer: THREE.WebGLRenderer;
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  mesh: THREE.Mesh;
  setGeometry: (geometry: GeometryType) => void;
  setMaterialMaps: (maps: PreviewMaps) => void;
  setInspectionMode: (mode: PreviewInspectionMode) => void;
  setLighting: (settings: PreviewLightingSettings) => void;
  resize: (width: number, height: number) => void;
  dispose: () => void;
};

export const createPreviewRenderer = (host: HTMLElement): PreviewRenderer => {
  host.innerHTML = "";
  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: false });
  renderer.setPixelRatio(window.devicePixelRatio);
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.1;
  renderer.setClearColor(0x0f1520, 1);
  host.appendChild(renderer.domElement);

  const scene = new THREE.Scene();
  scene.background = new THREE.Color(0x0f1520);

  const camera = new THREE.PerspectiveCamera(45, 1, 0.1, 50);
  camera.position.set(2.2, 1.6, 2.2);

  const lightingRig = createPreviewLightingRig(scene, renderer);

  const createCheckerTexture = () => {
    const size = 64;
    const cellSize = 8;
    const data = new Uint8Array(size * size * 4);
    for (let y = 0; y < size; y += 1) {
      for (let x = 0; x < size; x += 1) {
        const isLight = (Math.floor(x / cellSize) + Math.floor(y / cellSize)) % 2 === 0;
        const color = isLight ? [236, 244, 255, 255] : [146, 178, 255, 255];
        const index = (y * size + x) * 4;
        data[index] = color[0];
        data[index + 1] = color[1];
        data[index + 2] = color[2];
        data[index + 3] = color[3];
      }
    }
    const texture = new THREE.DataTexture(data, size, size);
    texture.colorSpace = THREE.SRGBColorSpace;
    texture.wrapS = THREE.RepeatWrapping;
    texture.wrapT = THREE.RepeatWrapping;
    texture.repeat.set(2, 2);
    texture.magFilter = THREE.NearestFilter;
    texture.minFilter = THREE.LinearMipMapLinearFilter;
    texture.needsUpdate = true;
    return texture;
  };

  const checkerTexture = createCheckerTexture();
  const material = new THREE.MeshStandardMaterial({
    color: 0xffffff,
    map: checkerTexture,
    roughness: 0.8,
    metalness: 0,
  });
  let currentGeometry: GeometryType = "sphere";
  const geometry = createGeometry(currentGeometry);
  ensureUv2(geometry);
  const mesh: THREE.Mesh<THREE.BufferGeometry, THREE.Material> = new THREE.Mesh(geometry, material);
  scene.add(mesh);
  let currentMaps: PreviewMaps | null = null;
  let inspectionMode: PreviewInspectionMode = "material";

  applyPreviewMaterialSide(material);

  void loadPlaceholderBaseColor(renderer)
    .then((baseColor) => {
      const placeholderMaterial = new THREE.MeshStandardMaterial({
        map: baseColor,
        roughness: 1,
        metalness: 0,
      });
      applyPreviewMaterialSide(placeholderMaterial);
      const previous = mesh.material;
      mesh.material = placeholderMaterial;
      previous.dispose();
    })
    .catch((error) => {
      console.warn("[preview] failed to load placeholder texture", error);
    });

  const setGeometry = (next: GeometryType) => {
    currentGeometry = next;
    const nextGeometry = createGeometry(next);
    ensureUv2(nextGeometry);
    mesh.geometry.dispose();
    mesh.geometry = nextGeometry;
    if (mesh.material instanceof THREE.MeshStandardMaterial) {
      applyPreviewMaterialSide(mesh.material);
    }
  };

  const setMaterialMaps = (maps: PreviewMaps) => {
    currentMaps = maps;
    const nextMaterial = materialForInspection(maps, inspectionMode);
    const previous = mesh.material;
    mesh.material = nextMaterial;
    previous.dispose();
  };

  const setInspectionMode = (mode: PreviewInspectionMode) => {
    inspectionMode = mode;
    if (currentMaps) {
      const nextMaterial = materialForInspection(currentMaps, inspectionMode);
      const previous = mesh.material;
      mesh.material = nextMaterial;
      previous.dispose();
    }
  };

  const resize = (width: number, height: number) => {
    if (width <= 0 || height <= 0) {
      return;
    }
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
  };

  const dispose = () => {
    mesh.geometry.dispose();
    mesh.material.dispose();
    checkerTexture.dispose();
    lightingRig.envTexture.dispose();
    renderer.dispose();
  };

  return {
    renderer,
    scene,
    camera,
    mesh,
    setGeometry,
    setMaterialMaps,
    setInspectionMode,
    setLighting: lightingRig.setLighting,
    resize,
    dispose,
  };
};
