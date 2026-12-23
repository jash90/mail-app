import {
  packTiles,
  type TileRow,
} from '@/src/features/gmail/services/tileLayout';
import type { TileSize } from '@/src/features/gmail/services/tileSize';
import type { EmailThread } from '@/src/shared/types';

const SIZES: Record<string, TileSize> = {
  H: 'hero',
  W: 'wide',
  C: 'compact',
  M: 'medium',
  S: 'small',
};

/** "H1 S2" becomes a hero and a small thread, newest first, on the given day. */
const day = (date: string, tiles: string) =>
  tiles.split(' ').map(
    (id, i) =>
      ({
        id: `${date}-${id}`,
        last_message_at: new Date(`${date}T20:00:00`).getTime() - i * 60_000,
      }) as unknown as EmailThread,
  );
const threads = (...days: EmailThread[][]) =>
  days.flat().map((t) => ({
    ...t,
    last_message_at: new Date(t.last_message_at).toISOString(),
  }));

const sizeOf = (thread: EmailThread) => SIZES[thread.id.split('-').pop()![0]!]!;
const show = (rows: TileRow[]) =>
  rows.map(
    (row) =>
      `${row.kind}: ${row.threads.map((t) => t.id.split('-').pop()).join(' ')}`,
  );
const pack = (list: EmailThread[], isComplete = true) =>
  packTiles(list, sizeOf, { isComplete });

describe('packTiles', () => {
  it('fills rows without gaps', () => {
    const rows = pack(
      threads(day('2026-01-02', 'S1 S2 H3 M4 S5 S6 W7 C8 M9 M10')),
    );

    expect(show(rows)).toEqual([
      'pair: S1 S2',
      'full: H3',
      'split: M4 S5 S6',
      'full: W7',
      'full: C8',
      'pair: M9 M10',
    ]);
  });

  it('stretches a tile that has no partner', () => {
    expect(show(pack(threads(day('2026-01-02', 'H1 S2'))))).toEqual([
      'full: H1',
      'full: S2',
    ]);
    expect(show(pack(threads(day('2026-01-02', 'M1 S2'))))).toEqual([
      'pair: M1 S2',
    ]);
  });

  it('shows every thread exactly once, close to its place in time', () => {
    const list = threads(
      day('2026-01-02', 'M1 H2 H3 S4 W5 S6 M7 C8 S9 H10 W11 W12 W13 S14 M15'),
    );
    const order = pack(list).flatMap((row) => row.threads.map((t) => t.id));

    expect([...order].sort()).toEqual(list.map((t) => t.id).sort());
    list.forEach((thread, i) => {
      expect(Math.abs(order.indexOf(thread.id) - i)).toBeLessThanOrEqual(4);
    });
  });

  it('rearranges only today when new mail arrives', () => {
    const yesterday = day('2026-01-01', 'S1 S2 S3 M4 S5');
    const before = pack(threads(day('2026-01-02', 'S1 S2'), yesterday));
    const after = pack(threads(day('2026-01-02', 'S0 S1 S2'), yesterday));

    const older = (rows: TileRow[]) =>
      show(rows.filter((row) => row.threads[0]!.id.startsWith('2026-01-01')));
    expect(older(after)).toEqual(older(before));
  });

  it('does not move visible rows when an older page loads', () => {
    const first = day('2026-01-02', 'H1 S2 S3 M4');
    const second = day('2026-01-02', 'H1 S2 S3 M4 S5 S6 W7');

    const before = show(pack(threads(first), false));
    const after = show(pack(threads(second)));

    expect(before).toEqual(['full: H1', 'pair: S2 S3']);
    expect(after.slice(0, before.length)).toEqual(before);
  });

  it('gives rows stable keys', () => {
    const list = threads(day('2026-01-02', 'H1 S2 S3'));

    expect(pack(list).map((row) => row.key)).toEqual(
      pack(list).map((row) => row.key),
    );
    expect(new Set(pack(list).map((row) => row.key)).size).toBe(2);
  });
});
