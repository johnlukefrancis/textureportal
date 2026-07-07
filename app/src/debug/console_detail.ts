// Path: app/src/debug/console_detail.ts
// Description: Entry detail overlay for the debug console.

import type { AppLogEntry } from "../gen/textureportal_contract";
import type { ConsoleState } from "./console_state";
import { formatTimestamp } from "./console_render";

let activePanel: HTMLDivElement | null = null;

/** Find entry in state by seq number. */
function findEntryBySeq(state: ConsoleState, seq: number): AppLogEntry | null {
  return state.entries.find((e) => e.seq === seq) ?? null;
}

/** Format fields_json as indented JSON, or return raw on parse failure. */
function formatFieldsJson(raw: string | null): string | null {
  if (raw === null) {
    return null;
  }
  try {
    return JSON.stringify(JSON.parse(raw) as unknown, null, 2);
  } catch {
    return raw;
  }
}

/** Close the active detail panel if any. */
export function closeDetailPanel(): void {
  if (activePanel) {
    activePanel.remove();
    activePanel = null;
  }
}

/** Open detail panel for a given row click. */
export function openDetailPanel(state: ConsoleState, row: HTMLDivElement, container: HTMLElement): void {
  closeDetailPanel();

  const seqStr = row.dataset.seq;
  if (!seqStr) {
    return;
  }
  const seq = Number(seqStr);
  const entry = findEntryBySeq(state, seq);
  if (!entry) {
    return;
  }

  const baseMs = state.entries.length > 0 ? state.entries[0].timestamp_ms : 0;

  const panel = document.createElement("div");
  panel.className = "console-detail-panel";

  const fields: Array<[string, string | null]> = [
    ["seq", String(entry.seq)],
    ["time", formatTimestamp(entry.timestamp_ms, baseMs)],
    ["level", entry.level],
    ["source", entry.source],
    ["target", entry.target],
    ["message", entry.message],
    ["request_id", entry.request_id],
    ["span_id", entry.span_id],
    ["fields_json", formatFieldsJson(entry.fields_json)],
  ];

  const dl = document.createElement("dl");
  dl.className = "console-detail-fields";
  for (const [key, value] of fields) {
    const dt = document.createElement("dt");
    dt.textContent = key;
    const dd = document.createElement("dd");
    if (key === "fields_json" && value !== null) {
      const pre = document.createElement("pre");
      pre.textContent = value;
      dd.appendChild(pre);
    } else {
      dd.textContent = value ?? "(null)";
      if (value === null) {
        dd.classList.add("is-null");
      }
    }
    dl.append(dt, dd);
  }
  panel.appendChild(dl);

  const copyBtn = document.createElement("button");
  copyBtn.className = "console-action ui-button console-detail-copy";
  copyBtn.type = "button";
  copyBtn.textContent = "Copy Entry JSON";
  copyBtn.addEventListener("click", (e) => {
    e.stopPropagation();
    void navigator.clipboard.writeText(JSON.stringify(entry, null, 2));
  });
  panel.appendChild(copyBtn);

  container.appendChild(panel);
  activePanel = panel;
}

/** Install global listeners for closing detail panel. */
export function installDetailCloseListeners(): void {
  document.addEventListener("click", (e) => {
    if (!activePanel) {
      return;
    }
    const target = e.target as Node;
    if (!activePanel.contains(target)) {
      closeDetailPanel();
    }
  });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      closeDetailPanel();
    }
  });
}
