import { searchViaGmailApi } from '@/src/features/gmail/services/searchApi';
import { getLabels } from '@/src/shared/db/repositories/labels';

// ── Mocks ─────────────────────────────────────────────────────────────

const mockGmailRequest = jest.fn();

jest.mock('@/src/features/gmail/services/api', () => ({
  gmailRequest: (...args: unknown[]) => mockGmailRequest(...args),
}));

const makeThread = (id: string, over = {}) => ({
  id: `acc1_${id}`,
  provider_thread_id: id,
  subject: `Subject ${id}`,
  participants: [{ email: 'test@test.com', name: 'Test' }],
  ...over,
});

const mockBatchGetThreads = jest.fn();
jest.mock('@/src/features/gmail/threads', () => ({
  batchGetThreads: (...args: unknown[]) => mockBatchGetThreads(...args),
}));

const mockGetThreadsByProviderIds = jest.fn();
jest.mock('@/src/shared/db/repositories/threads', () => ({
  getThreadsByProviderIds: (...args: unknown[]) =>
    mockGetThreadsByProviderIds(...args),
}));

jest.mock('@/src/shared/db/repositories/labels', () => ({
  getLabels: jest.fn(),
}));

beforeEach(() => {
  jest.resetAllMocks();
  (getLabels as jest.Mock).mockReturnValue([
    { id: 'Label_1', name: 'Work' },
    { id: 'Label_2', name: 'Personal Projects' },
  ]);
  mockGetThreadsByProviderIds.mockReturnValue([]);
  mockBatchGetThreads.mockImplementation(async (_: string, ids: string[]) => ({
    threads: ids.map((id) => makeThread(id)),
    unresolvedIds: [],
  }));
});

// ── Tests ─────────────────────────────────────────────────────────────

describe('searchViaGmailApi', () => {
  it('returns empty array for short queries (< 3 chars)', async () => {
    const { results } = await searchViaGmailApi('acc1', 'ab');
    expect(results).toEqual([]);
    expect(mockGmailRequest).not.toHaveBeenCalled();
  });

  it('returns empty array for empty query', async () => {
    const { results } = await searchViaGmailApi('acc1', '');
    expect(results).toEqual([]);
  });

  it('returns results in the order Gmail ranked them', async () => {
    mockGmailRequest.mockResolvedValue({
      threads: [{ id: 't1' }, { id: 't2' }, { id: 't3' }],
    });
    mockGetThreadsByProviderIds.mockReturnValue([makeThread('t2')]);

    const { results } = await searchViaGmailApi('acc1', 'test query');

    expect(results.map((r) => r.thread.provider_thread_id)).toEqual([
      't1',
      't2',
      't3',
    ]);
  });

  it('downloads only the threads that are not saved yet', async () => {
    mockGmailRequest.mockResolvedValue({
      threads: [{ id: 'saved' }, { id: 'archived' }],
    });
    mockGetThreadsByProviderIds.mockReturnValue([makeThread('saved')]);

    await searchViaGmailApi('acc1', 'test query');

    expect(mockBatchGetThreads).toHaveBeenCalledWith('acc1', ['archived']);
    expect(mockGmailRequest).toHaveBeenCalledTimes(1);
  });

  it('returns empty array when Gmail finds nothing', async () => {
    mockGmailRequest.mockResolvedValue({});

    expect(await searchViaGmailApi('acc1', 'no match')).toEqual({
      results: [],
      isComplete: true,
    });
    expect(mockBatchGetThreads).not.toHaveBeenCalled();
  });

  it('says when some threads could not be downloaded', async () => {
    mockGmailRequest.mockResolvedValue({
      threads: [{ id: 't1' }, { id: 't2' }],
    });
    mockBatchGetThreads.mockResolvedValue({
      threads: [makeThread('t1')],
      unresolvedIds: ['t2'],
    });

    const { results, isComplete } = await searchViaGmailApi('acc1', 'test');

    expect(results).toHaveLength(1);
    expect(isComplete).toBe(false);
  });

  it('reports a failure, so the screen can say results are incomplete', async () => {
    mockGmailRequest.mockRejectedValue(new Error('network error'));

    await expect(searchViaGmailApi('acc1', 'test query')).rejects.toThrow(
      'network error',
    );
  });

  it('filters auto-replies itself, because Gmail cannot', async () => {
    mockGmailRequest.mockResolvedValue({
      threads: [{ id: 'auto' }, { id: 'human' }],
    });
    mockGetThreadsByProviderIds.mockReturnValue([
      makeThread('auto', { is_auto_reply: true }),
      makeThread('human', { is_auto_reply: false }),
    ]);

    const { results } = await searchViaGmailApi('acc1', 'test', {
      isAutoReply: true,
    });

    expect(results.map((r) => r.thread.provider_thread_id)).toEqual(['auto']);
  });

  it('applies isUnread filter to Gmail query', async () => {
    mockGmailRequest.mockResolvedValueOnce({ threads: [] });

    await searchViaGmailApi('acc1', 'test', { isUnread: true });

    const url = mockGmailRequest.mock.calls[0][0] as string;
    expect(url).toContain('is%3Aunread');
  });

  it('applies isStarred filter to Gmail query', async () => {
    mockGmailRequest.mockResolvedValueOnce({ threads: [] });

    await searchViaGmailApi('acc1', 'test', { isStarred: true });

    const url = mockGmailRequest.mock.calls[0][0] as string;
    expect(url).toContain('is%3Astarred');
  });

  it('applies timeRange filter to Gmail query', async () => {
    mockGmailRequest.mockResolvedValueOnce({ threads: [] });

    await searchViaGmailApi('acc1', 'test', { timeRange: 'week' });

    const url = mockGmailRequest.mock.calls[0][0] as string;
    expect(url).toContain('newer_than%3A7d');
  });

  it('resolves label IDs to names in Gmail query', async () => {
    mockGmailRequest.mockResolvedValueOnce({ threads: [] });

    await searchViaGmailApi('acc1', 'test', { labelIds: ['Label_1'] });

    const url = mockGmailRequest.mock.calls[0][0] as string;
    expect(url).toContain('label%3AWork');
  });

  it('wraps label names with spaces in quotes', async () => {
    mockGmailRequest.mockResolvedValueOnce({ threads: [] });

    await searchViaGmailApi('acc1', 'test', { labelIds: ['Label_2'] });

    const url = mockGmailRequest.mock.calls[0][0] as string;
    // "Personal Projects" → label:"Personal Projects"
    expect(url).toContain('label%3A%22Personal+Projects%22');
  });
});
