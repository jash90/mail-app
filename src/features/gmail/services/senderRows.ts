import type { SenderGroup } from '@/src/shared/db/repositories/threads';
import type { EmailThread } from '@/src/shared/types';

/** A line of the inbox grouped by sender. */
export type SenderRow =
  | { kind: 'sender'; key: string; sender: SenderGroup; isOpen: boolean }
  | { kind: 'thread'; key: string; thread: EmailThread }
  | { kind: 'more'; key: string; email: string; hiddenCount: number };

/** List all senders, with the loaded threads below each open one. */
export function buildSenderRows(
  senders: SenderGroup[],
  openEmails: { has: (email: string) => boolean },
  threadsByEmail: Map<string, EmailThread[]> | undefined,
): SenderRow[] {
  return senders.flatMap((sender) => {
    const { email, threadCount } = sender;
    const isOpen = openEmails.has(email);
    const header: SenderRow = {
      kind: 'sender',
      key: `sender:${email}`,
      sender,
      isOpen,
    };
    const threads = isOpen ? threadsByEmail?.get(email) : undefined;
    if (!threads) return [header];

    const rows: SenderRow[] = [
      header,
      ...threads.map((thread) => ({
        kind: 'thread' as const,
        key: thread.id,
        thread,
      })),
    ];
    const hiddenCount = threadCount - threads.length;
    if (hiddenCount > 0) {
      rows.push({ kind: 'more', key: `more:${email}`, email, hiddenCount });
    }
    return rows;
  });
}
