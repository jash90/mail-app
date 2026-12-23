import {
  performFullSync,
  performIncrementalSync,
  syncNextPage,
} from '@/src/features/gmail/services/sync';
import { gmailRequest } from '@/src/features/gmail/services/api';
import { batchGetThreads, listThreads } from '@/src/features/gmail/threads';
import { getSyncState } from '@/src/shared/db/repositories/syncState';

jest.mock('@/src/features/gmail/services/api', () => ({
  gmailRequest: jest.fn(),
}));
jest.mock('@/src/features/gmail/services/labels', () => ({
  getLabels: jest.fn(),
}));
jest.mock('@/src/features/gmail/threads', () => ({
  batchGetThreads: jest.fn(),
  listThreads: jest.fn(),
}));
jest.mock('@/src/shared/db/repositories/syncState', () => ({
  getSyncState: jest.fn(),
  upsertSyncState: jest.fn(),
}));

const request = gmailRequest as jest.Mock;
const batch = batchGetThreads as jest.Mock;
const list = listThreads as jest.Mock;

const changedThread = (threadId: string) => ({
  messagesAdded: [{ message: { id: `m-${threadId}`, threadId } }],
});

beforeEach(() => {
  jest.resetAllMocks();
});

describe('performIncrementalSync', () => {
  const state = { status: 'idle' as const, history_id: '100' };

  beforeEach(() => {
    request.mockResolvedValue({
      history: [changedThread('t1')],
      historyId: '200',
    });
  });

  it('moves the history cursor when every thread was fetched', async () => {
    batch.mockResolvedValue({ threads: [{ id: 't1' }], unresolvedIds: [] });

    const result = await performIncrementalSync('acc', state);

    expect(result.new_sync_state.history_id).toBe('200');
    expect(result.synced_threads).toBe(1);
  });

  it('reads every page of the history', async () => {
    request
      .mockResolvedValueOnce({
        history: [changedThread('t1')],
        historyId: '150',
        nextPageToken: 'more',
      })
      .mockResolvedValueOnce({
        history: [changedThread('t2')],
        historyId: '200',
      });
    batch.mockResolvedValue({ threads: [], unresolvedIds: [] });

    const result = await performIncrementalSync('acc', state);

    expect(request.mock.calls[1][0]).toContain('pageToken=more');
    expect(batch).toHaveBeenCalledTimes(1);
    expect(batch).toHaveBeenCalledWith('acc', ['t1', 't2']);
    expect(result.new_sync_state.history_id).toBe('200');
  });

  it('holds the history cursor when some threads are unavailable', async () => {
    batch.mockResolvedValue({ threads: [], unresolvedIds: ['t1'] });

    const result = await performIncrementalSync('acc', state);

    expect(result.new_sync_state.history_id).toBe('100');
  });

  it('holds the history cursor when fetching threads fails', async () => {
    batch.mockRejectedValue(new Error('offline'));

    const result = await performIncrementalSync('acc', state);

    expect(result.success).toBe(false);
    expect(result.new_sync_state.history_id).toBe('100');
  });
});

describe('performFullSync', () => {
  const page = (id: string, isComplete: boolean) => ({
    threads: [{ id }],
    nextPageToken: 'page-2',
    isComplete,
  });

  beforeEach(() => {
    request.mockResolvedValue({ historyId: '200' });
  });

  it('repeats the first page until all of its threads arrive', async () => {
    list
      .mockResolvedValueOnce(page('t1', false))
      .mockResolvedValueOnce(page('t2', true));

    const result = await performFullSync('acc');

    expect(list).toHaveBeenCalledTimes(2);
    expect(result.synced_threads).toBe(2);
    expect(result.new_sync_state).toMatchObject({
      history_id: '200',
      next_page_token: 'page-2',
    });
  });

  it('moves on when a thread stays unavailable', async () => {
    list.mockResolvedValue(page('t1', false));

    const result = await performFullSync('acc');

    expect(list).toHaveBeenCalledTimes(3);
    expect(result.new_sync_state.next_page_token).toBe('page-2');
  });
});

describe('syncNextPage', () => {
  beforeEach(() => {
    (getSyncState as jest.Mock).mockReturnValue({
      status: 'idle',
      history_id: '100',
      next_page_token: 'page-2',
    });
  });

  it('moves to the next page when the page is complete', async () => {
    list.mockResolvedValue({
      threads: [{ id: 't1' }],
      nextPageToken: 'page-3',
      isComplete: true,
    });

    const result = await syncNextPage('acc');

    expect(result.success).toBe(true);
    expect(result.new_sync_state.next_page_token).toBe('page-3');
  });

  it('repeats the page when some of its threads are unavailable', async () => {
    list.mockResolvedValue({
      threads: [{ id: 't1' }],
      nextPageToken: 'page-3',
      isComplete: false,
    });

    const result = await syncNextPage('acc');

    expect(result.success).toBe(false);
    expect(result.synced_threads).toBe(1);
    expect(result.new_sync_state.next_page_token).toBe('page-2');
  });

  it('can move past an incomplete page so one thread cannot block it', async () => {
    list.mockResolvedValue({
      threads: [],
      nextPageToken: 'page-3',
      isComplete: false,
    });

    const result = await syncNextPage('acc', { acceptPartial: true });

    expect(result.new_sync_state.next_page_token).toBe('page-3');
  });

  it('keeps the page token when the request fails', async () => {
    list.mockRejectedValue(new Error('offline'));

    const result = await syncNextPage('acc');

    expect(result.success).toBe(false);
    expect(result.new_sync_state.next_page_token).toBe('page-2');
  });
});
