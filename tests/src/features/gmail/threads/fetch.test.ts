import {
  batchGetThreads,
  listThreads,
} from '@/src/features/gmail/threads/fetch';
import { apiRequestRaw, gmailRequest } from '@/src/features/gmail/services/api';
import {
  countExistingThreads,
  deleteThread,
  filterNewProviderThreadIds,
  upsertThreads,
} from '@/src/shared/db/repositories/threads';

jest.mock('@/src/features/gmail/services/api', () => ({
  apiRequestRaw: jest.fn(),
  gmailRequest: jest.fn(),
}));
jest.mock('@/src/shared/db/repositories/threads', () => ({
  upsertThreads: jest.fn(),
  deleteThread: jest.fn(),
  countExistingThreads: jest.fn(),
  filterNewProviderThreadIds: jest.fn(),
  filterStaleProviderThreadIds: jest.fn(() => []),
}));
jest.mock('@/src/features/gmail/threads/transform', () => ({
  mapGmailThreadToEmailThread: (_: string, thread: { id: string }) => thread,
}));
jest.mock('@/src/shared/services/rateLimiter', () => ({
  delay: jest.fn(() => Promise.resolve()),
}));

const request = apiRequestRaw as jest.Mock;

const requestedIds = (call: number): string[] =>
  [
    ...(request.mock.calls[call][1].body as string).matchAll(
      /Content-ID: <(.+?)>/g,
    ),
  ].map((match) => match[1]!);

/** Answers every batch request using a status chosen per thread and attempt. */
function respondWith(statusFor: (id: string, call: number) => number) {
  let call = 0;
  request.mockImplementation(async () => {
    const parts = requestedIds(call).map((id) => {
      const status = statusFor(id, call);
      const body = status === 200 ? `{"id":"${id}"}` : '{"error":{}}';
      return `--b\r\nContent-ID: <response-${id}>\r\n\r\nHTTP/1.1 ${status} X\r\n\r\n${body}\r\n`;
    });
    call++;
    return {
      text: async () => `${parts.join('')}--b--`,
      headers: new Map([['content-type', 'multipart/mixed; boundary=b']]),
    };
  });
}

describe('batchGetThreads', () => {
  // Every other test relies on this too: the mock reports all threads as fresh.
  it('fetches a changed thread even if it was synced moments ago', async () => {
    respondWith(() => 200);

    const { threads } = await batchGetThreads('acc', ['fresh']);

    expect(threads.map((t) => t.id)).toEqual(['fresh']);
  });

  beforeEach(() => {
    jest.clearAllMocks();
    jest.spyOn(console, 'warn').mockImplementation(() => {});
  });

  it.each([429, 403, 500, 503])(
    'retries a thread after a temporary %i instead of deleting it',
    async (status) => {
      respondWith((id, call) => (id === 'busy' && call === 0 ? status : 200));

      const { threads } = await batchGetThreads('acc', ['ok', 'busy']);

      expect(threads.map((t) => t.id)).toEqual(['ok', 'busy']);
      expect(requestedIds(1)).toEqual(['busy']);
      expect(deleteThread).not.toHaveBeenCalled();
    },
  );

  it('keeps the local copy when the limit does not clear', async () => {
    respondWith((id) => (id === 'busy' ? 429 : 200));

    const { threads, unresolvedIds } = await batchGetThreads('acc', [
      'ok',
      'busy',
    ]);

    expect(threads.map((t) => t.id)).toEqual(['ok']);
    expect(unresolvedIds).toEqual(['busy']);
    expect(deleteThread).not.toHaveBeenCalled();
    expect(request.mock.calls.length).toBeLessThanOrEqual(5);
  });

  it('deletes a thread that no longer exists in Gmail', async () => {
    respondWith((id) => (id === 'gone' ? 404 : 200));

    await batchGetThreads('acc', ['ok', 'gone']);

    expect(deleteThread).toHaveBeenCalledTimes(1);
    expect(deleteThread).toHaveBeenCalledWith('acc_gone');
    expect(request).toHaveBeenCalledTimes(1);
  });

  it('splits large requests and saves each batch', async () => {
    respondWith(() => 200);
    const ids = Array.from({ length: 60 }, (_, i) => `t${i}`);

    const { threads } = await batchGetThreads('acc', ids);

    expect(threads).toHaveLength(60);
    expect(requestedIds(0)).toHaveLength(25);
    expect(upsertThreads).toHaveBeenCalledTimes(3);
  });
});

describe('listThreads', () => {
  beforeEach(() => {
    jest.clearAllMocks();
    respondWith(() => 200);
    (gmailRequest as jest.Mock).mockResolvedValue({
      threads: [{ id: 'known' }, { id: 'new' }],
    });
    (countExistingThreads as jest.Mock).mockReturnValue(1);
    (filterNewProviderThreadIds as jest.Mock).mockReturnValue(['new']);
  });

  it('fetches only threads missing locally', async () => {
    const { threads } = await listThreads('acc');

    expect(threads.map((t) => t.id)).toEqual(['new']);
  });

  it('also refreshes known threads on request', async () => {
    const { threads } = await listThreads('acc', ['INBOX'], {
      refreshKnown: true,
    });

    expect(threads.map((t) => t.id)).toEqual(['known', 'new']);
  });
});
