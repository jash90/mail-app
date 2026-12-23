jest.mock('@/src/shared/db/client', () =>
  require('../migratedDb').createMigratedDb(),
);

import { expoDb } from '@/src/shared/db/client';
import {
  getThreadsByProviderIds,
  getThreadsPaginated,
  upsertThreads,
} from '@/src/shared/db/repositories/threads';
import type { EmailThread } from '@/src/shared/types';

const exec = (sql: string) =>
  (expoDb as unknown as { exec: (sql: string) => void }).exec(sql);

const thread = (id: string, name: string | null, day: number): EmailThread => ({
  id: `acc_${id}`,
  account_id: 'acc',
  provider_thread_id: id,
  subject: id,
  snippet: '',
  participants: [{ email: 'Notifications@example.com', name }],
  last_message_at: `2026-01-0${day}T00:00:00.000Z`,
  message_count: 1,
  is_read: true,
  is_starred: false,
  is_archived: false,
  is_trashed: false,
  label_ids: ['INBOX'],
  created_at: '2026-01-01T00:00:00.000Z',
  updated_at: '2026-01-01T00:00:00.000Z',
});

const listedNames = () =>
  getThreadsPaginated('acc', { labelIds: ['INBOX'] }).map(
    (t) => t.participants[0]?.name,
  );

beforeEach(() => exec('DELETE FROM threads; DELETE FROM participants;'));

describe('sender names', () => {
  it('stay separate for services that send everything from one address', () => {
    upsertThreads([thread('t1', 'Reviewer', 1)]);
    upsertThreads([thread('t2', 'Builder', 2)]);

    expect(listedNames()).toEqual(['Builder', 'Reviewer']);
    expect(
      getThreadsByProviderIds('acc', ['t1'])[0]?.participants[0]?.name,
    ).toBe('Reviewer');
  });

  it('fall back to the name known for the address', () => {
    upsertThreads([thread('t1', 'Reviewer', 1), thread('t2', null, 2)]);

    expect(listedNames()).toEqual(['Reviewer', 'Reviewer']);
  });

  it('show for threads saved before names were kept per thread', () => {
    upsertThreads([thread('t1', 'Reviewer', 1)]);
    exec('UPDATE thread_participants SET name = NULL');

    expect(listedNames()).toEqual(['Reviewer']);
  });
});
