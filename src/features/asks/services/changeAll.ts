import { chunk } from '@/src/shared/services/chunk';
import { delay } from '@/src/shared/services/rateLimiter';

const PARALLEL = 10;
/** Gmail allows one user about 25 changed threads a second. */
const PACE_MS = 400;

interface ChangeAllOptions {
  onProgress?: (done: number) => void;
  isStopped?: () => boolean;
}

/**
 * Change many threads without going over the limit of Gmail. Returns whether
 * each one worked; threads after a stop are missing.
 */
export async function changeAll(
  ids: string[],
  change: (id: string) => Promise<boolean>,
  { onProgress, isStopped }: ChangeAllOptions = {},
): Promise<boolean[]> {
  const results: boolean[] = [];
  const batches = chunk(ids, PARALLEL);
  for (const [index, batch] of batches.entries()) {
    if (isStopped?.()) break;
    const isLast = index === batches.length - 1;
    const [changed] = await Promise.all([
      Promise.all(batch.map(change)),
      isLast ? undefined : delay(PACE_MS),
    ]);
    results.push(...changed);
    onProgress?.(results.length);
  }
  return results;
}
