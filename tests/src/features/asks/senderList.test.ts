import { buildSenderList } from '@/src/features/asks/services/senderList';
import type { SenderGroup } from '@/src/shared/db/repositories/threads';
import type { EmailThread } from '@/src/shared/types';

// The whole feature needs native modules
jest.mock('@/src/features/gmail', () =>
  jest.requireActual('@/src/features/gmail/helpers'),
);

const group = (
  email: string,
  threadCount: number,
  name: string | null = null,
) => ({ email, name, threadCount }) as SenderGroup;

const from = (email: string) =>
  ({
    participants: [
      { email: 'me@example.com', name: null },
      { email, name: null },
    ],
  }) as EmailThread;

describe('buildSenderList', () => {
  it('puts the most mail first, without mail that is on its way out', () => {
    const list = buildSenderList(
      [
        group('bank@example.com', 3, 'Bank'),
        group('bot@example.com', 54),
        group('gone@example.com', 1),
        group('', 2),
      ],
      [from('Gone@example.com'), from('bot@example.com')],
      'me@example.com',
    );

    expect(list).toEqual([
      { email: 'bot@example.com', name: 'bot@example.com', total: 53 },
      { email: 'bank@example.com', name: 'Bank', total: 3 },
      { email: '', name: 'Unknown sender', total: 2 },
    ]);
  });
});
