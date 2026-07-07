// Path: app/src/tile_checker/webgpu/textures.ts
// Description: WebGPU tile checker textures.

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
  throw new Error("Failed to load tile checker texture.");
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

export const loadTileTexture = async (
  device: GPUDevice,
  urls: string[],
  format: GPUTextureFormat,
): Promise<GPUTexture> => {
  const bitmap = await fetchBitmap(urls);
  return textureFromBitmap(device, bitmap, format);
};

export const createCheckerTexture = (
  device: GPUDevice,
  format: GPUTextureFormat,
  size = 64,
  cellSize = 8,
): GPUTexture => {
  const data = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const isLight = (Math.floor(x / cellSize) + Math.floor(y / cellSize)) % 2 === 0;
      const color = isLight ? [40, 52, 72, 255] : [20, 28, 40, 255];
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
