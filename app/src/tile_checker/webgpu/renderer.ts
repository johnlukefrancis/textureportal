// Path: app/src/tile_checker/webgpu/renderer.ts
// Description: WebGPU tile checker renderer.

import shaderSource from "./tile.wgsl?raw";

import { createGpuContext } from "../../preview/webgpu/gpu_context";
import type { TileCheckerViewState } from "../types";
import { createCheckerTexture, loadTileTexture } from "./textures";

export type WebgpuTileCheckerRenderer = {
  kind: "webgpu";
  loadTexture: (urls: string[]) => Promise<GPUTexture>;
  setTexture: (texture: GPUTexture) => void;
  resize: (width: number, height: number) => void;
  setViewState: (state: TileCheckerViewState) => void;
  dispose: () => void;
};

const DEFAULT_VIEW: TileCheckerViewState = {
  pan: { x: 0, y: 0 },
  zoom: 1,
  tilesPerView: 4,
};

const clampZoom = (value: number) => Math.min(32, Math.max(0.25, value));

export const createWebgpuTileCheckerRenderer = async (
  host: HTMLElement,
): Promise<WebgpuTileCheckerRenderer> => {
  host.innerHTML = "";
  const canvas = document.createElement("canvas");
  canvas.style.width = "100%";
  canvas.style.height = "100%";
  canvas.style.display = "block";
  canvas.style.touchAction = "none";
  host.appendChild(canvas);

  const gpu = await createGpuContext(canvas);
  const device = gpu.device;
  const module = device.createShaderModule({ code: shaderSource });
  const bindGroupLayout = device.createBindGroupLayout({
    entries: [
      { binding: 0, visibility: GPUShaderStage.FRAGMENT, buffer: {} },
      { binding: 1, visibility: GPUShaderStage.FRAGMENT, sampler: {} },
      { binding: 2, visibility: GPUShaderStage.FRAGMENT, texture: {} },
    ],
  });
  const pipelineLayout = device.createPipelineLayout({
    bindGroupLayouts: [bindGroupLayout],
  });
  const pipeline = device.createRenderPipeline({
    layout: pipelineLayout,
    vertex: {
      module,
      entryPoint: "vs_main",
    },
    fragment: {
      module,
      entryPoint: "fs_main",
      targets: [{ format: gpu.format }],
    },
    primitive: {
      topology: "triangle-list",
      cullMode: "none",
    },
  });

  const globalsBuffer = device.createBuffer({
    size: 32,
    usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
  });
  const sampler = device.createSampler({
    addressModeU: "repeat",
    addressModeV: "repeat",
    magFilter: "linear",
    minFilter: "linear",
  });
  let texture = createCheckerTexture(device, "rgba8unorm-srgb");
  let bindGroup = device.createBindGroup({
    layout: bindGroupLayout,
    entries: [
      { binding: 0, resource: { buffer: globalsBuffer } },
      { binding: 1, resource: sampler },
      { binding: 2, resource: texture.createView() },
    ],
  });

  let viewState: TileCheckerViewState = { ...DEFAULT_VIEW, pan: { ...DEFAULT_VIEW.pan } };
  let viewport = { width: 1, height: 1, dpr: window.devicePixelRatio || 1 };
  let running = true;
  let drawScheduled = false;
  let configured = false;
  const pendingDisposals: GPUTexture[] = [];
  let disposalScheduled = false;

  const scheduleDisposal = () => {
    if (disposalScheduled || pendingDisposals.length === 0) {
      return;
    }
    disposalScheduled = true;
    void gpu.queue.onSubmittedWorkDone().then(() => {
      pendingDisposals.splice(0).forEach((entry) => entry.destroy());
      disposalScheduled = false;
    });
  };

  const requestDraw = () => {
    if (drawScheduled || !running || !configured) {
      return;
    }
    drawScheduled = true;
    requestAnimationFrame(() => {
      drawScheduled = false;
      render();
    });
  };

  const updateGlobals = () => {
    const data = new Float32Array(8);
    data[0] = viewport.width;
    data[1] = viewport.height;
    data[2] = viewState.pan.x;
    data[3] = viewState.pan.y;
    data[4] = viewState.zoom;
    data[5] = viewState.tilesPerView;
    data[6] = 0;
    data[7] = 1;
    device.queue.writeBuffer(globalsBuffer, 0, data);
  };
  const render = () => {
    if (!running) {
      return;
    }
    if (!configured) {
      return;
    }
    updateGlobals();
    const encoder = device.createCommandEncoder();
    const renderPass = encoder.beginRenderPass({
      colorAttachments: [
        {
          view: gpu.context.getCurrentTexture().createView(),
          clearValue: { r: 0.05, g: 0.07, b: 0.1, a: 1 },
          loadOp: "clear",
          storeOp: "store",
        },
      ],
    });
    renderPass.setPipeline(pipeline);
    renderPass.setBindGroup(0, bindGroup);
    renderPass.draw(6, 1, 0, 0);
    renderPass.end();
    gpu.queue.submit([encoder.finish()]);
  };
  const updatePan = (deltaX: number, deltaY: number) => {
    const minSide = Math.min(viewport.width, viewport.height);
    if (minSide <= 0) {
      return;
    }
    const scale = viewState.tilesPerView / Math.max(0.001, viewState.zoom);
    const px = deltaX * viewport.dpr;
    const py = deltaY * viewport.dpr;
    viewState.pan.x -= (px / minSide) * scale;
    viewState.pan.y -= (py / minSide) * scale;
    requestDraw();
  };
  const updateZoom = (deltaY: number) => {
    viewState.zoom = clampZoom(viewState.zoom * Math.exp(-deltaY * 0.001));
    requestDraw();
  };

  let dragActive = false;
  let lastPointer = { x: 0, y: 0 };
  canvas.addEventListener("pointerdown", (event) => {
    dragActive = true;
    lastPointer = { x: event.clientX, y: event.clientY };
    canvas.setPointerCapture(event.pointerId);
  });

  canvas.addEventListener("pointermove", (event) => {
    if (!dragActive) {
      return;
    }
    const deltaX = event.clientX - lastPointer.x;
    const deltaY = event.clientY - lastPointer.y;
    lastPointer = { x: event.clientX, y: event.clientY };
    updatePan(deltaX, deltaY);
  });

  const endDrag = (event: PointerEvent) => {
    if (!dragActive) {
      return;
    }
    dragActive = false;
    canvas.releasePointerCapture(event.pointerId);
  };

  canvas.addEventListener("pointerup", endDrag);
  canvas.addEventListener("pointercancel", endDrag);
  canvas.addEventListener(
    "wheel",
    (event) => {
      event.preventDefault();
      updateZoom(event.deltaY);
    },
    { passive: false },
  );

  const resize = (width: number, height: number) => {
    if (width <= 0 || height <= 0) {
      return;
    }
    const dpr = window.devicePixelRatio || 1;
    viewport = {
      width: Math.max(1, Math.floor(width * dpr)),
      height: Math.max(1, Math.floor(height * dpr)),
      dpr,
    };
    gpu.configure(width, height, dpr);
    configured = true;
    requestDraw();
  };

  resize(host.clientWidth, host.clientHeight);
  if (configured) {
    requestDraw();
  }

  return {
    kind: "webgpu",
    loadTexture: async (urls) => loadTileTexture(device, urls, "rgba8unorm-srgb"),
    setTexture: (next) => {
      const previous = texture;
      texture = next;
      bindGroup = device.createBindGroup({
        layout: bindGroupLayout,
        entries: [
          { binding: 0, resource: { buffer: globalsBuffer } },
          { binding: 1, resource: sampler },
          { binding: 2, resource: texture.createView() },
        ],
      });
      if (previous) {
        pendingDisposals.push(previous);
        scheduleDisposal();
      }
      requestDraw();
    },
    resize,
    setViewState: (state) => {
      viewState = { ...state, pan: { ...state.pan } };
      requestDraw();
    },
    dispose: () => {
      running = false;
      texture.destroy();
      pendingDisposals.splice(0).forEach((entry) => entry.destroy());
    },
  };
};
