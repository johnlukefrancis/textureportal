// Path: app/src/preview/three/geometry.ts
// Description: Three.js geometry creation.

import * as THREE from "three";

import type { GeometryType } from "../types/geometry_types";

const PLANE_THICKNESS = 0.08;

export const createGeometry = (geometry: GeometryType): THREE.BufferGeometry => {
  switch (geometry) {
    case "cube":
      return new THREE.BoxGeometry(1.2, 1.2, 1.2, 1, 1, 1);
    case "plane":
      return new THREE.BoxGeometry(1.8, 1.8, PLANE_THICKNESS, 1, 1, 1);
    case "sphere":
    default:
      return new THREE.SphereGeometry(0.9, 64, 48);
  }
};

export const ensureUv2 = (geometry: THREE.BufferGeometry) => {
  const uv = geometry.attributes.uv as THREE.BufferAttribute | undefined;
  if (!uv) {
    return;
  }
  if (geometry.attributes.uv2) {
    return;
  }
  geometry.setAttribute("uv2", uv.clone());
};
