jest.mock('@/src/shared/services/rateLimiter', () => ({
  delay: jest.fn(() => Promise.resolve()),
}));

import { changeAll } from '@/src/features/asks/services/changeAll';
import { delay } from '@/src/shared/services/rateLimiter';

const IDS = Array.from({ length: 25 }, (_, index) => `t${index}`);

beforeEach(() => jest.mocked(delay).mockClear());

describe('changeAll', () => {
  it('changes ten at a time, pauses between them and counts', async () => {
    let running = 0;
    let most = 0;
    const progress: number[] = [];
    const results = await changeAll(
      IDS,
      async (id) => {
        most = Math.max(most, ++running);
        await Promise.resolve();
        running--;
        return id !== 't3';
      },
      { onProgress: (done) => progress.push(done) },
    );

    expect(most).toBe(10);
    expect(progress).toEqual([10, 20, 25]);
    expect(delay).toHaveBeenCalledTimes(2);
    expect(results.filter((isDone) => !isDone)).toHaveLength(1);
    expect(results).toHaveLength(25);
  });

  it('leaves the rest alone after a stop', async () => {
    let isStopped = false;
    const change = jest.fn(async () => true);
    const results = await changeAll(IDS, change, {
      onProgress: () => (isStopped = true),
      isStopped: () => isStopped,
    });

    expect(results).toHaveLength(10);
    expect(change).toHaveBeenCalledTimes(10);
  });
});
