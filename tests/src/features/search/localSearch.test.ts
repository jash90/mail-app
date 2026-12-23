import { searchLocalMail } from '@/src/features/search/services/localSearch';

// ── Mocks ─────────────────────────────────────────────────────────────

const mockSearchFTS = jest.fn();
const mockIsFTSIndexEmpty = jest.fn();
const mockRebuildFTSIndex = jest.fn();

jest.mock('@/src/shared/db/repositories/search', () => ({
  searchFTS: (...args: unknown[]) => mockSearchFTS(...args),
  isFTSIndexEmpty: () => mockIsFTSIndexEmpty(),
  rebuildFTSIndex: (...args: unknown[]) => mockRebuildFTSIndex(...args),
}));

const mockSearchThreadsWithFilters = jest.fn();

jest.mock('@/src/shared/db/repositories/threads', () => ({
  searchThreadsWithFilters: (...args: unknown[]) =>
    mockSearchThreadsWithFilters(...args),
}));

// ── Helpers ───────────────────────────────────────────────────────────

function makeThread(id: string, email = 'user@test.com') {
  return {
    id,
    subject: `Subject ${id}`,
    snippet: `Snippet ${id}`,
    label_ids: ['INBOX'],
    participants: [{ email, name: 'User' }],
  };
}

beforeEach(() => {
  jest.clearAllMocks();
  mockIsFTSIndexEmpty.mockReturnValue(false);
});

// ── Tests ─────────────────────────────────────────────────────────────

describe('searchLocalMail', () => {
  it('rebuilds the FTS index if it is empty', () => {
    mockIsFTSIndexEmpty.mockReturnValueOnce(true);
    mockSearchFTS.mockReturnValue([]);

    searchLocalMail('acc1', { query: 'test', filters: {} });

    expect(mockRebuildFTSIndex).toHaveBeenCalledTimes(1);
  });

  it('does not rebuild an index that has entries', () => {
    mockIsFTSIndexEmpty.mockReturnValue(false);
    mockSearchFTS.mockReturnValue([]);

    searchLocalMail('acc1', { query: 'test1', filters: {} });
    searchLocalMail('acc1', { query: 'test2', filters: {} });

    expect(mockRebuildFTSIndex).not.toHaveBeenCalled();
  });

  it('returns empty array when FTS returns no results', () => {
    mockSearchFTS.mockReturnValue([]);

    const results = searchLocalMail('acc1', {
      query: 'nothing',
      filters: {},
    });

    expect(results).toEqual([]);
    expect(mockSearchThreadsWithFilters).not.toHaveBeenCalled();
  });

  it('returns empty array when filters eliminate all results', () => {
    mockSearchFTS.mockReturnValue([{ threadId: 't1', rank: -5 }]);
    mockSearchThreadsWithFilters.mockReturnValue([]);

    const results = searchLocalMail('acc1', {
      query: 'test',
      filters: { isUnread: true },
    });

    expect(results).toEqual([]);
  });

  it('passes FTS candidate limit of 50 to searchFTS', () => {
    mockSearchFTS.mockReturnValue([]);

    searchLocalMail('acc1', { query: 'test', filters: {} });

    expect(mockSearchFTS).toHaveBeenCalledWith('test', 50);
  });

  it('limits results to 20', () => {
    const ftsResults = Array.from({ length: 30 }, (_, i) => ({
      threadId: `t${i}`,
      rank: -i,
    }));
    const threads = Array.from({ length: 30 }, (_, i) => makeThread(`t${i}`));
    mockSearchFTS.mockReturnValue(ftsResults);
    mockSearchThreadsWithFilters.mockReturnValue(threads);

    const results = searchLocalMail('acc1', {
      query: 'test',
      filters: {},
    });

    expect(results.length).toBeLessThanOrEqual(20);
  });
});
