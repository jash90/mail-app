import type { EmailThread } from '@/src/shared/types';
import type { TileSize } from './tileSize';

/**
 * - `full`: one tile across the row
 * - `pair`: two tiles of equal width
 * - `split`: a medium tile next to two small ones stacked on top of each other
 */
export interface TileRow {
  key: string;
  kind: 'full' | 'pair' | 'split';
  threads: EmailThread[];
}

/** How many threads may overtake a tile that waits for a partner. */
const MAX_OVERTAKEN = 3;

const isHalf = (size: TileSize) => size === 'medium' || size === 'small';

const toRow = (kind: TileRow['kind'], threads: EmailThread[]): TileRow => ({
  key: threads.map((t) => t.id).join('|'),
  kind,
  threads,
});

const dayOf = (thread: EmailThread) =>
  new Date(thread.last_message_at).toDateString();

function packDay(
  threads: EmailThread[],
  sizeOf: (thread: EmailThread) => TileSize,
  isComplete: boolean,
): TileRow[] {
  const rows: TileRow[] = [];
  let waiting: EmailThread[] = [];
  let overtaken = 0;

  const sizes = () => waiting.map(sizeOf);
  const flush = () => {
    if (waiting.length === 1) rows.push(toRow('full', waiting));
    if (waiting.length === 2) rows.push(toRow('pair', waiting));
    waiting = [];
    overtaken = 0;
  };

  for (const thread of threads) {
    if (!isHalf(sizeOf(thread))) {
      if (waiting.length > 0 && overtaken === MAX_OVERTAKEN) flush();
      rows.push(toRow('full', [thread]));
      if (waiting.length > 0) overtaken++;
      continue;
    }

    waiting.push(thread);
    const [first, second, third] = sizes();
    if (third) {
      // A medium and a small are waiting; this one completes or breaks the row
      const smalls = waiting.filter((t) => sizeOf(t) === 'small');
      if (smalls.length === 2) {
        const medium = waiting.find((t) => sizeOf(t) === 'medium')!;
        rows.push(toRow('split', [medium, ...smalls]));
        waiting = [];
      } else {
        const small = smalls[0]!;
        rows.push(
          toRow(
            'pair',
            waiting.filter((t) => t !== small),
          ),
        );
        waiting = [small];
      }
      overtaken = 0;
    } else if (second && first === second) {
      flush();
    }
  }

  if (isComplete) flush();
  return rows;
}

/**
 * Arrange threads into rows without gaps, roughly in order of time. Each day is
 * arranged on its own, so new mail moves only today's tiles. Tiles that still
 * wait for a partner at the end of an unfinished list appear with the next page.
 */
export function packTiles(
  threads: EmailThread[],
  sizeOf: (thread: EmailThread) => TileSize,
  { isComplete }: { isComplete: boolean },
): TileRow[] {
  const days: EmailThread[][] = [];
  for (const thread of threads) {
    const current = days[days.length - 1];
    if (current && dayOf(current[0]!) === dayOf(thread)) current.push(thread);
    else days.push([thread]);
  }
  return days.flatMap((day, i) =>
    packDay(day, sizeOf, isComplete || i < days.length - 1),
  );
}
