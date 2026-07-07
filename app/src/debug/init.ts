// Path: app/src/debug/init.ts
// Description: Initialize the debug console: snapshot, stream, controls.

import { getConsoleDom } from "./console_dom";
import {
  appendEntries,
  appendEntry,
  createConsoleState,
  isLevelActive,
  setFilterText,
  setTailEnabled,
  toggleLevel,
} from "./console_state";
import {
  copyAllToClipboard,
  copyVisibleToClipboard,
  renderAll,
  renderEntry,
  scrollToBottom,
} from "./console_render";
import { installDetailCloseListeners, openDetailPanel } from "./console_detail";
import { startStream } from "./console_stream";
import { createLogger } from "../obs/log";
import { isTauriRuntime } from "../platform/runtime";
import { invokeTauri } from "../platform/tauri";
import type { AppLogLevel } from "../gen/textureportal_contract";

const SCROLL_THRESHOLD = 40;

export function initDebug(): void {
  const dom = getConsoleDom();
  const state = createConsoleState();
  syncLevelButtons(dom.levelButtons, state);

  void startStream({
    onLogPath: (path) => {
      dom.logPath.textContent = path;
      dom.logPath.title = path;
    },
    onSnapshot: (entries) => {
      appendEntries(state, entries);
      renderAll(dom, state);
    },
    onEntry: (entry) => {
      appendEntry(state, entry);
      renderEntry(dom, state, entry);
    },
  });

  // Filter input
  dom.filterInput.addEventListener("input", () => {
    setFilterText(state, dom.filterInput.value);
    renderAll(dom, state);
  });

  // Level toggles
  for (const btn of dom.levelButtons) {
    btn.addEventListener("click", () => {
      const level = btn.dataset.level as AppLogLevel | undefined;
      if (!level) {
        return;
      }
      const nowActive = toggleLevel(state, level);
      btn.classList.toggle("is-active", nowActive);
      btn.setAttribute("aria-pressed", String(nowActive));
      renderAll(dom, state);
    });
  }

  // Tail toggle button
  dom.tailButton.addEventListener("click", () => {
    const next = !state.tailEnabled;
    setTailEnabled(state, next);
    dom.tailButton.classList.toggle("is-active", next);
    dom.tailButton.setAttribute("aria-pressed", String(next));
    if (next) {
      scrollToBottom(dom);
    }
  });

  // Auto-pause tail on manual scroll up
  dom.listContainer.addEventListener("scroll", () => {
    if (!state.tailEnabled) {
      return;
    }
    const { scrollTop, scrollHeight, clientHeight } = dom.listContainer;
    if (scrollTop + clientHeight < scrollHeight - SCROLL_THRESHOLD) {
      setTailEnabled(state, false);
      dom.tailButton.classList.remove("is-active");
      dom.tailButton.setAttribute("aria-pressed", "false");
    }
  });

  // Copy buttons
  dom.copyVisibleButton.addEventListener("click", () => {
    void copyVisibleToClipboard(state);
  });
  dom.copyAllButton.addEventListener("click", () => {
    void copyAllToClipboard(state);
  });

  // Open logs directory
  const openLogsLog = createLogger("ui.debug.open_logs");
  dom.openLogsButton.addEventListener("click", () => {
    if (!isTauriRuntime()) {
      openLogsLog.info("Browser build has no local logs directory");
      return;
    }
    invokeTauri<string>("obs_open_logs_dir").catch((err: unknown) => {
      const message = err instanceof Error ? err.message : String(err);
      openLogsLog.error("Failed to open logs directory", { error: message });
    });
  });

  // Entry detail panel
  const debugRoot = document.getElementById("debug-root");
  if (debugRoot) {
    installDetailCloseListeners();
    dom.list.addEventListener("click", (e) => {
      const target = e.target as HTMLElement;
      const row = target.closest<HTMLDivElement>(".console-row");
      if (!row) {
        return;
      }
      openDetailPanel(state, row, debugRoot);
    });
  }
}

function syncLevelButtons(buttons: HTMLButtonElement[], state: ReturnType<typeof createConsoleState>): void {
  for (const button of buttons) {
    const level = button.dataset.level as AppLogLevel | undefined;
    if (!level) {
      continue;
    }
    const active = isLevelActive(state, level);
    button.classList.toggle("is-active", active);
    button.setAttribute("aria-pressed", String(active));
  }
}
