// Path: app/src/preview/three/textures.ts
// Description: Three.js texture loading helpers.

import * as THREE from "three";

import type { TextureUrlCandidates } from "../types/texture_urls";
import { appendProtocolPath, buildProtocolBases } from "../../shared/protocol_urls";

export type PreviewTextures = {
  baseColor: THREE.Texture;
  normal: THREE.Texture;
  orm: THREE.Texture;
  height: THREE.Texture;
};

const configureTexture = (
  texture: THREE.Texture,
  colorSpace: THREE.ColorSpace,
  anisotropy: number,
) => {
  texture.colorSpace = colorSpace;
  texture.wrapS = THREE.RepeatWrapping;
  texture.wrapT = THREE.RepeatWrapping;
  texture.repeat.set(1, 1);
  texture.anisotropy = anisotropy;
  texture.needsUpdate = true;
};

const loadTexture = (loader: THREE.TextureLoader, url: string): Promise<THREE.Texture> =>
  new Promise((resolve, reject) => loader.load(url, resolve, undefined, reject));

const buildCandidateUrls = (requestId: string, fileName: string): string[] => {
  const bases = buildProtocolBases("tp-out", requestId);
  return appendProtocolPath(bases, fileName);
};

const loadTextureWithFallback = async (
  loader: THREE.TextureLoader,
  urls: string[],
): Promise<THREE.Texture> => {
  let lastError: unknown = null;
  for (const url of urls) {
    try {
      return await loadTexture(loader, url);
    } catch (error) {
      lastError = error;
    }
  }
  throw lastError ?? new Error("Failed to load texture.");
};

export const buildPreviewTextureUrls = (requestId: string): TextureUrlCandidates => ({
  baseColor: buildCandidateUrls(requestId, "BaseColor.png"),
  normal: buildCandidateUrls(requestId, "Normal.png"),
  orm: buildCandidateUrls(requestId, "ORM.png"),
  height: buildCandidateUrls(requestId, "Height.png"),
});

export const loadPreviewTextures = async (
  urls: TextureUrlCandidates,
  renderer: THREE.WebGLRenderer,
): Promise<PreviewTextures> => {
  const loader = new THREE.TextureLoader();
  const anisotropy = renderer.capabilities.getMaxAnisotropy();
  const [baseColor, normal, orm, height] = await Promise.all([
    loadTextureWithFallback(loader, urls.baseColor),
    loadTextureWithFallback(loader, urls.normal),
    loadTextureWithFallback(loader, urls.orm),
    loadTextureWithFallback(loader, urls.height),
  ]);
  configureTexture(baseColor, THREE.SRGBColorSpace, anisotropy);
  configureTexture(normal, THREE.NoColorSpace, anisotropy);
  configureTexture(orm, THREE.NoColorSpace, anisotropy);
  configureTexture(height, THREE.NoColorSpace, anisotropy);
  return { baseColor, normal, orm, height };
};

export const createPlaceholderUrls = (): TextureUrlCandidates => ({
  baseColor: ["/textures/preview_placeholder.png"],
  normal: ["/textures/preview_placeholder.png"],
  orm: ["/textures/preview_placeholder.png"],
  height: ["/textures/preview_placeholder.png"],
});

export const loadPlaceholderBaseColor = async (
  renderer: THREE.WebGLRenderer,
): Promise<THREE.Texture> => {
  const loader = new THREE.TextureLoader();
  const anisotropy = renderer.capabilities.getMaxAnisotropy();
  const [baseColor] = await Promise.all([
    loadTextureWithFallback(loader, createPlaceholderUrls().baseColor),
  ]);
  configureTexture(baseColor, THREE.SRGBColorSpace, anisotropy);
  return baseColor;
};
