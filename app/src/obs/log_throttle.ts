// Path: app/src/obs/log_throttle.ts
// Description: Trailing-edge debounce wrapper for throttled log calls.

export const createThrottledLog = (
  logFn: (message: string, fields: Record<string, unknown>) => void,
  delayMs: number,
) => {
  let timer: ReturnType<typeof setTimeout> | null = null;
  let pending: { message: string; fields: Record<string, unknown> } | null = null;
  return (message: string, fields: Record<string, unknown>) => {
    pending = { message, fields };
    if (timer !== null) {
      return;
    }
    timer = setTimeout(() => {
      timer = null;
      if (pending) {
        logFn(pending.message, pending.fields);
      }
      pending = null;
    }, delayMs);
  };
};
