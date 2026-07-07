// Path: app/src/preview/webgpu/pipeline.ts
// Description: WebGPU render pipeline setup.

import shaderSource from "./pbr.wgsl?raw";
import type { WebgpuPreviewTextures } from "./textures";

export type PreviewPipeline = {
  pipeline: GPURenderPipeline;
  bindGroupLayout: GPUBindGroupLayout;
};

export const createPreviewPipeline = (
  device: GPUDevice,
  format: GPUTextureFormat,
): PreviewPipeline => {
  const module = device.createShaderModule({ code: shaderSource });
  const bindGroupLayout = device.createBindGroupLayout({
    entries: [
      { binding: 0, visibility: GPUShaderStage.VERTEX | GPUShaderStage.FRAGMENT, buffer: {} },
      { binding: 1, visibility: GPUShaderStage.FRAGMENT, sampler: {} },
      { binding: 2, visibility: GPUShaderStage.FRAGMENT, texture: {} },
      { binding: 3, visibility: GPUShaderStage.FRAGMENT, texture: {} },
      { binding: 4, visibility: GPUShaderStage.FRAGMENT, texture: {} },
      { binding: 5, visibility: GPUShaderStage.FRAGMENT, texture: {} },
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
      buffers: [
        {
          arrayStride: 48,
          attributes: [
            { shaderLocation: 0, offset: 0, format: "float32x3" },
            { shaderLocation: 1, offset: 12, format: "float32x3" },
            { shaderLocation: 2, offset: 24, format: "float32x4" },
            { shaderLocation: 3, offset: 40, format: "float32x2" },
          ],
        },
      ],
    },
    fragment: {
      module,
      entryPoint: "fs_main",
      targets: [{ format }],
    },
    primitive: {
      topology: "triangle-list",
      cullMode: "none",
    },
    depthStencil: {
      format: "depth24plus",
      depthWriteEnabled: true,
      depthCompare: "less",
    },
  });
  return { pipeline, bindGroupLayout };
};

export const createPreviewBindGroup = (
  device: GPUDevice,
  layout: GPUBindGroupLayout,
  globalsBuffer: GPUBuffer,
  sampler: GPUSampler,
  textures: WebgpuPreviewTextures,
): GPUBindGroup =>
  device.createBindGroup({
    layout,
    entries: [
      { binding: 0, resource: { buffer: globalsBuffer } },
      { binding: 1, resource: sampler },
      { binding: 2, resource: textures.baseColor.createView() },
      { binding: 3, resource: textures.normal.createView() },
      { binding: 4, resource: textures.orm.createView() },
      { binding: 5, resource: textures.height.createView() },
    ],
  });
