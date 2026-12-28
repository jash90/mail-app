import { isAbortError } from '@/src/features/tts/services/abort';
import { SharedTask } from '@/src/features/tts/services/sharedTask';

const flush = () => new Promise((resolve) => setTimeout(resolve, 0));

function createWork() {
  const runs: { signal: AbortSignal; finish: (value: string) => void }[] = [];
  const work = jest.fn(
    (signal: AbortSignal) =>
      new Promise<string>((finish) => {
        runs.push({ signal, finish });
      }),
  );
  return { runs, work };
}

describe('SharedTask', () => {
  it('does the work once for everybody who waits', async () => {
    const { runs, work } = createWork();
    const task = new SharedTask(work);
    const results = Promise.all([task.join(), task.join()]);
    await flush();
    runs[0]!.finish('done');
    expect(await results).toEqual(['done', 'done']);
    expect(work).toHaveBeenCalledTimes(1);
    expect(runs[0]!.signal.aborted).toBe(false);
  });

  it('goes on while somebody still waits', async () => {
    const { runs, work } = createWork();
    const task = new SharedTask(work);
    const impatient = new AbortController();
    const first = task.join(impatient.signal);
    const second = task.join();
    await flush();
    impatient.abort();
    await first.catch((error) => expect(isAbortError(error)).toBe(true));
    expect(runs[0]!.signal.aborted).toBe(false);
    runs[0]!.finish('done');
    expect(await second).toBe('done');
  });

  it('is cancelled when nobody waits any more', async () => {
    const { runs, work } = createWork();
    const task = new SharedTask(work);
    const caller = new AbortController();
    const result = task.join(caller.signal).catch(isAbortError);
    await flush();
    caller.abort();
    expect(await result).toBe(true);
    expect(runs[0]!.signal.aborted).toBe(true);
  });

  it('starts again only after a cancelled run has cleaned up', async () => {
    const { runs, work } = createWork();
    const task = new SharedTask(work);
    const cancelled = task.join().catch(isAbortError);
    await flush();
    task.cancel();
    expect(await cancelled).toBe(true);

    const retry = task.join();
    await flush();
    expect(work).toHaveBeenCalledTimes(1);
    runs[0]!.finish('late');
    await flush();
    expect(work).toHaveBeenCalledTimes(2);
    runs[1]!.finish('second');
    expect(await retry).toBe('second');
  });

  it('can be tried again after a failure', async () => {
    const work = jest
      .fn<Promise<string>, [AbortSignal]>()
      .mockRejectedValueOnce(new Error('offline'))
      .mockResolvedValueOnce('done');
    const task = new SharedTask(work);
    await expect(task.join()).rejects.toThrow('offline');
    expect(await task.join()).toBe('done');
  });
});
