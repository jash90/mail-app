import { ASK_VERSION } from '@/src/features/asks/services/askPrompt';
import {
  getAskSections,
  needsCheck,
} from '@/src/features/asks/services/askSections';
import type { EmailThread } from '@/src/shared/types';
import type { AskRecord, AskVerdict } from '@/src/shared/types/asks';

const now = new Date(2026, 11, 27, 9, 0);
const SENT = '2026-12-26T10:00:00.000Z';

const thread = (id: string, overrides: Partial<EmailThread> = {}) =>
  ({
    id,
    subject: `Subject ${id}`,
    snippet: `Text ${id}`,
    participants: [{ email: `${id}@example.com`, name: null }],
    last_message_at: SENT,
    is_newsletter: false,
    ...overrides,
  }) as EmailThread;

const asks = (date: string | null, time: string | null = null): AskVerdict => ({
  status: 'ask',
  ask: { request: 'Do it', quote: 'do it', kind: 'deadline', date, time },
});

const record = (
  verdict: AskVerdict,
  overrides: Partial<AskRecord> = {},
): AskRecord => ({
  verdict,
  lastMessageAt: SENT,
  version: ASK_VERSION,
  ...overrides,
});

const sectionsOf = (
  threads: EmailThread[],
  records: Record<string, AskRecord>,
) => getAskSections(threads, new Map(Object.entries(records)), now);

const ids = (threads: EmailThread[]) => threads.map(({ id }) => id);

describe('getAskSections', () => {
  it('sorts asks by due date and time, undated last', () => {
    const sections = sectionsOf(
      ['a', 'b', 'c', 'd'].map((id) => thread(id)),
      {
        a: record(asks(null)),
        b: record(asks('2026-12-28', '12:00')),
        c: record(asks('2026-12-28', '09:00')),
        d: record(asks('2026-12-27')),
      },
    );

    expect(sections.asks.today.map((a) => a.thread.id)).toEqual(['d']);
    expect(sections.asks.week.map((a) => a.thread.id)).toEqual(['c', 'b', 'a']);
  });

  it('lets the decision of the user win over the AI', () => {
    const sections = sectionsOf(
      ['done', 'dismissed', 'added'].map((id) => thread(id)),
      {
        done: record(asks('2026-12-27'), { choice: 'done' }),
        dismissed: record(asks('2026-12-27'), { choice: 'dismissed' }),
        added: record({ status: 'info' }, { choice: 'added' }),
      },
    );

    expect(ids(sections.records)).toEqual(['done']);
    expect(ids(sections.info)).toEqual(['dismissed']);
    expect(sections.asks.week).toMatchObject([
      { thread: { id: 'added' }, ask: { request: 'Subject added' } },
    ]);
  });

  it('asks again after a new message', () => {
    const newer = thread('a', { last_message_at: '2026-12-27T08:00:00.000Z' });
    const old = record({ status: 'info' }, { choice: 'done' });

    expect(needsCheck(newer, old)).toBe(true);
    expect(ids(sectionsOf([newer], { a: old }).unchecked)).toEqual(['a']);
  });

  it('reads mail again under new instructions, unless the user decided', () => {
    const old = { version: ASK_VERSION - 1 };

    expect(needsCheck(thread('a'), record({ status: 'info' }, old))).toBe(true);
    expect(
      needsCheck(
        thread('a'),
        record({ status: 'info' }, { ...old, choice: 'dismissed' }),
      ),
    ).toBe(false);
  });

  it('has newsletters checked, since bills look the same', () => {
    const bill = thread('bill', { is_newsletter: true });

    expect(needsCheck(bill, undefined)).toBe(true);
    expect(ids(sectionsOf([bill], {}).unchecked)).toEqual(['bill']);
  });

  it('keeps an event that has passed among the records', () => {
    const visit: AskVerdict = {
      status: 'ask',
      ask: {
        request: 'Visit',
        quote: 'visit',
        kind: 'event',
        date: '2026-12-20',
        time: null,
      },
    };

    const sections = sectionsOf([thread('a')], { a: record(visit) });
    expect(ids(sections.records)).toEqual(['a']);
    expect(sections.info).toEqual([]);
  });
});
