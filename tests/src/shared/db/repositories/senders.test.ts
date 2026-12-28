jest.mock('@/src/shared/db/client', () => require('../mockClient'));

import {
  getSenderGroups,
  getThreadsFromSender,
  upsertThreads,
} from '@/src/shared/db/repositories/threads';
import type { EmailParticipant, EmailThread } from '@/src/shared/types';
import { clearAllData, closeTestDb } from '../mockClient';

const INBOX = { labelIds: ['INBOX'], userEmail: 'Me@x.pl' };

const thread = (
  id: string,
  senders: (string | EmailParticipant)[],
  overrides: Partial<EmailThread> = {},
): EmailThread => {
  const account = overrides.account_id ?? 'acc';
  return {
    id: `${account}_${id}`,
    account_id: account,
    provider_thread_id: id,
    subject: '',
    snippet: '',
    participants: senders.map((sender) =>
      typeof sender === 'string' ? { email: sender, name: null } : sender,
    ),
    last_message_at: `2026-12-${id.padStart(2, '0')}T00:00:00.000Z`,
    message_count: 1,
    is_read: true,
    is_starred: false,
    is_archived: false,
    is_trashed: false,
    label_ids: ['INBOX'],
    created_at: '2026-12-01T00:00:00.000Z',
    updated_at: '2026-12-01T00:00:00.000Z',
    ...overrides,
  };
};

const emails = (options = INBOX) =>
  getSenderGroups('acc', options).map(({ email }) => email);

const idsFrom = (email: string, limit = 50) =>
  getThreadsFromSender('acc', email, { ...INBOX, limit }).map(
    (t) => t.provider_thread_id,
  );

beforeEach(() => clearAllData());
afterAll(() => closeTestDb());

describe('getSenderGroups', () => {
  it('groups by address in any letter case, the most recent sender first', () => {
    upsertThreads([
      thread('1', ['Ola@x.pl']),
      thread('2', ['shop@x.pl'], { is_read: false }),
      thread('3', ['ola@x.pl'], { is_read: false }),
      thread('4', ['ola@X.PL']),
    ]);

    expect(getSenderGroups('acc', INBOX)).toEqual([
      {
        email: 'ola@x.pl',
        name: null,
        threadCount: 3,
        unreadCount: 1,
        lastMessageAt: '2026-12-04T00:00:00.000Z',
      },
      {
        email: 'shop@x.pl',
        name: null,
        threadCount: 1,
        unreadCount: 1,
        lastMessageAt: '2026-12-02T00:00:00.000Z',
      },
    ]);
  });

  it('uses the name only when all mail from the address shares it', () => {
    upsertThreads([
      thread('1', [{ email: 'ola@x.pl', name: 'Ola' }]),
      thread('2', [{ email: 'ola@x.pl', name: 'Ola' }]),
      thread('3', [{ email: 'bot@git.com', name: 'Jan' }]),
      thread('4', [{ email: 'bot@git.com', name: 'Ewa' }]),
    ]);

    const names = getSenderGroups('acc', INBOX).map((g) => [g.email, g.name]);
    expect(names).toEqual([
      ['bot@git.com', null],
      ['ola@x.pl', 'Ola'],
    ]);
  });

  it('puts a thread the user started under the person who replied', () => {
    upsertThreads([
      thread('1', ['me@x.pl', 'ola@x.pl', 'jan@x.pl']),
      thread('2', ['me@x.pl']),
    ]);

    expect(emails()).toEqual(['me@x.pl', 'ola@x.pl']);
  });

  it('keeps mail without a sender', () => {
    upsertThreads([thread('1', [])]);

    expect(emails()).toEqual(['']);
    expect(idsFrom('')).toEqual(['1']);
  });

  it('counts only what the folder shows', () => {
    upsertThreads([
      thread('1', ['ola@x.pl']),
      thread('2', ['archived@x.pl'], { is_archived: true }),
      thread('3', ['trashed@x.pl'], {
        is_trashed: true,
        label_ids: ['INBOX', 'TRASH'],
      }),
      thread('4', ['work@x.pl'], { label_ids: ['WORK'] }),
      thread('5', ['other@x.pl'], { account_id: 'other' }),
    ]);

    expect(emails()).toEqual(['ola@x.pl']);
    expect(emails({ ...INBOX, labelIds: ['TRASH'] })).toEqual(['trashed@x.pl']);
    expect(emails({ ...INBOX, labelIds: ['INBOX', 'WORK'] })).toEqual([
      'work@x.pl',
      'ola@x.pl',
    ]);
  });
});

describe('getThreadsFromSender', () => {
  it('returns the threads counted in the group, newest first', () => {
    upsertThreads([
      thread('1', ['ola@x.pl']),
      thread('2', ['shop@x.pl', 'ola@x.pl']),
      thread('3', ['me@x.pl', 'ola@x.pl']),
      thread('4', ['ola@x.pl'], { is_archived: true }),
    ]);

    expect(idsFrom('ola@x.pl')).toEqual(['3', '1']);
    expect(idsFrom('ola@x.pl', 1)).toEqual(['3']);
  });
});
