// Path: app/src/obs/ui_actions.ts
// Description: Document-level click delegation logger for actionable UI elements.

import { createLogger } from "./log";

const ACTIONABLE_SELECTOR = [
  "button",
  "[role=tab]",
  "[role=button]",
  "[role=menuitem]",
  "[role=menuitemcheckbox]",
  "[role=menuitemradio]",
  "input[type=submit]",
].join(",");

const MAX_TEXT_LEN = 40;
const MAX_DATASET_KEYS = 6;
const MAX_DATASET_VALUE_LEN = 30;

let installed = false;

type ElementIdent = {
  tag: string;
  id: string | null;
  aria_label: string | null;
  role: string | null;
  title: string | null;
  text: string | null;
};

type ViewContext = {
  active_view: string | null;
  view_panel: string | null;
  view_tab: string | null;
};

function truncate(s: string, max: number): string {
  return s.length > max ? s.slice(0, max) + "\u2026" : s;
}

/** Extract identifying fields from an actionable element. */
function identifyElement(el: Element): ElementIdent {
  const tag = el.tagName.toLowerCase();
  const id = el.id || null;
  const ariaLabel = el.getAttribute("aria-label") || null;
  const role = el.getAttribute("role") || null;
  const title = el.getAttribute("title") || null;
  const rawText = el.textContent?.trim() || null;
  const text = rawText ? truncate(rawText, MAX_TEXT_LEN) : null;
  return { tag, id, aria_label: ariaLabel, role, title, text };
}

/** Determine the view context surrounding the clicked element. */
function getViewContext(el: Element): ViewContext {
  const activeTab = document.querySelector(".view-tab.is-active");
  const active_view = activeTab?.getAttribute("data-view-tab") ?? null;

  const panel = el.closest("[data-view-panel]");
  const view_panel = panel?.getAttribute("data-view-panel") ?? null;

  const tab = el.closest("[data-view-tab]");
  const view_tab = tab?.getAttribute("data-view-tab")
    ?? (el as HTMLElement).dataset?.viewTab
    ?? null;

  return { active_view, view_panel, view_tab };
}

/** Collect dataset attributes from the element, bounded in count and value length. */
function getFilteredDataset(el: Element): Record<string, string> | null {
  if (!(el instanceof HTMLElement)) {
    return null;
  }
  const entries = Object.entries(el.dataset);
  if (entries.length === 0) {
    return null;
  }
  const result: Record<string, string> = {};
  let count = 0;
  for (const [key, value] of entries) {
    if (count >= MAX_DATASET_KEYS) break;
    if (key.length > MAX_DATASET_VALUE_LEN) continue;
    if (value === undefined) continue;
    result[key] = truncate(value, MAX_DATASET_VALUE_LEN);
    count++;
  }
  return count > 0 ? result : null;
}

/** Extract modifier keys and button from the mouse event. */
function getEventModifiers(event: MouseEvent): Record<string, boolean | number> | null {
  const mods: Record<string, boolean | number> = {};
  if (event.ctrlKey) mods.ctrl = true;
  if (event.shiftKey) mods.shift = true;
  if (event.altKey) mods.alt = true;
  if (event.metaKey) mods.meta = true;
  if (event.button !== 0) mods.button = event.button;
  return Object.keys(mods).length > 0 ? mods : null;
}

/** Build a human-readable action hint for the log message. */
function buildActionHint(
  ident: ElementIdent,
  viewCtx: ViewContext,
  dataset: Record<string, string> | null,
): string {
  const parts: string[] = ["click"];

  if (ident.id) {
    parts.push(`#${ident.id}`);
  }
  if (ident.aria_label) {
    parts.push(`aria="${truncate(ident.aria_label, MAX_TEXT_LEN)}"`);
  } else if (ident.text) {
    parts.push(`"${ident.text}"`);
  }

  const view = viewCtx.view_panel ?? viewCtx.view_tab ?? viewCtx.active_view;
  if (view) {
    parts.push(`view=${view}`);
  }

  if (dataset) {
    for (const [key, value] of Object.entries(dataset)) {
      if (parts.length >= 6) break;
      parts.push(`${key}=${value}`);
    }
  }

  // If we only have "click" and no identifiers, return empty to trigger warn path
  return parts.length > 1 ? parts.join(" ") : "";
}

export const installUIActionCapture = (): void => {
  if (installed) {
    return;
  }
  installed = true;

  const logger = createLogger("ui.actions");

  document.addEventListener("click", (event) => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    if (target.closest("#debug-root")) {
      return;
    }
    const actionable = target.closest(ACTIONABLE_SELECTOR);
    if (!actionable) {
      return;
    }

    const ident = identifyElement(actionable);
    const viewCtx = getViewContext(actionable);
    const dataset = getFilteredDataset(actionable);
    const modifiers = getEventModifiers(event);

    const hint = buildActionHint(ident, viewCtx, dataset);

    const fields: Record<string, unknown> = {
      ...ident,
      ...viewCtx,
    };
    if (dataset) fields.dataset = dataset;
    if (modifiers) fields.modifiers = modifiers;

    if (hint) {
      logger.debug(hint, fields);
    } else {
      logger.warn("unidentifiable_click", fields);
    }
  }, { capture: true });
};
