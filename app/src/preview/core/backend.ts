// Path: app/src/preview/core/backend.ts
// Description: Preview backend selection.

import { createLogger } from "../../obs/log";
import type { PreviewBackend, ResultPayload } from "../types/types";
import type { TextureUrlCandidates } from "../types/texture_urls";
import { createOrbitControls } from "../three/controls";
import { createPreviewRenderer, type PreviewRenderer } from "../three/renderer";
import {
  buildPreviewTextureUrls as buildThreeTextureUrls,
  loadPreviewTextures as loadThreeTextures,
  type PreviewTextures,
} from "../three/textures";
import {
  buildPreviewTextureUrls as buildWebgpuTextureUrls,
  type WebgpuPreviewTextures,
} from "../webgpu/textures";
import {
  createWebgpuPreviewRenderer,
  type WebgpuPreviewRenderer,
} from "../webgpu/renderer";

type ThreeBackend = {
  kind: "three";
  renderer: PreviewRenderer;
  loadTextures: (urls: TextureUrlCandidates) => Promise<PreviewTextures>;
};

type WebgpuBackend = {
  kind: "webgpu";
  renderer: WebgpuPreviewRenderer;
  loadTextures: (urls: TextureUrlCandidates) => Promise<WebgpuPreviewTextures>;
};

export type ActiveBackend = ThreeBackend | WebgpuBackend;

const logger = createLogger("ui.preview.backend");

export type BackendResolution = {
  backend: ActiveBackend;
  requested: PreviewBackend;
  initError?: string;
};

const createThreeBackend = (host: HTMLElement): ThreeBackend => {
  const renderer = createPreviewRenderer(host);
  const controls = createOrbitControls(renderer.camera, renderer.renderer);
  renderer.renderer.setAnimationLoop(() => {
    controls.update();
    renderer.renderer.render(renderer.scene, renderer.camera);
  });
  return {
    kind: "three",
    renderer,
    loadTextures: (urls) => loadThreeTextures(urls, renderer.renderer),
  };
};

const createWebgpuBackend = async (host: HTMLElement): Promise<WebgpuBackend> => {
  const renderer = await createWebgpuPreviewRenderer(host);
  return {
    kind: "webgpu",
    renderer,
    loadTextures: renderer.loadTextures,
  };
};

export const resolvePreviewBackend = async (
  host: HTMLElement,
): Promise<BackendResolution> => {
  const search = new URLSearchParams(window.location.search);
  const stored = localStorage.getItem("textureportal_webgpu");
  const wantsWebgpu =
    search.get("webgpu") === "1" ||
    window.__textureportalWebgpu === true ||
    stored === "1" ||
    (search.get("webgpu") !== "0" && stored !== "0");

  if (wantsWebgpu && "gpu" in navigator) {
    try {
      return {
        backend: await createWebgpuBackend(host),
        requested: "webgpu",
      };
    } catch (error) {
      logger.warn("webgpu_init_failed", { error: error instanceof Error ? error.message : String(error) });
      return {
        backend: createThreeBackend(host),
        requested: "webgpu",
        initError: error instanceof Error ? error.message : String(error),
      };
    }
  }
  return {
    backend: createThreeBackend(host),
    requested: "three",
  };
};

export const buildPreviewTextureUrls = (
  payload: ResultPayload,
  backendKind: PreviewBackend,
): TextureUrlCandidates => {
  if (backendKind === "webgpu") {
    return buildWebgpuTextureUrls(payload.request_id);
  }
  return buildThreeTextureUrls(payload.request_id);
};

export const applyPreviewMaterialMaps = async (
  backend: ActiveBackend,
  urls: TextureUrlCandidates,
) => {
  if (backend.kind === "three") {
    const textures = await backend.loadTextures(urls);
    backend.renderer.setMaterialMaps(textures);
  } else {
    const textures = await backend.loadTextures(urls);
    backend.renderer.setMaterialMaps(textures);
  }
};
