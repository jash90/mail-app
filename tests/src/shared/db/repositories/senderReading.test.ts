jest.mock('@/src/shared/db/client', () => require('../mockClient'));

import { getSenderReading } from '@/src/shared/db/repositories/stats/senderReading';
import { upsertThreads } from '@/src/shared/db/repositories/threads';
import { recordAction } from '@/src/shared/db/repositories/userActions';
import type { EmailThread } from '@/src/shared/types';
import { clearAllData, closeTestDb } from '../mockClient';

const daysAgo = (days: number) =>
  new Date(Date.now() - days * 86_400_000).toISOString();

const thread = (
  id: string,
  sender: string,
  is_read: boolean,
  date = daysAgo(1),
  account = 'acc',
) =>
  ({
    id: `${account}_${id}`,
    account_id: account,
    provider_thread_id: id,
    subject: '',
    snippet: '',
    participants: [
      { email: sender, name: null },
      { email: 'me@x.pl', name: null },
    ],
    last_message_at: date,
    message_count: 1,
    is_read,
    is_starred: false,
    is_archived: false,
    is_trashed: false,
    label_ids: [],
    created_at: date,
    updated_at: date,
  }) as EmailThread;

beforeEach(() => clearAllData());
afterAll(() => closeTestDb());

describe('getSenderReading', () => {
  it('counts read and received threads per sender', () => {
    upsertThreads([
      thread('1', 'Ola@x.pl', true),
      thread('2', 'ola@x.pl', true),
      thread('3', 'ola@x.pl', false),
      thread('4', 'shop@x.pl', false),
    ]);

    const reading = getSenderReading('acc', 'Me@x.pl');

    expect(reading.get('ola@x.pl')).toEqual({ read: 2, total: 3, views: 0 });
    expect(reading.get('shop@x.pl')).toEqual({ read: 0, total: 1, views: 0 });
    expect(reading.has('me@x.pl')).toBe(false);
  });

  it('leaves out threads the user started', () => {
    upsertThreads([
      thread('1', 'me@x.pl', true),
      thread('2', 'ola@x.pl', true),
    ]);

    expect([...getSenderReading('acc', 'Me@x.pl').keys()]).toEqual([
      'ola@x.pl',
    ]);
  });

  it('adds threads opened in the app', () => {
    upsertThreads([thread('1', 'ola@x.pl', true)]);
    recordAction('acc', 'acc_1', 'view');
    recordAction('acc', 'acc_1', 'view');
    recordAction('acc', 'acc_1', 'archive');

    expect(getSenderReading('acc', 'Me@x.pl').get('ola@x.pl')?.views).toBe(2);
  });

  it('ignores old mail and other accounts', () => {
    upsertThreads([
      thread('1', 'ola@x.pl', true, daysAgo(400)),
      thread('2', 'ola@x.pl', false),
      thread('3', 'ola@x.pl', true, daysAgo(1), 'other'),
    ]);

    expect(getSenderReading('acc', 'Me@x.pl').get('ola@x.pl')).toEqual({
      read: 0,
      total: 1,
      views: 0,
    });
  });
});
