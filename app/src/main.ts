// Path: app/src/main.ts
// Description: App bootstrap and view initialization.

import "./state/run_state";
import { installGlobalErrorCapture } from "./obs/global_errors";
import { installUIActionCapture } from "./obs/ui_actions";

installGlobalErrorCapture();
installUIActionCapture();

const finishBoot = () => {
  document.body.classList.remove("booting");
  const overlay = document.querySelector<HTMLElement>("#boot-overlay");
  if (!overlay) {
    return;
  }
  overlay.addEventListener(
    "transitionend",
    () => {
      overlay.remove();
    },
    { once: true },
  );
  overlay.style.opacity = "0";
};

const search = new URLSearchParams(window.location.search);
const mode = search.get("mode");
const isToast = search.get("toast") === "1" || window.__textureportalToast === true;
const isDebug = mode === "debug" || window.__textureportalDebug === true;

if (isToast) {
  document.body.classList.add("toast-mode");
  document.documentElement.classList.add("toast-mode");
  import("./toast").finally(finishBoot);
} else if (isDebug) {
  document.body.classList.add("debug-mode");
  document.documentElement.classList.add("debug-mode");
  import("./debug/init")
    .then((mod) => mod.initDebug())
    .finally(finishBoot);
} else {
  document.body.classList.add("drop-mode");
  document.documentElement.classList.add("drop-mode");
  if (!window.__tp_initialized) {
    window.__tp_initialized = true;
    Promise.all([
      import("./drop/index").then((mod) => mod.initDrop()),
      import("./preview/index").then((mod) => mod.initPreview()),
      import("./tile_checker/index").then((mod) => mod.initTileChecker()),
      import("./shell/tabs").then((mod) => mod.initTabs()),
      import("./output_root/index").then((mod) => mod.initOutputRoot()),
    ]).finally(finishBoot);
  } else {
    finishBoot();
  }
}

if (import.meta.hot) {
  import.meta.hot.accept();
}
