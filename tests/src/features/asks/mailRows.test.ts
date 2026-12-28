import { buildMailRows } from '@/src/features/asks/services/mailRows';
import type { EmailThread } from '@/src/shared/types';

// The whole feature needs native modules
jest.mock('@/src/features/gmail', () =>
  jest.requireActual('@/src/features/gmail/helpers'),
);

const now = new Date(2026, 11, 28, 9, 0);

const thread = (id: string, email: string, sentAt: Date) =>
  ({
    id,
    subject: id,
    participants: [
      { email: 'me@example.com', name: 'Me' },
      { email, name: null },
    ],
    last_message_at: sentAt.toISOString(),
  }) as unknown as EmailThread;

const THREADS = [
  thread('bot-1', 'bot@example.com', new Date(2026, 11, 28, 8, 5)),
  thread('ola', 'ola@example.com', new Date(2026, 11, 28, 7, 0)),
  thread('bot-ask', 'bot@example.com', new Date(2026, 11, 28, 6, 30)),
  thread('bot-2', 'bot@example.com', new Date(2026, 11, 28, 6, 0)),
  thread('bot-3', 'bot@example.com', new Date(2026, 11, 27, 23, 59)),
  thread('old', 'ola@example.com', new Date(2025, 11, 31, 12, 0)),
];

const rows = (openKeys: string[] = []) =>
  buildMailRows(THREADS, {
    userEmail: 'me@example.com',
    openKeys: new Set(openKeys),
    askIds: new Set(['bot-ask']),
    now,
  });

describe('buildMailRows', () => {
  it('puts mail of one sender on one day behind one line, but never an ask', () => {
    expect(
      rows().map((row) => (row.kind === 'day' ? row.label : row.key)),
    ).toEqual([
      'Today',
      '2026-12-28:bot@example.com',
      'ola',
      'bot-ask',
      'Yesterday',
      'bot-3',
      'Wed 31 Dec 2025',
      'old',
    ]);
    expect(rows()[1]).toMatchObject({
      kind: 'bundle',
      name: 'bot@example.com',
      time: '08:05',
      isOpen: false,
    });
    expect(rows()[3]).toMatchObject({ needsUser: true });
  });

  it('shows every mail of an open bundle', () => {
    const open = rows(['2026-12-28:bot@example.com']);
    expect(open.slice(1, 4)).toMatchObject([
      { kind: 'bundle', isOpen: true },
      { key: 'bot-1', isNested: true },
      { key: 'bot-2', isNested: true },
    ]);
  });
});
