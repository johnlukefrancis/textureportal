// Path: app/src/debug/console_state.ts
// Description: Console state: entry buffer, filter text, level toggles.

import type { AppLogEntry, AppLogLevel } from "../gen/textureportal_contract";

const MAX_ENTRIES = 5000;

const DEFAULT_LEVELS: AppLogLevel[] = ["info", "warn", "error"];

export type ConsoleState = {
  entries: AppLogEntry[];
  filterText: string;
  activeLevels: Set<AppLogLevel>;
  tailEnabled: boolean;
};

export function createConsoleState(): ConsoleState {
  return {
    entries: [],
    filterText: "",
    activeLevels: new Set<AppLogLevel>(DEFAULT_LEVELS),
    tailEnabled: true,
  };
}

/** Append entries in bulk, trim to MAX_ENTRIES. Returns count of entries dropped. */
export function appendEntries(state: ConsoleState, entries: AppLogEntry[]): number {
  state.entries.push(...entries);
  let dropped = 0;
  if (state.entries.length > MAX_ENTRIES) {
    dropped = state.entries.length - MAX_ENTRIES;
    state.entries.splice(0, dropped);
  }
  return dropped;
}

/** Append a single entry. Returns true if oldest was dropped. */
export function appendEntry(state: ConsoleState, entry: AppLogEntry): boolean {
  state.entries.push(entry);
  if (state.entries.length > MAX_ENTRIES) {
    state.entries.shift();
    return true;
  }
  return false;
}

/** Returns entries matching current filter + level state. */
export function getVisibleEntries(state: ConsoleState): AppLogEntry[] {
  return state.entries.filter((entry) => isEntryVisible(state, entry));
}

/** Returns true if entry passes current filter + level state. */
export function isEntryVisible(state: ConsoleState, entry: AppLogEntry): boolean {
  if (!state.activeLevels.has(entry.level)) {
    return false;
  }
  if (state.filterText.length === 0) {
    return true;
  }
  const filter = state.filterText;
  return (
    entry.target.toLowerCase().includes(filter) ||
    entry.message.toLowerCase().includes(filter) ||
    (entry.request_id !== null && entry.request_id.toLowerCase().includes(filter)) ||
    (entry.span_id !== null && entry.span_id.toLowerCase().includes(filter)) ||
    (entry.fields_json !== null && entry.fields_json.toLowerCase().includes(filter))
  );
}

export function setFilterText(state: ConsoleState, text: string): void {
  state.filterText = text.toLowerCase();
}

/** Toggle a level. Returns the new active state for that level. */
export function toggleLevel(state: ConsoleState, level: AppLogLevel): boolean {
  if (state.activeLevels.has(level)) {
    state.activeLevels.delete(level);
    return false;
  }
  state.activeLevels.add(level);
  return true;
}

export function isLevelActive(state: ConsoleState, level: AppLogLevel): boolean {
  return state.activeLevels.has(level);
}

export function setTailEnabled(state: ConsoleState, enabled: boolean): void {
  state.tailEnabled = enabled;
}
