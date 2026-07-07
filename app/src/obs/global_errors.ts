// Path: app/src/obs/global_errors.ts
// Description: Global error and unhandled rejection capture, dispatched to run log.

import { createLogger } from "./log";

let installed = false;

export const installGlobalErrorCapture = (): void => {
  if (installed) {
    return;
  }
  installed = true;

  const errorLogger = createLogger("ui.global.error");
  const rejectionLogger = createLogger("ui.global.unhandled_rejection");

  let inHandler = false;

  window.addEventListener("error", (event: ErrorEvent) => {
    if (inHandler) {
      return;
    }
    inHandler = true;
    try {
      errorLogger.error(event.message || "Uncaught error", {
        filename: event.filename ?? null,
        lineno: event.lineno ?? null,
        colno: event.colno ?? null,
        stack: event.error instanceof Error ? event.error.stack ?? null : null,
      });
    } finally {
      inHandler = false;
    }
  });

  window.addEventListener("unhandledrejection", (event: PromiseRejectionEvent) => {
    if (inHandler) {
      return;
    }
    inHandler = true;
    try {
      const reason: unknown = event.reason;
      const message =
        reason instanceof Error
          ? reason.message
          : typeof reason === "string"
            ? reason
            : "Unhandled promise rejection";
      const stack = reason instanceof Error ? reason.stack ?? null : null;
      rejectionLogger.error(message, { stack, reason_type: typeof reason });
    } finally {
      inHandler = false;
    }
  });
};
