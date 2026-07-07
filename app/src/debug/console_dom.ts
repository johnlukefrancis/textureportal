// Path: app/src/debug/console_dom.ts
// Description: DOM queries for the debug console elements.

export type ConsoleDom = {
  logPath: HTMLSpanElement;
  openLogsButton: HTMLButtonElement;
  filterInput: HTMLInputElement;
  levelButtons: HTMLButtonElement[];
  tailButton: HTMLButtonElement;
  copyVisibleButton: HTMLButtonElement;
  copyAllButton: HTMLButtonElement;
  listContainer: HTMLDivElement;
  list: HTMLDivElement;
};

function requireElement<T extends HTMLElement>(selector: string): T {
  const el = document.querySelector<T>(selector);
  if (!el) {
    throw new Error(`debug console: missing element "${selector}"`);
  }
  return el;
}

export function getConsoleDom(): ConsoleDom {
  return {
    logPath: requireElement<HTMLSpanElement>("#console-log-path"),
    openLogsButton: requireElement<HTMLButtonElement>("#console-open-logs"),
    filterInput: requireElement<HTMLInputElement>("#console-filter"),
    levelButtons: Array.from(document.querySelectorAll<HTMLButtonElement>(".console-level")),
    tailButton: requireElement<HTMLButtonElement>("#console-tail"),
    copyVisibleButton: requireElement<HTMLButtonElement>("#console-copy-visible"),
    copyAllButton: requireElement<HTMLButtonElement>("#console-copy-all"),
    listContainer: requireElement<HTMLDivElement>("#console-list-container"),
    list: requireElement<HTMLDivElement>("#console-list"),
  };
}
