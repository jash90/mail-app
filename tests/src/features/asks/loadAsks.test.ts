jest.mock('@/src/shared/db/client', () =>
  require('../../shared/db/mockClient'),
);

import { loadAsks } from '@/src/features/asks/services/loadAsks';
import { saveAskRecord } from '@/src/shared/db/repositories/askRecords';
import { upsertThreads } from '@/src/shared/db/repositories/threads';
import type { EmailThread } from '@/src/shared/types';
import type { AskRecord, AskVerdict } from '@/src/shared/types/asks';
import { clearAllData, closeTestDb } from '../../shared/db/mockClient';

const now = new Date('2026-12-28T12:00:00.000Z');
const RECENT = '2026-12-27T10:00:00.000Z';
const OLD = '2026-10-01T10:00:00.000Z';

const ask: AskVerdict = {
  status: 'ask',
  ask: {
    request: 'Pay the bill',
    quote: 'Please pay',
    kind: 'deadline',
    date: '2027-01-04',
    time: null,
  },
};

const save = (
  id: string,
  sentAt: string,
  record: Partial<AskRecord> | null,
  overrides: Partial<EmailThread> = {},
) => {
  upsertThreads([
    {
      id,
      account_id: 'acc',
      provider_thread_id: id,
      subject: id,
      snippet: '',
      participants: [{ email: 'shop@x.pl', name: null }],
      last_message_at: sentAt,
      message_count: 1,
      is_read: true,
      is_starred: false,
      is_archived: false,
      is_trashed: false,
      label_ids: ['INBOX'],
      created_at: sentAt,
      updated_at: sentAt,
      ...overrides,
    },
  ]);
  if (record) {
    saveAskRecord(id, { verdict: ask, lastMessageAt: sentAt, ...record });
  }
};

const load = () => loadAsks('acc', now);
const loadedIds = () => load().threads.map(({ id }) => id);

beforeEach(() => clearAllData());
afterAll(() => closeTestDb());

describe('loadAsks', () => {
  it('keeps an open task however old its mail is', () => {
    save('recent', RECENT, null);
    save('old-ask', OLD, {});
    save('old-added', OLD, { verdict: { status: 'info' }, choice: 'added' });
    expect(loadedIds().sort()).toEqual(['old-added', 'old-ask', 'recent']);
    expect(load().records.get('old-ask')?.verdict).toEqual(ask);
  });

  it('leaves out old mail without an open task', () => {
    save('unread-by-ai', OLD, null);
    save('info', OLD, { verdict: { status: 'info' } });
    save('done', OLD, { choice: 'done' });
    save('dismissed', OLD, { choice: 'dismissed' });
    expect(loadedIds()).toEqual([]);
  });

  it('leaves out tasks of mail that left the inbox or another account', () => {
    save('trashed', OLD, {}, { is_trashed: true });
    save('archived', OLD, {}, { is_archived: true });
    save('label', OLD, {}, { label_ids: ['Label_1'] });
    save('other', OLD, {}, { account_id: 'other' });
    expect(loadedIds()).toEqual([]);
  });

  it('lists a recent task once', () => {
    save('recent', RECENT, {});
    expect(loadedIds()).toEqual(['recent']);
  });
});
