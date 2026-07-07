// Path: app/src/preview/webgpu/orbit_camera.ts
// Description: Orbit camera controls for WebGPU.

import {
  createVec3,
  lookAt,
  multiplyMat4,
  perspective,
  setVec3,
  type Vec3,
} from "./camera_math";

type OrbitCamera = {
  position: Vec3;
  viewProjection: Float32Array;
  update: () => void;
  setAspect: (aspect: number) => void;
  dispose: () => void;
};

type OrbitCameraConfig = {
  canvas: HTMLCanvasElement;
  fov: number;
  aspect: number;
  near: number;
  far: number;
  minDistance: number;
  maxDistance: number;
};

const clamp = (value: number, min: number, max: number) =>
  Math.min(Math.max(value, min), max);

export const createOrbitCamera = (config: OrbitCameraConfig): OrbitCamera => {
  const { canvas, fov, aspect, near, far, minDistance, maxDistance } = config;
  canvas.style.touchAction = "none";

  const target = createVec3(0, 0, 0);
  const position = createVec3(2.2, 1.6, 2.2);
  const up = createVec3(0, 1, 0);
  let distance = Math.hypot(position.x, position.y, position.z);
  let theta = Math.atan2(position.x, position.z);
  let phi = Math.acos(position.y / distance);

  let isDragging = false;
  let lastX = 0;
  let lastY = 0;
  const rotateSpeed = 0.005;
  const zoomSpeed = 0.0025;
  const minPhi = 0.15;
  const maxPhi = Math.PI - 0.15;

  const view = new Float32Array(16);
  const projection = new Float32Array(16);
  const viewProjection = new Float32Array(16);
  perspective(projection, fov, aspect, near, far);

  const updatePosition = () => {
    const sinPhi = Math.sin(phi);
    const cosPhi = Math.cos(phi);
    const sinTheta = Math.sin(theta);
    const cosTheta = Math.cos(theta);
    setVec3(position, distance * sinPhi * sinTheta, distance * cosPhi, distance * sinPhi * cosTheta);
  };

  const update = () => {
    updatePosition();
    lookAt(view, position, target, up);
    multiplyMat4(viewProjection, projection, view);
  };

  const onPointerDown = (event: PointerEvent) => {
    if (event.button !== 0) {
      return;
    }
    isDragging = true;
    lastX = event.clientX;
    lastY = event.clientY;
    canvas.setPointerCapture(event.pointerId);
  };

  const onPointerMove = (event: PointerEvent) => {
    if (!isDragging) {
      return;
    }
    const dx = event.clientX - lastX;
    const dy = event.clientY - lastY;
    lastX = event.clientX;
    lastY = event.clientY;
    theta -= dx * rotateSpeed;
    phi = clamp(phi - dy * rotateSpeed, minPhi, maxPhi);
  };

  const stopDragging = (event: PointerEvent) => {
    if (!isDragging) {
      return;
    }
    isDragging = false;
    canvas.releasePointerCapture(event.pointerId);
  };

  const onWheel = (event: WheelEvent) => {
    event.preventDefault();
    distance = clamp(distance * (1 + event.deltaY * zoomSpeed), minDistance, maxDistance);
  };

  canvas.addEventListener("pointerdown", onPointerDown);
  canvas.addEventListener("pointermove", onPointerMove);
  canvas.addEventListener("pointerup", stopDragging);
  canvas.addEventListener("pointercancel", stopDragging);
  canvas.addEventListener("wheel", onWheel, { passive: false });

  const setAspect = (nextAspect: number) => {
    perspective(projection, fov, nextAspect, near, far);
  };

  const dispose = () => {
    canvas.removeEventListener("pointerdown", onPointerDown);
    canvas.removeEventListener("pointermove", onPointerMove);
    canvas.removeEventListener("pointerup", stopDragging);
    canvas.removeEventListener("pointercancel", stopDragging);
    canvas.removeEventListener("wheel", onWheel);
  };

  update();

  return {
    position,
    viewProjection,
    update,
    setAspect,
    dispose,
  };
};
