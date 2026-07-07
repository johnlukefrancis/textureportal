// Path: app/src/preview/three/inspection_materials.ts
// Description: Three.js material builders for Preview map inspection modes.

import * as THREE from "three";
import type { PreviewInspectionMode } from "../types/inspection_types";

export type PreviewMaps = {
  baseColor: THREE.Texture;
  normal: THREE.Texture;
  orm: THREE.Texture;
  height: THREE.Texture;
};

const createOrmInspectionMaterial = (maps: PreviewMaps, channel: number) =>
  new THREE.ShaderMaterial({
    uniforms: {
      mapTexture: { value: maps.orm },
      channelIndex: { value: channel },
    },
    vertexShader:
      "varying vec2 vUv; void main(){ vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
    fragmentShader:
      "uniform sampler2D mapTexture; uniform int channelIndex; varying vec2 vUv; void main(){ vec3 c = texture2D(mapTexture, vUv).rgb; float v = channelIndex == 0 ? c.r : (channelIndex == 1 ? c.g : c.b); gl_FragColor = vec4(vec3(v), 1.0); }",
  });

export const applyPreviewMaterialSide = (target: THREE.Material) => {
  target.side = THREE.FrontSide;
  target.needsUpdate = true;
};

export const materialForInspection = (
  maps: PreviewMaps,
  inspectionMode: PreviewInspectionMode,
): THREE.Material => {
  if (inspectionMode === "base_color") {
    return new THREE.MeshBasicMaterial({ map: maps.baseColor });
  }
  if (inspectionMode === "normal") {
    return new THREE.MeshBasicMaterial({ map: maps.normal });
  }
  if (inspectionMode === "height") {
    return new THREE.MeshBasicMaterial({ map: maps.height });
  }
  if (inspectionMode === "ao") {
    return createOrmInspectionMaterial(maps, 0);
  }
  if (inspectionMode === "roughness") {
    return createOrmInspectionMaterial(maps, 1);
  }
  if (inspectionMode === "metallic") {
    return createOrmInspectionMaterial(maps, 2);
  }

  const nextMaterial = new THREE.MeshStandardMaterial({
    map: maps.baseColor,
    normalMap: maps.normal,
    aoMap: maps.orm,
    roughnessMap: maps.orm,
    metalnessMap: maps.orm,
    roughness: 1,
    metalness: 1,
  });
  applyPreviewMaterialSide(nextMaterial);
  nextMaterial.normalScale = new THREE.Vector2(1, -1);
  nextMaterial.aoMapIntensity = 1;
  return nextMaterial;
};
