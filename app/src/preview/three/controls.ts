// Path: app/src/preview/three/controls.ts
// Description: Three.js orbit controls setup.

import type { PerspectiveCamera, WebGLRenderer } from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";

export const createOrbitControls = (
  camera: PerspectiveCamera,
  renderer: WebGLRenderer,
) => {
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;
  controls.dampingFactor = 0.08;
  controls.minDistance = 1.4;
  controls.maxDistance = 6;
  controls.target.set(0, 0, 0);
  controls.update();
  return controls;
};
