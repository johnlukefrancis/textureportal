// Path: app/src/output_root/index.ts
// Description: Output menu initialization and multi-instance sync.

import {
  getOutputRoot,
  setOutputRoot,
  openOutputRoot,
  pickOutputRoot,
} from "../ipc/output_root";
import type { OutputRootInfo } from "../ipc/output_root";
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

  const updateAll = (info: OutputRootInfo): void => {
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
