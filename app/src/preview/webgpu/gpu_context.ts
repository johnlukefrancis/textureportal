// Path: app/src/preview/webgpu/gpu_context.ts
// Description: WebGPU context and device setup.

export type GpuContext = {
  device: GPUDevice;
  queue: GPUQueue;
  context: GPUCanvasContext;
  format: GPUTextureFormat;
  configure: (width: number, height: number, devicePixelRatio: number) => void;
};

export const createGpuContext = async (
  canvas: HTMLCanvasElement,
): Promise<GpuContext> => {
  if (!navigator.gpu) {
    throw new Error("WebGPU unavailable");
  }
  const adapter = await navigator.gpu.requestAdapter();
  if (!adapter) {
    throw new Error("WebGPU adapter unavailable");
  }
  const device = await adapter.requestDevice();
  const context = canvas.getContext("webgpu");
  if (!context) {
    throw new Error("WebGPU context unavailable");
  }
  const format = navigator.gpu.getPreferredCanvasFormat();
  const configure = (width: number, height: number, devicePixelRatio: number) => {
    const pixelWidth = Math.max(1, Math.floor(width * devicePixelRatio));
    const pixelHeight = Math.max(1, Math.floor(height * devicePixelRatio));
    canvas.width = pixelWidth;
    canvas.height = pixelHeight;
    context.configure({
      device,
      format,
      alphaMode: "opaque",
    });
  };
  return {
    device,
    queue: device.queue,
    context,
    format,
    configure,
  };
};
