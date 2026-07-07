// Path: app/src/preview/webgpu/renderer.ts
// Description: WebGPU renderer implementation.

import type { GeometryType } from "../types/geometry_types";
import type { PreviewInspectionMode } from "../types/inspection_types";
import {
  DEFAULT_LIGHTING,
  lightingModeToIndex,
  type PreviewLightingSettings,
} from "../types/lighting_types";
import type { TextureUrlCandidates } from "../types/texture_urls";

import { createGeometryBuffers } from "./buffers";
import { createGpuContext } from "./gpu_context";
import { createGeometryData } from "./geometry";
import { createOrbitCamera } from "./orbit_camera";
import { createPreviewBindGroup, createPreviewPipeline } from "./pipeline";
import {
  createPlaceholderTextures,
  createPreviewSampler,
  loadPlaceholderTextures,
  loadPreviewTextures,
  type WebgpuPreviewTextures,
} from "./textures";

const CLEAR_COLOR = { r: 15 / 255, g: 21 / 255, b: 32 / 255, a: 1 };
const ENV_INTENSITY = 1;
const SPHERE_RADIUS = 0.9;
const TRIPLANAR_SCALE = 1 / (2 * SPHERE_RADIUS);

export type WebgpuPreviewRenderer = {
  kind: "webgpu";
  setGeometry: (geometry: GeometryType) => void;
  loadTextures: (urls: TextureUrlCandidates) => Promise<WebgpuPreviewTextures>;
  setMaterialMaps: (maps: WebgpuPreviewTextures) => void;
  setInspectionMode: (mode: PreviewInspectionMode) => void;
  setLighting: (settings: PreviewLightingSettings) => void;
  resize: (width: number, height: number) => void;
  dispose: () => void;
};


const destroyTextures = (textures: WebgpuPreviewTextures | null) => {
  if (!textures) {
    return;
  }
  textures.baseColor.destroy();
  textures.normal.destroy();
  textures.orm.destroy();
  textures.height.destroy();
};

export const createWebgpuPreviewRenderer = async (
  host: HTMLElement,
): Promise<WebgpuPreviewRenderer> => {
  host.innerHTML = "";
  const canvas = document.createElement("canvas");
  canvas.style.width = "100%";
  canvas.style.height = "100%";
  canvas.style.display = "block";
  host.appendChild(canvas);

  const gpu = await createGpuContext(canvas);
  const camera = createOrbitCamera({
    canvas,
    fov: (45 * Math.PI) / 180,
    aspect: 1,
    near: 0.1,
    far: 50,
    minDistance: 1.4,
    maxDistance: 6,
  });

  const { pipeline, bindGroupLayout } = createPreviewPipeline(gpu.device, gpu.format);
  const globalsBuffer = gpu.device.createBuffer({
    size: 112,
    usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
  });
  const sampler = createPreviewSampler(gpu.device);
  let textures: WebgpuPreviewTextures | null = createPlaceholderTextures(gpu.device);
  let bindGroup = createPreviewBindGroup(
    gpu.device,
    bindGroupLayout,
    globalsBuffer,
    sampler,
    textures,
  );
  void loadPlaceholderTextures(gpu.device)
    .then((placeholder) => {
      if (!running) {
        destroyTextures(placeholder);
        return;
      }
      const previous = textures;
      textures = placeholder;
      bindGroup = createPreviewBindGroup(
        gpu.device,
        bindGroupLayout,
        globalsBuffer,
        sampler,
        placeholder,
      );
      if (previous) {
        pendingDisposals.push(previous);
        scheduleDisposal();
      }
    })
    .catch((error) => {
      console.warn("[preview] failed to load placeholder texture", error);
    });

  let currentGeometry: GeometryType = "sphere";
  let geometry = createGeometryData(currentGeometry);
  let geometryBuffers = createGeometryBuffers(gpu.device, geometry);

  let depthTexture = gpu.device.createTexture({
    size: [1, 1, 1],
    format: "depth24plus",
    usage: GPUTextureUsage.RENDER_ATTACHMENT,
  });

  let lightingIntensity = DEFAULT_LIGHTING.intensity;
  let lightingMode = lightingModeToIndex(DEFAULT_LIGHTING.mode);
  let exposure = DEFAULT_LIGHTING.exposure;
  let inspectionMode = 0;
  let running = true;
  const pendingDisposals: WebgpuPreviewTextures[] = [];
  let disposalScheduled = false;

  const scheduleDisposal = () => {
    if (disposalScheduled || pendingDisposals.length === 0) {
      return;
    }
    disposalScheduled = true;
    void gpu.queue.onSubmittedWorkDone().then(() => {
      pendingDisposals.splice(0).forEach((entry) => destroyTextures(entry));
      disposalScheduled = false;
    });
  };

  const updateGlobals = () => {
    const data = new Float32Array(28);
    data.set(camera.viewProjection, 0);
    data[16] = camera.position.x;
    data[17] = camera.position.y;
    data[18] = camera.position.z;
    data[19] = inspectionMode;
    data[20] = 1;
    data[21] = 1;
    data[22] = lightingIntensity;
    data[23] = lightingMode;
    data[24] = exposure;
    data[25] = ENV_INTENSITY;
    const mappingMode = currentGeometry === "sphere" ? 1 : 0;
    data[26] = mappingMode;
    data[27] = mappingMode === 0 ? 0 : TRIPLANAR_SCALE;
    gpu.queue.writeBuffer(globalsBuffer, 0, data);
  };

  const render = () => {
    if (!running) {
      return;
    }
    camera.update();
    updateGlobals();

    const encoder = gpu.device.createCommandEncoder();
    const renderPass = encoder.beginRenderPass({
      colorAttachments: [
        {
          view: gpu.context.getCurrentTexture().createView(),
          clearValue: CLEAR_COLOR,
          loadOp: "clear",
          storeOp: "store",
        },
      ],
      depthStencilAttachment: {
        view: depthTexture.createView(),
        depthClearValue: 1,
        depthLoadOp: "clear",
        depthStoreOp: "store",
      },
    });
    renderPass.setPipeline(pipeline);
    renderPass.setBindGroup(0, bindGroup);
    renderPass.setVertexBuffer(0, geometryBuffers.vertexBuffer);
    renderPass.setIndexBuffer(geometryBuffers.indexBuffer, "uint32");
    renderPass.drawIndexed(geometryBuffers.indexCount, 1, 0, 0, 0);
    renderPass.end();

    gpu.queue.submit([encoder.finish()]);
    requestAnimationFrame(render);
  };

  const resize = (width: number, height: number) => {
    if (width <= 0 || height <= 0) {
      return;
    }
    const pixelRatio = window.devicePixelRatio || 1;
    gpu.configure(width, height, pixelRatio);
    camera.setAspect(width / height);
    depthTexture.destroy();
    depthTexture = gpu.device.createTexture({
      size: [Math.floor(width * pixelRatio), Math.floor(height * pixelRatio), 1],
      format: "depth24plus",
      usage: GPUTextureUsage.RENDER_ATTACHMENT,
    });
  };

  const setGeometry = (next: GeometryType) => {
    currentGeometry = next;
    geometry = createGeometryData(next);
    geometryBuffers.vertexBuffer.destroy();
    geometryBuffers.indexBuffer.destroy();
    geometryBuffers = createGeometryBuffers(gpu.device, geometry);
  };

  const loadTexturesForUrls = (urls: TextureUrlCandidates) => loadPreviewTextures(gpu.device, urls);

  const setMaterialMaps = (maps: WebgpuPreviewTextures) => {
    const previous = textures;
    textures = maps;
    bindGroup = createPreviewBindGroup(gpu.device, bindGroupLayout, globalsBuffer, sampler, maps);
    if (previous) {
      pendingDisposals.push(previous);
      scheduleDisposal();
    }
  };

  const setLighting = (settings: PreviewLightingSettings) => {
    lightingIntensity = Number.isFinite(settings.intensity) ? settings.intensity : 1;
    lightingMode = lightingModeToIndex(settings.mode);
    exposure = Number.isFinite(settings.exposure) ? settings.exposure : 1.1;
  };

  const setInspectionMode = (mode: PreviewInspectionMode) => {
    inspectionMode = inspectionModeToIndex(mode);
  };

  const dispose = () => {
    running = false;
    camera.dispose();
    geometryBuffers.vertexBuffer.destroy();
    geometryBuffers.indexBuffer.destroy();
    depthTexture.destroy();
    destroyTextures(textures);
    pendingDisposals.splice(0).forEach((entry) => destroyTextures(entry));
  };

  resize(host.clientWidth, host.clientHeight);
  requestAnimationFrame(render);

  return {
    kind: "webgpu",
    setGeometry,
    loadTextures: loadTexturesForUrls,
    setMaterialMaps,
    setInspectionMode,
    setLighting,
    resize,
    dispose,
  };
};

const inspectionModeToIndex = (mode: PreviewInspectionMode): number => {
  switch (mode) {
    case "base_color":
      return 1;
    case "normal":
      return 2;
    case "ao":
      return 3;
    case "roughness":
      return 4;
    case "metallic":
      return 5;
    case "height":
      return 6;
    case "material":
    default:
      return 0;
  }
};
