// Path: app/src/debug/console_render.ts
// Description: Render log entries to the console DOM list.

import type { AppLogEntry } from "../gen/textureportal_contract";
import type { ConsoleDom } from "./console_dom";
import type { ConsoleState } from "./console_state";
import { getVisibleEntries, isEntryVisible } from "./console_state";

const MAX_RENDERED_ROWS = 5000;

const LEVEL_SHORT: Record<string, string> = {
  trace: "TRC",
  debug: "DBG",
  info: "INF",
  warn: "WRN",
  error: "ERR",
};

/** Compute base timestamp from earliest entry in state. */
function getBaseMs(state: ConsoleState): number {
  if (state.entries.length === 0) {
    return 0;
  }
  return state.entries[0].timestamp_ms;
}

/** Format timestamp_ms as HH:MM:SS.mmm relative to baseMs. */
export function formatTimestamp(timestampMs: number, baseMs: number): string {
  const elapsed = Math.max(0, timestampMs - baseMs);
  const ms = elapsed % 1000;
  const totalSec = Math.floor(elapsed / 1000);
  const sec = totalSec % 60;
  const totalMin = Math.floor(totalSec / 60);
  const min = totalMin % 60;
  const hr = Math.floor(totalMin / 60);
  return (
    String(hr).padStart(2, "0") + ":" +
    String(min).padStart(2, "0") + ":" +
    String(sec).padStart(2, "0") + "." +
    String(ms).padStart(3, "0")
  );
}

/** Build a single row element for an entry. */
export function createEntryRow(entry: AppLogEntry, baseMs: number): HTMLDivElement {
  const row = document.createElement("div");
  row.className = "console-row";
  row.dataset.level = entry.level;
  row.dataset.seq = String(entry.seq);

  const colSeq = document.createElement("span");
  colSeq.className = "console-col-seq";
  colSeq.textContent = String(entry.seq);

  const colTime = document.createElement("span");
  colTime.className = "console-col-time";
  colTime.textContent = formatTimestamp(entry.timestamp_ms, baseMs);

  const colLevel = document.createElement("span");
  colLevel.className = "console-col-level";
  colLevel.textContent = LEVEL_SHORT[entry.level] ?? entry.level;

  const colSource = document.createElement("span");
  colSource.className = "console-col-source";
  colSource.textContent = entry.source;

  const colTarget = document.createElement("span");
  colTarget.className = "console-col-target";
  colTarget.textContent = entry.target;
  colTarget.title = entry.target;

  const colReqId = document.createElement("span");
  colReqId.className = "console-col-reqid";
  if (entry.request_id !== null) {
    colReqId.textContent = entry.request_id.slice(0, 8);
    colReqId.title = entry.request_id;
  }

  const colMsg = document.createElement("span");
  colMsg.className = "console-col-msg";
  colMsg.textContent = entry.message;

  row.append(colSeq, colTime, colLevel, colSource, colTarget, colReqId, colMsg);
  return row;
}

/** Full re-render of visible entries (used after filter/level change). */
export function renderAll(dom: ConsoleDom, state: ConsoleState): void {
  dom.list.innerHTML = "";
  const baseMs = getBaseMs(state);
  const visible = getVisibleEntries(state);
  const fragment = document.createDocumentFragment();
  for (const entry of visible) {
    fragment.appendChild(createEntryRow(entry, baseMs));
  }
  dom.list.appendChild(fragment);
  if (state.tailEnabled) {
    scrollToBottom(dom);
  }
}

/** Append a single entry row if it passes filters. Auto-scrolls if tail is on. */
export function renderEntry(dom: ConsoleDom, state: ConsoleState, entry: AppLogEntry): void {
  if (!isEntryVisible(state, entry)) {
    return;
  }
  const baseMs = getBaseMs(state);
  const row = createEntryRow(entry, baseMs);
  dom.list.appendChild(row);
  trimRenderedRows(dom, MAX_RENDERED_ROWS);
  if (state.tailEnabled) {
    scrollToBottom(dom);
  }
}

/** Trim rendered rows to stay within max visible count. */
export function trimRenderedRows(dom: ConsoleDom, maxVisible: number): void {
  while (dom.list.childElementCount > maxVisible) {
    dom.list.removeChild(dom.list.firstElementChild!);
  }
}

/** Scroll to bottom of list container. */
export function scrollToBottom(dom: ConsoleDom): void {
  dom.listContainer.scrollTop = dom.listContainer.scrollHeight;
}

const FIELDS_JSON_MAX_LEN = 1000;

/** Sanitize fields_json for TSV export: replace whitespace control chars, truncate. */
function sanitizeFieldsForTsv(raw: string | null): string {
  if (raw === null) {
    return "";
  }
  const cleaned = raw.replace(/[\t\r\n]/g, " ");
  if (cleaned.length <= FIELDS_JSON_MAX_LEN) {
    return cleaned;
  }
  return cleaned.slice(0, FIELDS_JSON_MAX_LEN) + "…(truncated)";
}

/** Format entries as tab-separated text for clipboard. */
function entriesToText(entries: AppLogEntry[]): string {
  const baseMs = entries.length > 0 ? entries[0].timestamp_ms : 0;
  return entries
    .map((e) => {
      const time = formatTimestamp(e.timestamp_ms, baseMs);
      const level = LEVEL_SHORT[e.level] ?? e.level;
      const fields = sanitizeFieldsForTsv(e.fields_json);
      return `${e.seq}\t${time}\t${level}\t${e.source}\t${e.target}\t${e.request_id ?? ""}\t${e.message}\t${fields}`;
    })
    .join("\n");
}

/** Copy visible (filtered) entries to clipboard. */
export function copyVisibleToClipboard(state: ConsoleState): Promise<void> {
  const visible = getVisibleEntries(state);
  return navigator.clipboard.writeText(entriesToText(visible));
}

/** Copy all entries to clipboard regardless of filter. */
export function copyAllToClipboard(state: ConsoleState): Promise<void> {
  return navigator.clipboard.writeText(entriesToText(state.entries));
}
