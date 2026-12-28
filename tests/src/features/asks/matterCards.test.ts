import { getAskSections } from '@/src/features/asks/services/askSections';
import { ASK_VERSION } from '@/src/features/asks/services/askPrompt';
import { buildMatterCards } from '@/src/features/asks/services/matterCards';
import type { EmailThread } from '@/src/shared/types';
import type { AskVerdict, Matter } from '@/src/shared/types/asks';

// The whole feature needs native modules
jest.mock('@/src/features/gmail', () =>
  jest.requireActual('@/src/features/gmail/helpers'),
);

const now = new Date(2026, 11, 28, 9, 0);

const thread = (id: string, sentAt = '2026-12-27T10:00:00.000Z') =>
  ({
    id,
    subject: `Subject ${id}`,
    snippet: `Tom &amp; Ola ${id}`,
    participants: [{ email: `${id}@example.com`, name: null }],
    last_message_at: sentAt,
  }) as EmailThread;

const asks = (date: string | null, time: string | null = null): AskVerdict => ({
  status: 'ask',
  ask: {
    request: `Do it by ${date}`,
    quote: 'q',
    kind: 'deadline',
    date,
    time,
  },
});

const matter = (threadIds: string[], more: Partial<Matter> = {}): Matter => ({
  threadIds,
  title: null,
  effect: null,
  isUrgent: false,
  settledBy: null,
  ...more,
});

const cardsOf = (
  verdicts: [EmailThread, AskVerdict][],
  matters: Matter[] | null = null,
) => {
  const records = new Map(
    verdicts.map(([{ id, last_message_at }, verdict]) => [
      id,
      { verdict, lastMessageAt: last_message_at, version: ASK_VERSION },
    ]),
  );
  const sections = getAskSections(
    verdicts.map(([t]) => t),
    records,
    now,
  );
  const order = matters && { day: '2026-12-28', seen: [], matters };
  return buildMatterCards(sections, order, now);
};

const ids = (cards: { id: string }[]) => cards.map(({ id }) => id);

describe('buildMatterCards', () => {
  it('goes by due date as long as the AI gave no order', () => {
    const cards = cardsOf([
      [thread('undated'), asks(null)],
      [thread('late'), asks('2026-12-20')],
      [thread('soon'), asks('2026-12-29', '10:30')],
    ]);

    expect(ids(cards)).toEqual(['late', 'soon', 'undated']);
    expect(cards.map(({ due }) => due)).toEqual([
      '20 Dec',
      'Tomorrow 10:30',
      null,
    ]);
    expect(cards[0]!.isUrgent).toBe(true);
    expect(cards[1]!.isUrgent).toBe(false);
  });

  it('shows one card per matter in the order of the AI', () => {
    const cards = cardsOf(
      [
        [thread('bill-1', '2026-12-20T08:00:00.000Z'), asks('2026-12-29')],
        [thread('bill-2', '2026-12-27T08:00:00.000Z'), asks('2026-12-30')],
        [thread('server'), asks(null)],
      ],
      [
        matter(['server'], { title: 'Check the wrong one', isUrgent: true }),
        matter(['bill-1', 'bill-2'], {
          title: 'Pay the bill',
          effect: 'Projects stop',
        }),
      ],
    );

    expect(ids(cards)).toEqual(['server', 'bill-2']);
    expect(cards[0]).toMatchObject({
      title: 'Do it by null',
      isUrgent: true,
    });
    expect(cards[1]).toMatchObject({
      title: 'Pay the bill',
      due: 'Tomorrow',
      effect: 'Projects stop',
    });
    expect(ids(cards[1]!.threads)).toEqual(['bill-2', 'bill-1']);
  });

  it('drops finished asks and keeps new ones visible', () => {
    const cards = cardsOf(
      [
        [thread('known'), asks(null)],
        [thread('new'), asks(null)],
        [thread('new-today'), asks('2026-12-28')],
      ],
      [matter(['done']), matter(['known', 'gone'])],
    );

    expect(ids(cards)).toEqual(['new-today', 'known', 'new']);
  });

  it('puts what seems to be over last', () => {
    const cards = cardsOf(
      [
        [thread('paid'), asks('2026-12-20')],
        [thread('due'), asks('2026-12-29')],
        [thread('open'), asks(null)],
      ],
      [
        matter(['paid'], { isUrgent: true, settledBy: 'Payment received' }),
        // What is still to come cannot be over
        matter(['due'], { isUrgent: true, settledBy: 'Payment received' }),
        matter(['open']),
      ],
    );

    expect(ids(cards)).toEqual(['due', 'open', 'paid']);
    expect(cards[0]).toMatchObject({ settledBy: null, isUrgent: true });
    expect(cards[2]).toMatchObject({
      settledBy: 'Payment received',
      isUrgent: false,
    });
  });

  it('ends with the mail the AI is not sure about', () => {
    const cards = cardsOf([
      [thread('stranger'), { status: 'unsure' }],
      [thread('ask'), asks(null)],
      [thread('news'), { status: 'info' }],
    ]);

    expect(ids(cards)).toEqual(['ask', 'stranger']);
    expect(cards[1]).toMatchObject({
      isUnsure: true,
      title: 'Subject stranger',
      body: 'Tom & Ola stranger',
    });
  });
});
