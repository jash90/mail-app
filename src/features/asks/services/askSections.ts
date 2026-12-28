import type { EmailThread } from '@/src/shared/types';
import type { Ask, AskRecord } from '@/src/shared/types/asks';
import { ASK_VERSION } from './askPrompt';
import { getDueBucket, type DueBucket } from './dueDate';

export interface AskItem {
  thread: EmailThread;
  ask: Ask;
}

export interface AskSections {
  asks: Record<DueBucket, AskItem[]>;
  unsure: EmailThread[];
  people: EmailThread[];
  /** Finished or worth keeping, so never deleted together. */
  records: EmailThread[];
  info: EmailThread[];
  /** Not read by the AI yet, so nothing can be said about them. */
  unchecked: EmailThread[];
}

/**
 * Mail marked as a newsletter is checked too: bills and bank mail often carry
 * the same header, and unchecked mail must not end up among the deletable.
 */
export const needsCheck = (
  thread: EmailThread,
  record: AskRecord | undefined,
): boolean =>
  record?.lastMessageAt !== thread.last_message_at ||
  // The user has decided already, so a better verdict changes nothing
  (!record.choice && record.version !== ASK_VERSION);

function getAsk(thread: EmailThread, record: AskRecord | undefined) {
  if (record?.choice === 'done' || record?.choice === 'dismissed') return null;
  if (record?.verdict.status === 'ask') return record.verdict.ask;
  if (record?.choice !== 'added') return null;
  return {
    request: thread.subject,
    quote: thread.snippet,
    kind: 'deadline',
    date: null,
    time: null,
  } satisfies Ask;
}

const byDue = ({ ask: a }: AskItem, { ask: b }: AskItem) =>
  (a.date ?? '9999').localeCompare(b.date ?? '9999') ||
  (a.time ?? '99').localeCompare(b.time ?? '99');

/** Sort threads by what they want from the user today. */
export function getAskSections(
  threads: EmailThread[],
  records: Map<string, AskRecord>,
  now: Date,
): AskSections {
  const sections: AskSections = {
    asks: { overdue: [], today: [], week: [], later: [] },
    unsure: [],
    people: [],
    records: [],
    info: [],
    unchecked: [],
  };

  for (const thread of threads) {
    const record = records.get(thread.id);
    const ask = getAsk(thread, record);
    const bucket = ask && getDueBucket(ask, now);

    if (ask && bucket) sections.asks[bucket].push({ thread, ask });
    else if (needsCheck(thread, record)) sections.unchecked.push(thread);
    // An event that has passed may still have a wrong date, so it is kept
    else if (ask || record?.choice === 'done') sections.records.push(thread);
    else if (record?.choice) sections.info.push(thread);
    else if (record?.verdict.status === 'unsure') sections.unsure.push(thread);
    else if (record?.verdict.status === 'person') sections.people.push(thread);
    else if (record?.verdict.status === 'record') sections.records.push(thread);
    else sections.info.push(thread);
  }

  Object.values(sections.asks).forEach((items) => items.sort(byDue));
  return sections;
}
