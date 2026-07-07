// Path: app/src/drop/index.ts
// Description: Drop view entry point.

import { createLogger } from "../obs/log";
import { generateMaps, type TextureInput } from "../platform/derive";
import { listenAppEvent } from "../platform/events";
import { onNativeDragDrop } from "../platform/tauri";
import { extractTextureInput } from "./file_input";
import { initDropSettings } from "./settings";
import { createDropTimer } from "./timer";
import { createDropStatus } from "./drop_status";
import type { StatusPayload } from "./types";

const dropLogger = createLogger("ui.drop");

export function initDrop() {
  const root = document.querySelector<HTMLDivElement>("#drop-root");
  if (!root) {
    throw new Error("Missing drop root.");
  }
  const pickButton = document.querySelector<HTMLButtonElement>("#pick-button");
  const fileInput = document.querySelector<HTMLInputElement>("#file-input");
  const statusText = document.querySelector<HTMLSpanElement>(".nav-status-text");
  const { setState, setSaving, setStatusText } = createDropStatus(statusText);

  const settings = initDropSettings();
  settings.setRegenerateEnabled(false);
  settings.onReset(() => {
    settings.reset();
  });

  const timer = createDropTimer(statusText);

  let sawSavingStatus = false;
  let activeRequestId: string | null = null;
  let pendingRequest = false;
  let pendingInputPath: string | null = null;
  let runToken = 0;
  let lastInput: TextureInput | null = null;

  const inputLabel = (input: TextureInput): string =>
    input.kind === "path" ? input.path : input.file.name;

  const handleInput = async (input: TextureInput) => {
    const inputPath = inputLabel(input);
    runToken += 1;
    const token = runToken;
    activeRequestId = null;
    pendingRequest = true;
    pendingInputPath = inputPath;
    setState("processing");
    setSaving(true);
    timer.start();
    sawSavingStatus = false;
    try {
      const intent = settings.getIntent();
      const response = await generateMaps(input, intent);
      if (token !== runToken) {
        return;
      }
      if (activeRequestId && activeRequestId !== response.request_id) {
        dropLogger.warn("request_id mismatch", {
          expected: activeRequestId,
          received: response.request_id,
        });
      }
      activeRequestId = response.request_id;
      pendingRequest = false;
      lastInput = input;
      settings.applyIntent(response.surface_intent);
      settings.setRegenerateEnabled(true);
    } catch (error) {
      if (token !== runToken) {
        return;
      }
      dropLogger.error("generate_maps failed", {
        error: error instanceof Error ? error.message : String(error),
      });
      setSaving(false);
    } finally {
      if (token === runToken) {
        // Only reset to idle if we haven't seen a saving event.
        // If saving is in progress, the "done" event will handle cleanup.
        if (!sawSavingStatus) {
          setSaving(false);
          timer.stop();
          setState("idle");
        }
      }
    }
  };

  settings.onRegenerate(() => {
    if (!lastInput) {
      return;
    }
    void handleInput(lastInput);
  });

  pickButton?.addEventListener("click", () => {
    fileInput?.click();
  });

  fileInput?.addEventListener("change", () => {
    const input = extractTextureInput(fileInput.files?.[0]);
    fileInput.value = "";
    if (!input) {
      return;
    }
    void handleInput(input);
  });

  root.addEventListener("dragover", (event) => {
    event.preventDefault();
  });

  root.addEventListener("drop", (event) => {
    event.preventDefault();
    const file = event.dataTransfer?.files?.[0];
    if (file) {
      void handleInput({ kind: "file", file });
      return;
    }
    setState("idle");
  });

  void onNativeDragDrop((event) => {
    const view = document.body.dataset.view;
    if (view !== "viewer" && view !== "tile") {
      return;
    }
    if (event.payload.type === "over") {
      setState("dragging");
      return;
    }
    if (event.payload.type === "drop") {
      const paths = event.payload.paths ?? [];
      if (paths.length > 0) {
        void handleInput({ kind: "path", path: paths[0] });
      } else {
        setState("idle");
      }
      return;
    }
    setState("idle");
  });

  void listenAppEvent<StatusPayload>("textureportal-status", (event) => {
    const payload = event.payload;
    if (!payload) {
      return;
    }
    if (activeRequestId && payload.request_id !== activeRequestId) {
      return;
    }
    // request_id is per-run; only adopt for the current input_path to prevent stale events hijacking.
    if (
      !activeRequestId &&
      pendingRequest &&
      payload.state === "processing" &&
      payload.input_path === pendingInputPath
    ) {
      activeRequestId = payload.request_id;
      pendingRequest = false;
    }
    if (!activeRequestId || payload.request_id !== activeRequestId) {
      return;
    }
    if (payload.state === "processing") {
      setSaving(true);
    } else if (payload.state === "saving") {
      setSaving(true);
      sawSavingStatus = true;
      timer.stop();
      setStatusText("SAVING");
    } else if (payload.state === "done" || payload.state === "error") {
      setSaving(false);
      timer.stop();
      setState("idle");
    }
  });
  setState("idle");
  setSaving(false);
}
