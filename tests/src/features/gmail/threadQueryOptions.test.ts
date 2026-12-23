jest.mock('@/src/shared/db/client', () =>
  require('../../shared/db/mockClient'),
);
jest.mock('@/src/features/gmail/services/api', () => ({
  gmailRequest: jest.fn(),
  apiRequestRaw: jest.fn(),
}));

import { QueryClient, QueryObserver } from '@tanstack/react-query';
import { gmailRequest } from '@/src/features/gmail/services/api';
import {
  threadMessagesQueryOptions,
  threadQueryOptions,
} from '@/src/features/gmail/services/threadQueryOptions';
import {
  upsertMessages,
  upsertStatMessages,
} from '@/src/shared/db/repositories/messages';
import { searchFTS } from '@/src/shared/db/repositories/search';
import { upsertThreads } from '@/src/shared/db/repositories/threads';
import type { EmailMessage } from '@/src/shared/types';
import { clearAllData, closeTestDb } from '../../shared/db/mockClient';

const request = gmailRequest as jest.Mock;
const now = '2026-01-01T00:00:00.000Z';
const base64 = (text: string) => Buffer.from(text).toString('base64');

const savedMessage = (id: string, text: string) =>
  ({
    id: `acc_${id}`,
    account_id: 'acc',
    provider_message_id: id,
    thread_id: 'acc_t1',
    provider_thread_id: 't1',
    subject: 'Hi',
    snippet: '',
    from: { email: 'ola@example.com', name: 'Ola' },
    to: [],
    cc: [],
    bcc: [],
    reply_to: null,
    body: { text, html: '' },
    attachments: [],
    headers: { message_id: '' },
    created_at: now,
    updated_at: now,
  }) as unknown as EmailMessage;

const gmailThread = (...texts: string[]) => ({
  id: 't1',
  messages: texts.map((text, i) => ({
    id: `m${i + 1}`,
    threadId: 't1',
    snippet: '',
    internalDate: String(Date.parse(now) + i),
    payload: {
      mimeType: 'text/plain',
      headers: [{ name: 'From', value: 'ola@example.com' }],
      body: { data: base64(text), size: text.length },
    },
  })),
});

/** Every state the thread screen would render, in order. */
async function observeMessages() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  const observer = new QueryObserver(
    client,
    threadMessagesQueryOptions('acc', 't1'),
  );
  const states = [observer.getCurrentResult()];
  const unsubscribe = observer.subscribe((state) => states.push(state));
  await new Promise((resolve) => setTimeout(resolve, 20));
  unsubscribe();
  client.clear();
  const texts = states.map((s) => s.data?.map((m) => m.body.text));
  return { first: states[0]!, last: states[states.length - 1]!, texts };
}

beforeEach(() => {
  jest.resetAllMocks();
  clearAllData();
  upsertThreads([
    {
      id: 'acc_t1',
      account_id: 'acc',
      provider_thread_id: 't1',
      subject: 'Saved subject',
      snippet: '',
      participants: [],
      last_message_at: now,
      message_count: 1,
      is_read: true,
      is_starred: false,
      is_archived: false,
      is_trashed: false,
      label_ids: [],
      created_at: now,
      updated_at: now,
    },
  ]);
});
afterAll(() => closeTestDb());

describe('threadMessagesQueryOptions', () => {
  it('shows saved messages at once and then the new reply', async () => {
    upsertMessages([savedMessage('m1', 'first')]);
    request.mockResolvedValue(gmailThread('first', 'reply'));

    const { first, texts } = await observeMessages();

    expect(first.isPending).toBe(false);
    expect(texts[0]).toEqual(['first']);
    expect(texts[texts.length - 1]).toEqual(['first', 'reply']);
  });

  it('keeps saved messages when Gmail is unavailable', async () => {
    upsertMessages([savedMessage('m1', 'first')]);
    request.mockRejectedValue(new Error('offline'));

    const { last } = await observeMessages();

    expect(last.isError).toBe(true);
    expect(last.data?.map((m) => m.body.text)).toEqual(['first']);
  });

  it('forgets messages that were deleted in Gmail', async () => {
    upsertMessages([
      savedMessage('m1', 'first'),
      {
        ...savedMessage('draft', 'old draft'),
        to: [{ email: 'dropped@example.com', name: null }],
      },
    ]);
    request.mockResolvedValue(gmailThread('first'));
    await observeMessages();

    const { first } = await observeMessages(); // like after an app restart

    expect(first.data?.map((m) => m.body.text)).toEqual(['first']);
    expect(searchFTS('dropped@example.com')).toEqual([]);
  });

  it('does not show messages saved without their text', async () => {
    upsertStatMessages('acc', 'acc_t1', 't1', [
      { id: 'm1', from: 'ola@example.com', to: [], cc: [], bcc: [], date: 1 },
    ]);
    request.mockResolvedValue(gmailThread('first'));

    const { first, last } = await observeMessages();

    expect(first.isPending).toBe(true);
    expect(last.data).toHaveLength(1);
    expect(last.data![0]!.body.text).toBe('first');
  });
});

describe('threadQueryOptions', () => {
  const load = (id: string) =>
    new QueryClient().fetchQuery(threadQueryOptions('acc', id));

  it('reads a saved thread without asking Gmail', async () => {
    expect((await load('t1'))?.subject).toBe('Saved subject');
    expect(request).not.toHaveBeenCalled();
  });

  it('asks Gmail for a thread that is not saved', async () => {
    request.mockResolvedValue({ ...gmailThread('x'), id: 't2' });

    expect((await load('t2'))?.provider_thread_id).toBe('t2');
  });
});
