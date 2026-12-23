jest.mock('@/src/shared/db/client', () => require('../mockClient'));

import {
  getContactActionSignals,
  recordAction,
} from '@/src/shared/db/repositories/userActions';
import { upsertThreads } from '@/src/shared/db/repositories/threads/upsert';
import { clearAllData, closeTestDb } from '../mockClient';

const now = new Date().toISOString();

beforeEach(() => {
  clearAllData();
  upsertThreads([
    {
      id: 'acc_t1',
      account_id: 'acc',
      provider_thread_id: 't1',
      subject: 'Hi',
      snippet: '',
      participants: [{ email: 'Ola@Example.com', name: 'Ola' }],
      last_message_at: now,
      message_count: 1,
      is_read: false,
      is_starred: false,
      is_archived: false,
      is_trashed: false,
      label_ids: ['INBOX'],
      created_at: now,
      updated_at: now,
    },
  ]);
});
afterAll(() => closeTestDb());

describe('recordAction', () => {
  it('counts an opened thread for its sender', () => {
    recordAction('acc', 'acc_t1', 'view');

    expect(getContactActionSignals('acc').get('ola@example.com')).toMatchObject(
      { viewCount: 1 },
    );
  });

  it('warns when the thread is unknown instead of failing silently', () => {
    const warn = jest.spyOn(console, 'warn').mockImplementation(() => {});

    recordAction('acc', 't1', 'view');

    expect(getContactActionSignals('acc').size).toBe(0);
    expect(warn).toHaveBeenCalledWith(expect.stringContaining('t1'));
  });
});
