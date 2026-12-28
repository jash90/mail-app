import type { EmailThread } from '@/src/shared/types';
import { formatMailDay, formatMailTime, getDayKey } from './mailDay';
import { getSender, getSenderName } from './sender';

/** A line of the list below the deck. */
export type MailRow =
  | { kind: 'day'; key: string; label: string }
  | {
      kind: 'mail';
      key: string;
      thread: EmailThread;
      name: string;
      time: string;
      needsUser: boolean;
      /** Shown under an open bundle, which names the sender already. */
      isNested: boolean;
    }
  | {
      kind: 'bundle';
      key: string;
      /** Newest first. */
      threads: EmailThread[];
      name: string;
      time: string;
      isOpen: boolean;
    };

interface MailRowOptions {
  userEmail: string;
  openKeys: ReadonlySet<string>;
  /** Threads of the deck, which are never hidden in a bundle. */
  askIds: ReadonlySet<string>;
  now: Date;
}

function groupBy<T>(items: T[], getKey: (item: T) => string): Map<string, T[]> {
  const groups = new Map<string, T[]>();
  for (const item of items) {
    const key = getKey(item);
    const group = groups.get(key);
    if (group) group.push(item);
    else groups.set(key, [item]);
  }
  return groups;
}

/**
 * All mail by day. Several mails of one sender on the same day take one line.
 * Expects the newest thread first.
 */
export function buildMailRows(
  threads: EmailThread[],
  { userEmail, openKeys, askIds, now }: MailRowOptions,
): MailRow[] {
  const toMail = (thread: EmailThread, isNested: boolean): MailRow => ({
    kind: 'mail',
    key: thread.id,
    thread,
    name: getSenderName(thread, userEmail),
    time: formatMailTime(new Date(thread.last_message_at)),
    needsUser: askIds.has(thread.id),
    isNested,
  });

  const days = groupBy(threads, (t) => getDayKey(new Date(t.last_message_at)));
  return [...days].flatMap(([day, ofDay]) => {
    const groups = groupBy(ofDay, (thread) =>
      askIds.has(thread.id) ? thread.id : getSender(thread, userEmail).email,
    );
    const rows = [...groups].flatMap(([sender, group]): MailRow[] => {
      const [first] = group;
      if (!first || group.length === 1)
        return group.map((t) => toMail(t, false));

      const key = `${day}:${sender}`;
      const isOpen = openKeys.has(key);
      return [
        {
          kind: 'bundle',
          key,
          threads: group,
          name: getSenderName(first, userEmail),
          time: formatMailTime(new Date(first.last_message_at)),
          isOpen,
        },
        ...(isOpen ? group.map((thread) => toMail(thread, true)) : []),
      ];
    });
    const label = formatMailDay(new Date(ofDay[0]!.last_message_at), now);
    return [{ kind: 'day', key: day, label }, ...rows];
  });
}
