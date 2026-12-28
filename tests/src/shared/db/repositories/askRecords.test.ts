jest.mock('@/src/shared/db/client', () => require('../mockClient'));

import {
  getAskRecords,
  saveAskRecord,
} from '@/src/shared/db/repositories/askRecords';
import {
  clearSummaryCache,
  getSummaryCache,
  setSummaryCache,
} from '@/src/shared/db/repositories/summaryCache';
import type { AskRecord } from '@/src/shared/types/asks';
import { clearAllData, closeTestDb } from '../mockClient';

const record: AskRecord = {
  verdict: { status: 'info' },
  lastMessageAt: '2026-12-26T10:00:00.000Z',
};

beforeEach(() => clearAllData());
afterAll(() => closeTestDb());

describe('ask records', () => {
  it('returns the last saved record of each thread', () => {
    saveAskRecord('a', record);
    saveAskRecord('a', { ...record, choice: 'done' });

    expect([...getAskRecords(['a', 'b'])]).toEqual([
      ['a', { ...record, choice: 'done' }],
    ]);
  });

  it('survives clearing the summary of the same thread', () => {
    saveAskRecord('a', record);
    setSummaryCache('a', 'Summary');

    clearSummaryCache();

    expect(getSummaryCache('a')).toBeNull();
    expect(getAskRecords(['a']).size).toBe(1);
  });
});
