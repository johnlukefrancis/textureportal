// Path: app/src/shell/tabs.ts
// Description: Shell tab switching logic.

import { createLogger } from "../obs/log";

const logger = createLogger("ui.shell");

type ViewId = "viewer" | "tile";

const VIEW_ATTRIBUTE = "view";

const parseView = (value: string | undefined | null): ViewId | null => {
  if (value === "viewer" || value === "tile") {
    return value;
  }
  return null;
};

const setActiveView = (view: ViewId, buttons: HTMLButtonElement[]) => {
  document.body.dataset[VIEW_ATTRIBUTE] = view;
  buttons.forEach((button) => {
    const isActive = button.dataset.viewTab === view;
    button.classList.toggle("is-active", isActive);
    button.setAttribute("aria-selected", isActive ? "true" : "false");
  });
};

export const initTabs = () => {
  const buttons = Array.from(
    document.querySelectorAll<HTMLButtonElement>("[data-view-tab]"),
  );
  if (buttons.length === 0) {
    return;
  }

  const initial =
    parseView(document.body.dataset[VIEW_ATTRIBUTE]) ??
    parseView(buttons.find((button) => button.classList.contains("is-active"))?.dataset.viewTab) ??
    "viewer";

  setActiveView(initial, buttons);

  buttons.forEach((button) => {
    button.addEventListener("click", () => {
      const view = parseView(button.dataset.viewTab);
      if (!view) {
        return;
      }
      setActiveView(view, buttons);
      logger.info("tab_switch", { view });
    });
  });
};
