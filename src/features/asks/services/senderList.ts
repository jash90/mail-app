import type { SenderGroup } from '@/src/shared/db/repositories/threads';
import type { EmailThread } from '@/src/shared/types';
import { getSender } from './sender';

/** Everything one address sent to the inbox. */
export interface MailSender {
  email: string;
  name: string;
  total: number;
}

/**
 * Senders with the most mail first. `hidden` is on its way to the trash, but
 * still counted in the groups.
 */
export function buildSenderList(
  groups: SenderGroup[],
  hidden: Iterable<EmailThread>,
  userEmail: string,
): MailSender[] {
  const hiddenCounts = new Map<string, number>();
  for (const thread of hidden) {
    const email = getSender(thread, userEmail).email.toLowerCase();
    hiddenCounts.set(email, (hiddenCounts.get(email) ?? 0) + 1);
  }

  return groups
    .map(({ email, name, threadCount }) => ({
      email,
      name: name || email || 'Unknown sender',
      total: threadCount - (hiddenCounts.get(email) ?? 0),
    }))
    .filter(({ total }) => total > 0)
    .sort((a, b) => b.total - a.total);
}
