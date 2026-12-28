import { abortable, throwIfAborted } from './abort';

interface Run<T> {
  promise: Promise<T>;
  controller: AbortController;
  waiting: number;
}

/**
 * Work that several callers can wait for, such as one download wanted by the
 * player and by Settings. It is cancelled only when nobody waits any more.
 */
export class SharedTask<T> {
  private current: Run<T> | null = null;
  private lastEnd: Promise<unknown> = Promise.resolve();

  constructor(private readonly work: (signal: AbortSignal) => Promise<T>) {}

  async join(signal?: AbortSignal): Promise<T> {
    throwIfAborted(signal);
    const run = this.current ?? this.start();
    run.waiting += 1;
    try {
      return await abortable(run.promise, signal);
    } finally {
      run.waiting -= 1;
      if (run.waiting === 0 && this.current === run) this.cancel();
    }
  }

  /** Stops the work for everybody who waits for it. */
  cancel(): void {
    const run = this.current;
    this.current = null;
    run?.controller.abort();
  }

  private start(): Run<T> {
    const controller = new AbortController();
    const { signal } = controller;
    // A cancelled run may still be cleaning up, and must not do it to this one
    const work = this.lastEnd.then(() => {
      throwIfAborted(signal);
      return this.work(signal);
    });
    this.lastEnd = work.catch(() => {});

    const run: Run<T> = {
      controller,
      waiting: 0,
      promise: abortable(work, signal).finally(() => {
        if (this.current === run) this.current = null;
      }),
    };
    this.current = run;
    return run;
  }
}
