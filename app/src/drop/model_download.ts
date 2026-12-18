import type { ModelDownloadState, NeuralRuntimeStatus } from "../gen/textureportal_contract";
import { listenAppEvent } from "../platform/events";
import { isTauriRuntime } from "../platform/runtime";
import { invokeTauri } from "../platform/tauri";

type ModelDownloadController = {
  notifyRunCompleted: (algorithmVersion: string) => void;
};

const formatMb = (bytes: number): string => `${Math.round(bytes / 1_000_000)}`;

export function initModelDownload(options: {
  engineBadge: HTMLSpanElement | null;
  canUpgradeWithR6: () => boolean;
  onUpgradeWithR6: () => void;
}): ModelDownloadController {
  const widget = document.querySelector<HTMLDivElement>("#model-download-widget");
  const label = document.querySelector<HTMLSpanElement>("#model-download-label");
  const action = document.querySelector<HTMLButtonElement>("#model-download-action");
  const fill = document.querySelector<HTMLDivElement>("#model-download-fill");
  const desktopLink = document.querySelector<HTMLAnchorElement>("#desktop-download-link");

  if (!isTauriRuntime()) {
    if (widget) {
      widget.hidden = true;
    }
    if (desktopLink) {
      desktopLink.hidden = false;
    }
    if (options.engineBadge) {
      options.engineBadge.textContent = "Classic";
    }
    return {
      notifyRunCompleted: () => {},
    };
  }

  if (desktopLink) {
    desktopLink.hidden = true;
  }

  let hasRunBadge = false;
  let lastRunWasFallback = false;
  let sawNonReadyPhase = false;
  let modelIsReady = false;
  let readyModelName = "Neural";
  let currentActionMode: "download" | "upgrade" | null = null;

  const setAction = (mode: "download" | "upgrade" | null, text?: string) => {
    currentActionMode = mode;
    if (!action) {
      return;
    }
    if (!mode || !text) {
      action.hidden = true;
      action.textContent = "";
      return;
    }
    action.hidden = false;
    action.textContent = text;
  };

  const syncReadyUpgradePrompt = () => {
    if (!widget || !label || !fill || !modelIsReady) {
      return;
    }
    if (sawNonReadyPhase && lastRunWasFallback && options.canUpgradeWithR6()) {
      widget.hidden = false;
      widget.dataset.phase = "ready";
      label.textContent = "NEURAL READY";
      widget.title = `${readyModelName} engine installed. Click Upgrade Material to re-run with Neural.`;
      fill.style.width = "100%";
      setAction("upgrade", "Upgrade Material");
    } else {
      widget.hidden = true;
      widget.dataset.phase = "ready";
      setAction(null);
    }
  };

  const applyState = (state: ModelDownloadState) => {
    if (!widget || !label || !fill) {
      return;
    }
    if (state.phase !== "ready") {
      sawNonReadyPhase = true;
      modelIsReady = false;
    }

    if (state.phase === "downloading") {
      widget.hidden = false;
      widget.dataset.phase = "downloading";
      const dlMb = formatMb(state.bytes_downloaded);
      const totalMb = formatMb(Math.max(state.bytes_total, 1));
      label.textContent = `NEURAL MODEL ${state.percent}% · ${dlMb}/${totalMb} MB`;
      widget.title = "Downloading Neural engine model. Classic engine works immediately while downloading.";
      fill.style.width = `${state.percent}%`;
      setAction(null);
      if (options.engineBadge && !hasRunBadge) {
        options.engineBadge.textContent = "Classic";
        options.engineBadge.title = "Classic engine active while Neural model downloads";
      }
      return;
    }

    if (state.phase === "verifying") {
      widget.hidden = false;
      widget.dataset.phase = "verifying";
      label.textContent = "VERIFYING NEURAL MODEL";
      widget.title = "Verifying downloaded Neural model";
      fill.style.width = "100%";
      setAction(null);
      return;
    }

    if (state.phase === "missing") {
      widget.hidden = false;
      widget.dataset.phase = "missing";
      label.textContent = "NEURAL MODEL";
      widget.title = "Download Neural engine model (807 MB)";
      fill.style.width = `${state.percent}%`;
      setAction("download", "Download");
      if (options.engineBadge && !hasRunBadge) {
        options.engineBadge.textContent = "Classic";
      }
      return;
    }

    if (state.phase === "failed") {
      widget.hidden = false;
      widget.dataset.phase = "failed";
      label.textContent = "NEURAL OFFLINE";
      widget.title = state.error ?? "Neural model download failed. Classic engine remains available.";
      fill.style.width = `${state.percent}%`;
      setAction("download", "Retry");
      if (options.engineBadge && !hasRunBadge) {
        options.engineBadge.textContent = "Classic";
        options.engineBadge.title = state.error ?? "Classic engine active";
      }
      return;
    }

    modelIsReady = true;
    readyModelName = state.model_name;
    if (options.engineBadge && !hasRunBadge) {
      options.engineBadge.textContent = state.model_name;
      options.engineBadge.title = state.target_path ?? "ready";
    }
    syncReadyUpgradePrompt();
  };

  action?.addEventListener("click", () => {
    if (currentActionMode === "download") {
      void invokeTauri<ModelDownloadState>("start_model_download")
        .then(applyState)
        .catch(() => {});
    } else if (currentActionMode === "upgrade") {
      lastRunWasFallback = false;
      if (widget) {
        widget.hidden = true;
      }
      setAction(null);
      options.onUpgradeWithR6();
    }
  });

  void invokeTauri<ModelDownloadState>("get_model_download_state")
    .then(applyState)
    .catch(() => {
      void invokeTauri<NeuralRuntimeStatus>("get_neural_status")
        .then((status) => {
          if (options.engineBadge && !hasRunBadge) {
            options.engineBadge.textContent = status.available ? status.model_name : "Classic";
            options.engineBadge.title = status.detail;
          }
        })
        .catch(() => {
          if (options.engineBadge && !hasRunBadge) {
            options.engineBadge.textContent = "Classic";
          }
        });
    });

  void listenAppEvent<ModelDownloadState>("textureportal-model-download", (event) => {
    if (event.payload) {
      applyState(event.payload);
    }
  });

  return {
    notifyRunCompleted: (algorithmVersion: string) => {
      hasRunBadge = true;
      const isNeural = algorithmVersion.startsWith("tpnet_v3");
      lastRunWasFallback = !isNeural;
      if (modelIsReady) {
        syncReadyUpgradePrompt();
      }
    },
  };
}
