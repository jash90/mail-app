import {
  decodeHtmlEntities,
  fixTextEncoding,
} from '@/src/features/gmail/helpers';
import type { EmailThread } from '@/src/shared/types';
import type { Matter, MatterOrder } from '@/src/shared/types/asks';
import type { AskItem, AskSections } from './askSections';
import { formatDueDay, type DueBucket } from './dueDate';
import { getDayKey } from './mailDay';

/** One card of the deck. */
export interface MatterCard {
  /** The newest thread, which the card opens. */
  id: string;
  /** Newest first. */
  threads: EmailThread[];
  title: string;
  effect: string | null;
  /** When it is due, e.g. "Tomorrow 10:30". */
  due: string | null;
  body: string;
  isUrgent: boolean;
  /** Subject of a later mail that shows the matter is over. */
  settledBy: string | null;
  /** The AI cannot tell whether the mail wants something. */
  isUnsure: boolean;
}

const BUCKETS: DueBucket[] = ['overdue', 'today', 'week', 'later'];

const newestFirst = (a: EmailThread, b: EmailThread) =>
  b.last_message_at.localeCompare(a.last_message_at);

const getBody = ({ snippet }: EmailThread) =>
  fixTextEncoding(decodeHtmlEntities(snippet)).trim();

function toCard(
  items: AskItem[],
  matter: Matter | null,
  now: Date,
): MatterCard {
  const threads = items.map(({ thread }) => thread).sort(newestFirst);
  // Items come by due date, so the first one is the one to hurry for
  const { ask } = items[0]!;
  const day = ask.date && formatDueDay(ask.date, now);
  // The AI once took a bill as paid together with a limit that ends tomorrow
  const isStillDue = items.some(
    (item) => item.ask.date && item.ask.date >= getDayKey(now),
  );
  const settledBy = isStillDue ? null : (matter?.settledBy ?? null);

  return {
    id: threads[0]!.id,
    threads,
    // The request was checked against the mail, a title only sums up several
    title: (threads.length > 1 && matter?.title) || ask.request,
    effect: matter?.effect ?? null,
    due: day && [day, ask.time].filter(Boolean).join(' '),
    body: getBody(threads[0]!) || ask.quote,
    isUrgent: !!matter?.isUrgent && !settledBy,
    settledBy,
    isUnsure: false,
  };
}

const toUnsureCard = (thread: EmailThread): MatterCard => ({
  id: thread.id,
  threads: [thread],
  title: thread.subject,
  effect: null,
  due: null,
  body: getBody(thread),
  isUrgent: false,
  settledBy: null,
  isUnsure: true,
});

/**
 * The deck: what needs the user, the most serious first, one card per matter.
 * What seems to be over comes last, so that the user can check and close it.
 * Without an order of the AI every ask is a card of its own, by due date.
 */
export function buildMatterCards(
  { asks, unsure }: Pick<AskSections, 'asks' | 'unsure'>,
  order: MatterOrder | null,
  now: Date,
): MatterCard[] {
  const items = BUCKETS.flatMap((bucket) => asks[bucket]);
  const ranked = (order?.matters ?? []).flatMap((matter) => {
    const own = items.filter(({ thread }) =>
      matter.threadIds.includes(thread.id),
    );
    return own.length > 0 ? [toCard(own, matter, now)] : [];
  });

  const isRanked = new Set(order?.matters.flatMap((m) => m.threadIds));
  const isDue = new Set(
    [...asks.overdue, ...asks.today].map(({ thread }) => thread.id),
  );
  const fresh = items
    .filter(({ thread }) => !isRanked.has(thread.id))
    .map((item) => ({
      ...toCard([item], null, now),
      isUrgent: isDue.has(item.thread.id),
    }));

  return [
    ...fresh.filter(({ isUrgent }) => isUrgent),
    ...ranked.filter(({ settledBy }) => !settledBy),
    ...fresh.filter(({ isUrgent }) => !isUrgent),
    ...unsure.map(toUnsureCard),
    ...ranked.filter(({ settledBy }) => settledBy),
  ];
}
