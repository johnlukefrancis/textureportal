// Path: app/src/ui/nav_action_timer.ts
// Description: Lightweight timer for nav action status.

export type NavActionTimer = {
  start: () => void;
  stop: () => void;
  isRunning: () => boolean;
};

type NavActionTimerConfig = {
  onTick: (elapsedMs: number) => void;
  intervalMs?: number;
};

export const createNavActionTimer = ({
  onTick,
  intervalMs = 100,
}: NavActionTimerConfig): NavActionTimer => {
  let timerId: number | null = null;
  let startMs = 0;

  const tick = () => {
    if (timerId === null) {
      return;
    }
    onTick(performance.now() - startMs);
  };

  const start = () => {
    startMs = performance.now();
    if (timerId !== null) {
      window.clearInterval(timerId);
    }
    timerId = window.setInterval(tick, intervalMs);
    onTick(0);
  };

  const stop = () => {
    if (timerId === null) {
      return;
    }
    window.clearInterval(timerId);
    timerId = null;
    onTick(performance.now() - startMs);
  };

  const isRunning = () => timerId !== null;

  return { start, stop, isRunning };
};
