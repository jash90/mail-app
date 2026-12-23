import { rankWithAi } from '@/src/features/search/services/aiRanking';
import { rerankCandidates } from '@/src/features/search/services/reranker';
import type { SearchResult } from '@/src/features/search';

jest.mock('@/src/features/search/services/reranker', () => ({
  rerankCandidates: jest.fn(),
}));

const rerank = rerankCandidates as jest.Mock;
const result = (id: string, ftsScore: number, email = 'a@b.pl') =>
  ({
    thread: { id, participants: [{ email, name: null }] },
    ftsScore,
    finalScore: 0,
  }) as unknown as SearchResult;
const ids = (results: SearchResult[]) => results.map((r) => r.thread.id);

describe('rankWithAi', () => {
  it('puts the results the AI finds most relevant first', async () => {
    rerank.mockResolvedValue(
      new Map([
        ['t1', 2],
        ['t2', 10],
      ]),
    );

    const ranked = await rankWithAi(
      'meeting',
      [result('t1', -10), result('t2', -5)],
      jest.fn(),
    );

    expect(ids(ranked)).toEqual(['t2', 't1']);
    expect(ranked[0]!.aiScore).toBe(10);
  });

  it('prefers important contacts when relevance is equal', async () => {
    rerank.mockResolvedValue(new Map());

    const ranked = await rankWithAi(
      'test',
      [result('t1', -5, 'nobody@x.pl'), result('t2', -5, 'VIP@x.pl')],
      jest.fn(),
      new Map([['vip@x.pl', 5]]),
    );

    expect(ids(ranked)).toEqual(['t2', 't1']);
  });

  it('does not punish Gmail results for having no local score', async () => {
    rerank.mockResolvedValue(
      new Map([
        ['local', 5],
        ['gmail', 9],
      ]),
    );

    const ranked = await rankWithAi(
      'test',
      [result('local', -10), result('other', -1), result('gmail', 0)],
      jest.fn(),
    );

    expect(ids(ranked)[0]).toBe('gmail');
  });
});
