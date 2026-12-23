import {
  applyOrder,
  orderOnRequest,
  rankWithAi,
} from '@/src/features/search/services/aiRanking';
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

  it('lets the AI see Gmail results even with many local ones', async () => {
    rerank.mockResolvedValue(new Map());
    const local = Array.from({ length: 20 }, (_, i) =>
      result(`l${i}`, -20 + i),
    );
    const remote = Array.from({ length: 8 }, (_, i) => result(`g${i}`, 0));

    await rankWithAi('test', [...local, ...remote], jest.fn());

    const candidates = ids(rerank.mock.calls.pop()[1]);
    expect(candidates).toHaveLength(15);
    expect(candidates.filter((id) => id.startsWith('g'))).toHaveLength(5);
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

describe('applyOrder', () => {
  it('orders current results, so a thread read meanwhile looks read', () => {
    const current = [result('a', -2), result('b', -1)];

    const ordered = applyOrder(current, ['b', 'a']);

    expect(ids(ordered)).toEqual(['b', 'a']);
    expect(ordered[1]).toBe(current[0]);
  });

  it('leaves results alone until an order is known', () => {
    const current = [result('a', -2), result('b', -1)];

    expect(applyOrder(current, undefined)).toBe(current);
  });
});

describe('orderOnRequest', () => {
  const current = [result('a', -2), result('b', -1)];
  const order = ['b', 'a'];

  it('keeps results in place when a better order arrives', () => {
    const view = orderOnRequest(current, order, undefined);

    expect(view.results).toBe(current);
    expect(view.canSort).toBe(true);
  });

  it('sorts once the user asks', () => {
    const view = orderOnRequest(current, order, order);

    expect(ids(view.results)).toEqual(['b', 'a']);
    expect(view.canSort).toBe(false);
  });

  it('keeps the chosen order and adds later results at the end', () => {
    const view = orderOnRequest(
      [result('new', -3), ...current],
      undefined,
      order,
    );

    expect(ids(view.results)).toEqual(['b', 'a', 'new']);
    expect(view.canSort).toBe(false);
  });

  it('offers a newer order without applying it', () => {
    const view = orderOnRequest(current, ['a', 'b'], order);

    expect(ids(view.results)).toEqual(['b', 'a']);
    expect(view.canSort).toBe(true);
  });

  it('offers nothing without an order or when it changes nothing', () => {
    expect(orderOnRequest(current, undefined, undefined).canSort).toBe(false);
    expect(orderOnRequest(current, ['a', 'b'], undefined).canSort).toBe(false);
  });
});
