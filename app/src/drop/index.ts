import type { GenerateMapsResponse } from "../gen/textureportal_contract";
import { createLogger } from "../obs/log";
import { generateMaps, type TextureInput } from "../platform/derive";
import { listenAppEvent } from "../platform/events";
import { isTauriRuntime } from "../platform/runtime";
import { invokeTauri, onNativeDragDrop } from "../platform/tauri";
import { extractTextureInput } from "./file_input";
import { initModelDownload } from "./model_download";
import { initDropSettings } from "./settings";
import { createDropTimer } from "./timer";
import { createDropStatus } from "./drop_status";
import type { StatusPayload } from "./types";

const dropLogger = createLogger("ui.drop");

const formatRunBadge = (response: GenerateMapsResponse): string => {
  const effective = response.stats.effective_intent;
  const engineLabel = effective.algorithm_version.startsWith("tpnet_v3")
    ? "Neural"
    : "Classic";
  const backendLabel = effective.executed_compute_backend.toUpperCase();
  const secs = (response.duration_ms / 1000).toFixed(1);
  return `${engineLabel} · ${backendLabel} · ${secs}s`;
};

export function initDrop() {
  const root = document.querySelector<HTMLDivElement>("#drop-root");
  if (!root) {
    throw new Error("Missing drop root.");
  }
  const pickButton = document.querySelector<HTMLButtonElement>("#pick-button");
  const fileInput = document.querySelector<HTMLInputElement>("#file-input");
  const statusText = document.querySelector<HTMLSpanElement>(".nav-status-text");
  const engineBadge = document.querySelector<HTMLSpanElement>(".nav-status-vram");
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

  const modelDownload = initModelDownload({
    engineBadge,
    canUpgradeWithR6: () => lastInput !== null && settings.getIntent().engine !== "algorithmic",
    onUpgradeWithR6: () => {
      if (lastInput) {
        void handleInput(lastInput);
      }
    },
  });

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
      if (engineBadge) {
        engineBadge.textContent = formatRunBadge(response);
      }
      modelDownload.notifyRunCompleted(response.stats.effective_intent.algorithm_version);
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
    if (isTauriRuntime()) {
      void invokeTauri<string | null>("pick_input_file")
        .then((picked) => {
          if (picked) {
            void handleInput({ kind: "path", path: picked });
          }
        })
        .catch((error: unknown) => {
          dropLogger.error("pick_input_file failed", {
            error: error instanceof Error ? error.message : String(error),
          });
        });
      return;
    }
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
    if (isTauriRuntime()) {
      return;
    }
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

  void listenAppEvent<GenerateMapsResponse>("textureportal-result", (event) => {
    const response = event.payload;
    if (!response) {
      return;
    }
    if (activeRequestId && response.request_id !== activeRequestId) {
      return;
    }
    if (!activeRequestId && pendingRequest && response.input_path !== pendingInputPath) {
      return;
    }
    if (isTauriRuntime() && !lastInput && response.input_path) {
      lastInput = { kind: "path", path: response.input_path };
      settings.setRegenerateEnabled(true);
    }
    if (engineBadge) {
      engineBadge.textContent = formatRunBadge(response);
    }
    modelDownload.notifyRunCompleted(response.stats.effective_intent.algorithm_version);
  });

  void listenAppEvent<StatusPayload>("textureportal-status", (event) => {
    const payload = event.payload;
    if (!payload) {
      return;
    }
    if (activeRequestId && payload.request_id !== activeRequestId) {
      return;
    }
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
