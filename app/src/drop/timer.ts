// Path: app/src/drop/timer.ts
// Description: Drop mode timer helpers.

export type DropTimer = {
  start: () => void;
  stop: () => void;
};

export const createDropTimer = (label: HTMLElement | null): DropTimer => {
  let timerId: number | null = null;
  let timerStart = 0;

  const update = () => {
    if (!label) {
      return;
    }
    const elapsedMs = performance.now() - timerStart;
    label.textContent = `PROCESSING ${(elapsedMs / 1000).toFixed(1)}s`;
  };

  const start = () => {
    if (!label) {
      return;
    }
    timerStart = performance.now();
    label.textContent = "PROCESSING 0.0s";
    if (timerId !== null) {
      window.clearInterval(timerId);
    }
    timerId = window.setInterval(update, 100);
  };

  const stop = () => {
    if (timerId !== null) {
      window.clearInterval(timerId);
      timerId = null;
    }
    // Final time shown briefly before state resets to READY
    update();
  };

  return { start, stop };
};
