/** Upper bound on the wait, so a busy JS thread cannot postpone the task forever. */
const MAX_IDLE_WAIT_MS = 1000;

/** Runs a task once the JS thread is idle, e.g. after a screen transition. */
export function runWhenIdle(task: () => void): { cancel: () => void } {
  const id = requestIdleCallback(() => task(), { timeout: MAX_IDLE_WAIT_MS });
  return { cancel: () => cancelIdleCallback(id) };
}
