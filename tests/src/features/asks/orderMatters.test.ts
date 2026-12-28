jest.mock('@/src/shared/db/client', () =>
  require('../../shared/db/mockClient'),
);
const mockGenerate = jest.fn();
jest.mock('@/src/features/ai', () => ({
  getProvider: () => ({ generate: mockGenerate }),
}));

import type { AskItem } from '@/src/features/asks/services/askSections';
import type { EmailThread } from '@/src/shared/types';
import {
  getOrderSignature,
  orderMatters,
} from '@/src/features/asks/services/orderMatters';
import { getMatterOrder } from '@/src/shared/db/repositories/askRecords';
import { clearAllData, closeTestDb } from '../../shared/db/mockClient';

const now = new Date(2026, 11, 28, 9, 0);
const tomorrow = new Date(2026, 11, 29, 9, 0);

const item = (id: string, sentAt = '2026-12-27T10:00:00.000Z') =>
  ({
    thread: {
      id,
      subject: id,
      snippet: '',
      participants: [],
      last_message_at: sentAt,
    },
    ask: { request: id, quote: id, kind: 'deadline', date: null, time: null },
  }) as unknown as AskItem;

const order = (items: AskItem[], date = now, proofs: EmailThread[] = []) =>
  orderMatters('acc', items, proofs, date, new AbortController().signal);

beforeEach(() => {
  clearAllData();
  mockGenerate.mockReset();
  mockGenerate.mockResolvedValue('[{"ids":[2],"title":"B"},{"ids":[1]}]');
});
afterAll(() => closeTestDb());

describe('orderMatters', () => {
  it('saves the order and does not ask again for the same mail', async () => {
    const first = await order([item('a'), item('b')]);
    expect(first.matters.map((m) => m.threadIds)).toEqual([['b'], ['a']]);
    expect(getMatterOrder('acc')).toEqual(first);

    // One was done meanwhile
    expect(await order([item('b')])).toEqual(first);
    expect(mockGenerate).toHaveBeenCalledTimes(1);
  });

  it('asks again when a receipt arrives', async () => {
    const receipt = item('receipt', '2026-12-28T08:00:00.000Z').thread;
    await order([item('a')]);
    await order([item('a')], now, [receipt]);
    await order([item('a')], now, [receipt]);
    expect(mockGenerate).toHaveBeenCalledTimes(2);
  });

  it('asks again for new mail, a new message and a new day', async () => {
    await order([item('a')]);
    await order([item('a'), item('b')]);
    await order([item('a', '2026-12-28T07:00:00.000Z'), item('b')]);
    expect(mockGenerate).toHaveBeenCalledTimes(3);

    await order([item('b')], tomorrow);
    expect(mockGenerate).toHaveBeenCalledTimes(4);
  });

  it('keeps the last order when the answer cannot be read', async () => {
    const first = await order([item('a'), item('b')]);
    mockGenerate.mockResolvedValue('Sorry');

    await expect(order([item('c')])).rejects.toThrow('could not be read');
    expect(getMatterOrder('acc')).toEqual(first);
  });
});

describe('getOrderSignature', () => {
  it('does not depend on the order of the asks', () => {
    expect(getOrderSignature([item('a'), item('b')], [], now)).toBe(
      getOrderSignature([item('b'), item('a')], [], now),
    );
    expect(getOrderSignature([item('a')], [], now)).not.toBe(
      getOrderSignature([item('a')], [], tomorrow),
    );
  });
});
