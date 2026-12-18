import {
  getOutputRoot,
  setOutputRoot,
  openOutputRoot,
  pickOutputRoot,
} from "../ipc/output_root";
import type { OutputRootInfo } from "../ipc/output_root";
import { downloadArtifact, downloadArtifactZip } from "../platform/artifacts";
import { isWebRuntime } from "../platform/runtime";
import { getRunState } from "../state/run_state";
import { readOutputRootPath, writeOutputRootPath } from "./output_root_state";

type OutputMenuEntry = {
  menu: HTMLElement;
  trigger: HTMLButtonElement;
  path: HTMLElement;
  warning: HTMLElement;
  choose: HTMLButtonElement;
  open: HTMLButtonElement;
  reset: HTMLButtonElement;
  expanded: boolean;
};

const applyMenuExpanded = (
  menu: HTMLElement,
  trigger: HTMLButtonElement,
  expanded: boolean,
): void => {
  menu.dataset.open = expanded ? "true" : "false";
  trigger.setAttribute("aria-expanded", expanded ? "true" : "false");
};

const applyUI = (entry: OutputMenuEntry, info: OutputRootInfo): void => {
  const path = info.effective_path;
  entry.path.textContent = path ?? "---";
  entry.path.title = path ?? "No output root configured";
  entry.reset.hidden = info.source !== "override";
  if (info.sync_warning) {
    entry.warning.textContent = info.sync_warning;
    entry.warning.hidden = false;
  } else {
    entry.warning.textContent = "";
    entry.warning.hidden = true;
  }
};

export async function initOutputRoot(): Promise<void> {
  const menus = Array.from(
    document.querySelectorAll<HTMLElement>("[data-output-menu]"),
  );
  if (menus.length === 0) {
    return;
  }

  const entries: OutputMenuEntry[] = menus
    .map((menu) => {
      const trigger = menu.querySelector<HTMLButtonElement>("[data-output-trigger]");
      const path = menu.querySelector<HTMLElement>("[data-output-path]");
      const warning = menu.querySelector<HTMLElement>("[data-output-warning]");
      const choose = menu.querySelector<HTMLButtonElement>("[data-output-choose]");
      const open = menu.querySelector<HTMLButtonElement>("[data-output-open]");
      const reset = menu.querySelector<HTMLButtonElement>("[data-output-reset]");
      if (!trigger || !path || !warning || !choose || !open || !reset) {
        return null;
      }
      return { menu, trigger, path, warning, choose, open, reset, expanded: false };
    })
    .filter((e): e is OutputMenuEntry => e !== null);

  if (entries.length === 0) {
    return;
  }

  if (isWebRuntime()) {
    initWebDownloads(entries);
    return;
  }

  let hasConfiguredRoot = false;
  const updateAll = (info: OutputRootInfo): void => {
    hasConfiguredRoot = info.effective_path !== null;
    entries.forEach((entry) => applyUI(entry, info));
  };

  const closeAll = (): void => {
    entries.forEach((entry) => {
      entry.expanded = false;
      applyMenuExpanded(entry.menu, entry.trigger, false);
    });
  };

  const stored = readOutputRootPath();
  if (stored) {
    await setOutputRoot(stored).catch(() => {});
  }

  const info = await getOutputRoot().catch((): OutputRootInfo => ({
    effective_path: null,
    source: "none",
    env_value: null,
    sync_warning: null,
  }));
  updateAll(info);

  entries.forEach((entry) => {
    entry.trigger.addEventListener("click", (ev) => {
      ev.stopPropagation();
      if (!hasConfiguredRoot) {
        const lastDir = getRunState().result?.output_dir;
        entry.path.textContent = lastDir ?? "---";
        entry.path.title = lastDir ?? "No output root configured";
      }
      entries.forEach((other) => {
        const shouldOpen = other === entry ? !entry.expanded : false;
        other.expanded = shouldOpen;
        applyMenuExpanded(other.menu, other.trigger, shouldOpen);
      });
    });

    entry.choose.addEventListener("click", async () => {
      const picked = await pickOutputRoot().catch(() => null);
      if (!picked) {
        return;
      }
      const updated = await setOutputRoot(picked).catch(() => null);
      if (updated) {
        writeOutputRootPath(picked);
        updateAll(updated);
      }
    });

    entry.open.addEventListener("click", () => {
      openOutputRoot().catch(() => {});
    });

    entry.reset.addEventListener("click", async () => {
      const updated = await setOutputRoot(null).catch(() => null);
      if (updated) {
        writeOutputRootPath(null);
        updateAll(updated);
      }
    });
  });

  document.addEventListener("click", (ev) => {
    if (!entries.some((e) => e.menu.contains(ev.target as Node))) {
      closeAll();
    }
  });

  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape") {
      closeAll();
    }
  });
}

const artifactNames = [
  "BaseColor.png",
  "Normal.png",
  "AO.png",
  "Roughness.png",
  "Metallic.png",
  "ORM.png",
  "Height.png",
  "TexturePortalMaterial.json",
] as const;

const initWebDownloads = (entries: OutputMenuEntry[]): void => {
  const requestId = (): string | null => getRunState().result?.request_id ?? null;

  for (const entry of entries) {
    entry.trigger.textContent = "Downloads";
    entry.path.textContent = "Run a texture to download outputs";
    entry.path.title = "Browser outputs are kept in memory until the next page load.";
    entry.warning.hidden = true;
    entry.choose.textContent = "ZIP";
    entry.open.textContent = "BaseColor";
    entry.reset.hidden = false;
    entry.reset.textContent = "Material";

    const actions = entry.menu.querySelector<HTMLElement>(".output-menu-actions");
    if (actions) {
      for (const name of artifactNames.filter(
        (artifact) => artifact !== "BaseColor.png" && artifact !== "TexturePortalMaterial.json",
      )) {
        const button = document.createElement("button");
        button.className = "ui-button";
        button.type = "button";
        button.textContent = name.replace(".png", "").replace("TexturePortalMaterial.json", "Material");
        button.addEventListener("click", () => {
          const active = requestId();
          if (active) {
            downloadArtifact(active, name);
          }
        });
        actions.append(button);
      }
    }

    entry.trigger.addEventListener("click", (ev) => {
      ev.stopPropagation();
      const active = requestId();
      entry.path.textContent = active ? `In-memory run ${active}` : "Run a texture to download outputs";
      entry.path.title = entry.path.textContent;
      entries.forEach((other) => {
        const shouldOpen = other === entry ? !entry.expanded : false;
        other.expanded = shouldOpen;
        applyMenuExpanded(other.menu, other.trigger, shouldOpen);
      });
    });

    entry.choose.addEventListener("click", () => {
      const active = requestId();
      if (active) {
        downloadZip(entry, active);
      }
    });
    entry.open.addEventListener("click", () => {
      const active = requestId();
      if (active) {
        downloadArtifact(active, "BaseColor.png");
      }
    });
    entry.reset.addEventListener("click", () => {
      const active = requestId();
      if (active) {
        downloadArtifact(active, "TexturePortalMaterial.json");
      }
    });
  }

  document.addEventListener("click", (ev) => {
    if (!entries.some((entry) => entry.menu.contains(ev.target as Node))) {
      entries.forEach((entry) => {
        entry.expanded = false;
        applyMenuExpanded(entry.menu, entry.trigger, false);
      });
    }
  });
};

const downloadZip = (entry: OutputMenuEntry, requestId: string): void => {
  const previousLabel = entry.choose.textContent ?? "ZIP";
  entry.choose.disabled = true;
  entry.choose.textContent = "Zipping";
  entry.warning.textContent = "";
  entry.warning.hidden = true;

  void downloadArtifactZip(requestId)
    .catch((error: unknown) => {
      entry.warning.textContent = error instanceof Error ? error.message : String(error);
      entry.warning.hidden = false;
    })
    .finally(() => {
      entry.choose.disabled = false;
      entry.choose.textContent = previousLabel;
    });
};
