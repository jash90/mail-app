import { mergeResults } from '@/src/features/search/services/mergeResults';
import type { SearchResult } from '@/src/features/search';

const result = (id: string, ftsScore = 0) =>
  ({ thread: { id }, ftsScore, finalScore: 0 }) as SearchResult;
const ids = (results: SearchResult[]) => results.map((r) => r.thread.id);

describe('mergeResults', () => {
  it('shows saved mail before anything arrives from Gmail', () => {
    expect(ids(mergeResults([result('a'), result('b')], undefined))).toEqual([
      'a',
      'b',
    ]);
  });

  it('adds Gmail results below without moving the ones already visible', () => {
    const merged = mergeResults(
      [result('a', -9), result('b', -3)],
      [result('archived'), result('b'), result('old')],
    );

    expect(ids(merged)).toEqual(['a', 'b', 'archived', 'old']);
    expect(merged[1]!.ftsScore).toBe(-3);
  });

  it('works when nothing is saved locally yet', () => {
    expect(ids(mergeResults([], [result('a')]))).toEqual(['a']);
    expect(mergeResults(undefined, undefined)).toEqual([]);
  });
});
