// Path: app/src/toast/index.ts
// Description: Toast UI helpers.

import { listenAppEvent } from "../platform/events";

const toast = document.getElementById("toast-root");
const message = document.getElementById("message");

let hideTimer: number | undefined;
const defaultMessage = message?.textContent?.trim() || "Maps generated";
const SHOW_DURATION = 1200;
const EXIT_DURATION = 150;

function showToast(text: string) {
  if (!(toast instanceof HTMLDivElement) || !(message instanceof HTMLDivElement)) {
    return;
  }

  const payload = text.trim().length > 0 ? text : defaultMessage;
  message.textContent = payload;

  if (hideTimer) {
    window.clearTimeout(hideTimer);
  }

  toast.classList.remove("hiding");
  toast.classList.add("show");

  hideTimer = window.setTimeout(() => {
    toast.classList.add("hiding");
    toast.classList.remove("show");

    window.setTimeout(() => {
      toast.classList.remove("hiding");
    }, EXIT_DURATION);
  }, SHOW_DURATION);
}

void listenAppEvent<string>("toast-message", (event) => {
  showToast(event.payload);
});
