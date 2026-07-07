// Path: app/src/preview/webgpu/buffers.ts
// Description: WebGPU buffer utilities.

import type { GeometryData } from "./geometry";

export type GeometryBuffers = {
  vertexBuffer: GPUBuffer;
  indexBuffer: GPUBuffer;
  indexCount: number;
};

const createBuffer = (
  device: GPUDevice,
  data: Float32Array | Uint32Array,
  usage: GPUBufferUsageFlags,
): GPUBuffer => {
  const buffer = device.createBuffer({
    size: data.byteLength,
    usage,
    mappedAtCreation: true,
  });
  const writeArray =
    data instanceof Float32Array
      ? new Float32Array(buffer.getMappedRange())
      : new Uint32Array(buffer.getMappedRange());
  writeArray.set(data);
  buffer.unmap();
  return buffer;
};

export const createGeometryBuffers = (
  device: GPUDevice,
  geometry: GeometryData,
): GeometryBuffers => ({
  vertexBuffer: createBuffer(
    device,
    geometry.vertices,
    GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
  ),
  indexBuffer: createBuffer(
    device,
    geometry.indices,
    GPUBufferUsage.INDEX | GPUBufferUsage.COPY_DST,
  ),
  indexCount: geometry.indexCount,
});
