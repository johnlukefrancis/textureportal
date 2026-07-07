// Path: app/src/preview/webgpu/textures.ts
// Description: WebGPU texture upload helpers.

import type { TextureUrlCandidates } from "../types/texture_urls";
import { appendProtocolPath, buildProtocolBases } from "../../shared/protocol_urls";

export type WebgpuPreviewTextures = {
  baseColor: GPUTexture;
  normal: GPUTexture;
  orm: GPUTexture;
  height: GPUTexture;
};

const PLACEHOLDER_URL = "/textures/preview_placeholder.png";

const createSolidTexture = (
  device: GPUDevice,
  format: GPUTextureFormat,
  color: [number, number, number, number],
): GPUTexture => {
  const texture = device.createTexture({
    size: [1, 1, 1],
    format,
    usage:
      GPUTextureUsage.TEXTURE_BINDING |
      GPUTextureUsage.COPY_DST |
      GPUTextureUsage.RENDER_ATTACHMENT,
  });
  const data = new Uint8Array(color);
  device.queue.writeTexture(
    { texture },
    data,
    { bytesPerRow: 4 },
    { width: 1, height: 1, depthOrArrayLayers: 1 },
  );
  return texture;
};

const createCheckerTexture = (
  device: GPUDevice,
  format: GPUTextureFormat,
  size = 64,
  cellSize = 8,
) => {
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
  const texture = device.createTexture({
    size: [size, size, 1],
    format,
    usage:
      GPUTextureUsage.TEXTURE_BINDING |
      GPUTextureUsage.COPY_DST |
      GPUTextureUsage.RENDER_ATTACHMENT,
  });
  device.queue.writeTexture(
    { texture },
    data,
    { bytesPerRow: size * 4 },
    { width: size, height: size, depthOrArrayLayers: 1 },
  );
  return texture;
};

export const createPlaceholderTextures = (device: GPUDevice): WebgpuPreviewTextures => ({
  baseColor: createCheckerTexture(device, "rgba8unorm-srgb"),
  normal: createSolidTexture(device, "rgba8unorm", [128, 128, 255, 255]),
  orm: createSolidTexture(device, "rgba8unorm", [255, 255, 0, 255]),
  height: createSolidTexture(device, "rgba8unorm", [128, 128, 128, 255]),
});

export const createPlaceholderUrls = (): TextureUrlCandidates => ({
  baseColor: [PLACEHOLDER_URL],
  normal: [PLACEHOLDER_URL],
  orm: [PLACEHOLDER_URL],
  height: [PLACEHOLDER_URL],
});

const fetchBitmap = async (urls: string[]): Promise<ImageBitmap> => {
  let lastError: unknown = null;
  for (const url of urls) {
    try {
      const response = await fetch(url, { mode: "cors" });
      if (!response.ok) {
        throw new Error(`Failed to fetch ${url} (${response.status})`);
      }
      const blob = await response.blob();
      return await createImageBitmap(blob);
    } catch (error) {
      lastError = error;
    }
  }
  if (lastError instanceof Error) {
    throw lastError;
  }
  throw new Error("Failed to load preview texture.");
};

const textureFromBitmap = (
  device: GPUDevice,
  bitmap: ImageBitmap,
  format: GPUTextureFormat,
): GPUTexture => {
  const texture = device.createTexture({
    size: [bitmap.width, bitmap.height, 1],
    format,
    usage:
      GPUTextureUsage.TEXTURE_BINDING |
      GPUTextureUsage.COPY_DST |
      GPUTextureUsage.RENDER_ATTACHMENT,
  });
  device.queue.copyExternalImageToTexture(
    { source: bitmap },
    { texture },
    { width: bitmap.width, height: bitmap.height },
  );
  bitmap.close();
  return texture;
};

export const loadPlaceholderTextures = async (
  device: GPUDevice,
): Promise<WebgpuPreviewTextures> => {
  const baseBitmap = await fetchBitmap([PLACEHOLDER_URL]);
  return {
    baseColor: textureFromBitmap(device, baseBitmap, "rgba8unorm-srgb"),
    normal: createSolidTexture(device, "rgba8unorm", [128, 128, 255, 255]),
    orm: createSolidTexture(device, "rgba8unorm", [255, 255, 0, 255]),
    height: createSolidTexture(device, "rgba8unorm", [128, 128, 128, 255]),
  };
};

export const loadPreviewTextures = async (
  device: GPUDevice,
  urls: TextureUrlCandidates,
): Promise<WebgpuPreviewTextures> => {
  const [baseBitmap, normalBitmap, ormBitmap, heightBitmap] = await Promise.all([
    fetchBitmap(urls.baseColor),
    fetchBitmap(urls.normal),
    fetchBitmap(urls.orm),
    fetchBitmap(urls.height),
  ]);
  return {
    baseColor: textureFromBitmap(device, baseBitmap, "rgba8unorm-srgb"),
    normal: textureFromBitmap(device, normalBitmap, "rgba8unorm"),
    orm: textureFromBitmap(device, ormBitmap, "rgba8unorm"),
    height: textureFromBitmap(device, heightBitmap, "rgba8unorm"),
  };
};

export const buildPreviewTextureUrls = (requestId: string): TextureUrlCandidates => {
  const bases = buildProtocolBases("tp-out", requestId);
  const mapUrls = (fileName: string) => appendProtocolPath(bases, fileName);
  return {
    baseColor: mapUrls("BaseColor.png"),
    normal: mapUrls("Normal.png"),
    orm: mapUrls("ORM.png"),
    height: mapUrls("Height.png"),
  };
};

export const createPreviewSampler = (device: GPUDevice): GPUSampler =>
  device.createSampler({
    addressModeU: "repeat",
    addressModeV: "repeat",
    magFilter: "linear",
    minFilter: "linear",
  });
