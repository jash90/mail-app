import { buildSenderRows } from '@/src/features/gmail/services/senderRows';
import type { SenderGroup } from '@/src/shared/db/repositories/threads';
import type { EmailThread } from '@/src/shared/types';

const sender = (email: string, threadCount: number): SenderGroup => ({
  email,
  name: null,
  threadCount,
  unreadCount: 0,
  lastMessageAt: '2026-12-01T00:00:00.000Z',
});

const threads = (...ids: string[]) => ids.map((id) => ({ id }) as EmailThread);

const senders = [sender('ola@x.pl', 3), sender('shop@x.pl', 1)];

const keys = (...args: Parameters<typeof buildSenderRows>) =>
  buildSenderRows(...args).map(({ key }) => key);

describe('buildSenderRows', () => {
  it('shows only senders while all are closed', () => {
    const loaded = new Map([['ola@x.pl', threads('1')]]);

    expect(keys(senders, new Set(), loaded)).toEqual([
      'sender:ola@x.pl',
      'sender:shop@x.pl',
    ]);
  });

  it('shows threads below their open sender', () => {
    const loaded = new Map([
      ['ola@x.pl', threads('1', '2', '3')],
      ['shop@x.pl', threads('4')],
    ]);

    expect(keys(senders, new Set(['ola@x.pl', 'shop@x.pl']), loaded)).toEqual([
      'sender:ola@x.pl',
      '1',
      '2',
      '3',
      'sender:shop@x.pl',
      '4',
    ]);
  });

  it('offers the threads that are not loaded yet', () => {
    const rows = buildSenderRows(
      senders,
      new Set(['ola@x.pl']),
      new Map([['ola@x.pl', threads('1')]]),
    );

    expect(rows[2]).toMatchObject({
      kind: 'more',
      email: 'ola@x.pl',
      hiddenCount: 2,
    });
  });

  it('opens a sender before their threads arrive', () => {
    const rows = buildSenderRows(senders, new Set(['ola@x.pl']), undefined);

    expect(rows).toHaveLength(2);
    expect(rows[0]).toMatchObject({ kind: 'sender', isOpen: true });
  });
});
