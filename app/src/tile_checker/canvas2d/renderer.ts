// Path: app/src/tile_checker/canvas2d/renderer.ts
// Description: Canvas2D tile checker renderer.

import type { TileCheckerViewState } from "../types";

export type Canvas2dTileCheckerRenderer = {
  kind: "canvas2d";
  loadImage: (urls: string[]) => Promise<HTMLImageElement>;
  setImage: (image: HTMLImageElement) => void;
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

const loadImage = (url: string): Promise<HTMLImageElement> =>
  new Promise((resolve, reject) => {
    const image = new Image();
    image.decoding = "async";
    image.onload = () => resolve(image);
    image.onerror = (error) => reject(error);
    image.src = url;
  });

const loadImageWithFallback = async (urls: string[]): Promise<HTMLImageElement> => {
  let lastError: unknown = null;
  for (const url of urls) {
    try {
      return await loadImage(url);
    } catch (error) {
      lastError = error;
    }
  }
  if (lastError instanceof Error) {
    throw lastError;
  }
  throw new Error("Failed to load tile checker image.");
};

export const createCanvas2dTileCheckerRenderer = (
  host: HTMLElement,
): Canvas2dTileCheckerRenderer => {
  host.innerHTML = "";
  const canvas = document.createElement("canvas");
  canvas.style.width = "100%";
  canvas.style.height = "100%";
  canvas.style.display = "block";
  canvas.style.touchAction = "none";
  host.appendChild(canvas);

  const context = canvas.getContext("2d");
  if (!context) {
    throw new Error("Canvas 2D unavailable");
  }

  let size = { width: 1, height: 1, dpr: window.devicePixelRatio || 1 };
  let viewState: TileCheckerViewState = { ...DEFAULT_VIEW, pan: { ...DEFAULT_VIEW.pan } };
  let image: HTMLImageElement | null = null;
  let pattern: CanvasPattern | null = null;
  let dragActive = false;
  let lastPointer = { x: 0, y: 0 };
  let drawScheduled = false;

  const requestDraw = () => {
    if (drawScheduled) {
      return;
    }
    drawScheduled = true;
    requestAnimationFrame(() => {
      drawScheduled = false;
      render();
    });
  };

  const setPattern = () => {
    pattern = image ? context.createPattern(image, "repeat") : null;
  };

  const render = () => {
    const { width, height, dpr } = size;
    if (width <= 0 || height <= 0) {
      return;
    }
    const canvasWidth = Math.max(1, Math.floor(width * dpr));
    const canvasHeight = Math.max(1, Math.floor(height * dpr));
    if (canvas.width !== canvasWidth || canvas.height !== canvasHeight) {
      canvas.width = canvasWidth;
      canvas.height = canvasHeight;
    }
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = "rgba(12, 18, 28, 0.9)";
    context.fillRect(0, 0, canvas.width, canvas.height);

    if (!pattern || !image) {
      return;
    }
    const minSide = Math.min(width, height);
    const tileSize = (minSide / viewState.tilesPerView) * viewState.zoom;
    if (!Number.isFinite(tileSize) || tileSize <= 0) {
      return;
    }
    const scaleX = (tileSize / image.width) * dpr;
    const scaleY = (tileSize / image.height) * dpr;
    const centerX = (width * 0.5) * dpr;
    const centerY = (height * 0.5) * dpr;
    context.setTransform(scaleX, 0, 0, scaleY, centerX, centerY);
    context.translate(viewState.pan.x * image.width, viewState.pan.y * image.height);
    context.fillStyle = pattern;
    const viewWidth = canvas.width / scaleX;
    const viewHeight = canvas.height / scaleY;
    context.fillRect(
      -viewWidth / 2 - image.width,
      -viewHeight / 2 - image.height,
      viewWidth + image.width * 2,
      viewHeight + image.height * 2,
    );
  };

  const updatePan = (deltaX: number, deltaY: number) => {
    const minSide = Math.min(size.width, size.height);
    if (minSide <= 0) {
      return;
    }
    const scale = viewState.tilesPerView / Math.max(0.001, viewState.zoom);
    viewState.pan.x -= (deltaX / minSide) * scale;
    viewState.pan.y -= (deltaY / minSide) * scale;
    requestDraw();
  };

  const updateZoom = (deltaY: number) => {
    const zoom = clampZoom(viewState.zoom * Math.exp(-deltaY * 0.001));
    viewState.zoom = zoom;
    requestDraw();
  };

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

  requestDraw();

  return {
    kind: "canvas2d",
    loadImage: loadImageWithFallback,
    setImage: (next) => {
      image = next;
      setPattern();
      requestDraw();
    },
    resize: (width, height) => {
      size = { width, height, dpr: window.devicePixelRatio || 1 };
      requestDraw();
    },
    setViewState: (state) => {
      viewState = { ...state, pan: { ...state.pan } };
      requestDraw();
    },
    dispose: () => {
      dragActive = false;
      image = null;
      pattern = null;
    },
  };
};
