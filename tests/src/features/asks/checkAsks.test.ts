const mockGenerate = jest.fn();
const mockOnProblem = jest.fn();
jest.mock('@/src/shared/db/client', () =>
  require('../../shared/db/mockClient'),
);
jest.mock('@/src/features/ai', () => ({
  getProvider: () => ({ name: 'cloud', generate: mockGenerate }),
  getActiveProviderName: () => 'cloud',
  releaseLocalProvider: jest.fn(),
}));

jest.mock('@/src/shared/services/rateLimiter', () => ({
  delay: jest.fn(() => Promise.resolve()),
}));

import { AIProviderError } from '@/src/shared/services/errors';
import { delay } from '@/src/shared/services/rateLimiter';
import { ASK_VERSION } from '@/src/features/asks/services/askPrompt';
import { checkAsks } from '@/src/features/asks/services/checkAsks';
import {
  getAskRecords,
  saveAskRecord,
} from '@/src/shared/db/repositories/askRecords';
import type { EmailThread } from '@/src/shared/types';
import { clearAllData, closeTestDb } from '../../shared/db/mockClient';

const SENT = '2026-12-26T10:00:00.000Z';

const makeThreads = (count: number) =>
  Array.from(
    { length: count },
    (_, index) =>
      ({
        id: `t${index}`,
        subject: 'Hello',
        snippet: 'World',
        participants: [{ email: 'ola@example.com', name: 'Ola' }],
        last_message_at: SENT,
      }) as EmailThread,
  );

const answer = (count: number) =>
  JSON.stringify(
    Array.from({ length: count }, (_, i) => ({ id: i + 1, status: 'info' })),
  );

const run = (threads: EmailThread[], controller = new AbortController()) => {
  const onBatch = jest.fn();
  mockOnProblem.mockClear();
  return checkAsks(threads, 'Jan <jan@example.com>', {
    signal: controller.signal,
    onBatch,
    onProblem: mockOnProblem,
  }).then(() => onBatch);
};

const savedIds = (threads: EmailThread[]) => [
  ...getAskRecords(threads.map(({ id }) => id)).keys(),
];

beforeEach(() => {
  clearAllData();
  mockGenerate.mockReset();
  jest.mocked(delay).mockClear();
});
afterAll(() => closeTestDb());

describe('checkAsks', () => {
  it('saves the verdicts batch by batch', async () => {
    const threads = makeThreads(12);
    mockGenerate
      .mockResolvedValueOnce(answer(10))
      .mockResolvedValueOnce(answer(2));

    const onBatch = await run(threads);

    expect(onBatch).toHaveBeenCalledTimes(2);
    expect(savedIds(threads)).toHaveLength(12);
    expect(mockGenerate.mock.calls[0][2]).toBe('asks');
  });

  it('asks again about mail the AI skipped', async () => {
    const threads = makeThreads(2);
    mockGenerate.mockResolvedValue(answer(1));

    await run(threads);

    expect(mockGenerate).toHaveBeenCalledTimes(2);
    expect(savedIds(threads)).toHaveLength(2);
  });

  it('waits and tries the same batch again when the service is busy', async () => {
    const threads = makeThreads(10);
    mockGenerate
      .mockRejectedValueOnce(new AIProviderError('API_ERROR', 'Rate limit'))
      .mockRejectedValueOnce(new AIProviderError('API_ERROR', 'Rate limit'))
      .mockResolvedValueOnce(answer(10));

    await run(threads);

    expect(jest.mocked(delay).mock.calls).toEqual([[5000], [15000]]);
    expect(mockOnProblem).toHaveBeenCalledWith('Rate limit');
    expect(savedIds(threads)).toHaveLength(10);
  });

  it('gives up with the reason when the service stays down', async () => {
    const threads = makeThreads(60);
    mockGenerate.mockRejectedValue(
      new AIProviderError('API_ERROR', 'Rate limit'),
    );

    await expect(run(threads)).rejects.toThrow('Rate limit');
    expect(mockGenerate).toHaveBeenCalledTimes(4);
    expect(savedIds(threads)).toEqual([]);
  });

  it('finds the one mail the service refuses and leaves it to the user', async () => {
    const threads = makeThreads(4);
    threads[2]!.subject = 'Refused';
    mockGenerate.mockImplementation(async (messages) => {
      const { content } = messages[1];
      if (content.includes('Refused')) {
        throw new AIProviderError('REJECTED', 'Unsafe content');
      }
      return answer(content.match(/^Mail /gm).length);
    });

    await run(threads);

    const records = getAskRecords(threads.map(({ id }) => id));
    expect(threads.map(({ id }) => records.get(id)?.verdict.status)).toEqual([
      'info',
      'info',
      'unsure',
      'info',
    ]);
  });

  it('does not blame every mail when the service refuses all', async () => {
    const threads = makeThreads(40);
    mockGenerate.mockResolvedValue('Sorry, I cannot help.');

    await expect(run(threads)).rejects.toThrow('could not be read');
    expect(savedIds(threads)).toHaveLength(3);
  });

  it('stops when the view closes', async () => {
    const controller = new AbortController();
    mockGenerate.mockImplementationOnce(async () => {
      controller.abort();
      return answer(10);
    });

    await run(makeThreads(30), controller);

    expect(mockGenerate).toHaveBeenCalledTimes(1);
  });

  it('forgets "done" after a new message, but keeps added mail', async () => {
    const threads = makeThreads(2);
    const old = { verdict: { status: 'info' as const }, lastMessageAt: 'old' };
    saveAskRecord('t0', { ...old, choice: 'done' });
    saveAskRecord('t1', { ...old, choice: 'added' });
    mockGenerate.mockResolvedValueOnce(answer(2));

    await run(threads);

    const records = getAskRecords(['t0', 't1']);
    expect(records.get('t0')).toEqual({
      ...old,
      lastMessageAt: SENT,
      version: ASK_VERSION,
    });
    expect(records.get('t1')?.choice).toBe('added');
  });
});
