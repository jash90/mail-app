import type { EmailThread } from '@/src/shared/types';
import type { AskItem, AskSections } from './askSections';
import { isKeepsake } from './keepsake';

/** Words that say a fault is gone, in Polish and English. */
const RECOVERY =
  /przywrócon|naprawion|rozwiązan|działa ponownie|znów działa|\b(revived|recovered|restored|resolved|reconnected|back online|back up|reachable again)\b/i;

const MAX_PROOFS = 60;

const getAddress = ({ participants }: EmailThread) =>
  participants[0]?.email.toLowerCase();

/**
 * Mail that may show that an ask is over: receipts of anyone, since bills are
 * often paid through another address, and news of a recovery from the address
 * that reported the fault. Other news proves nothing.
 */
export function getProofs(
  items: AskItem[],
  { records, info }: Pick<AskSections, 'records' | 'info'>,
): EmailThread[] {
  const oldest = items.map(({ thread }) => thread.last_message_at).sort()[0];
  if (!oldest) return [];
  const askers = new Set(items.map(({ thread }) => getAddress(thread)));

  return [...records, ...info]
    .filter(
      (thread) =>
        thread.last_message_at > oldest &&
        (isKeepsake(thread.subject) ||
          (RECOVERY.test(thread.subject) && askers.has(getAddress(thread)))),
    )
    .sort((a, b) => b.last_message_at.localeCompare(a.last_message_at))
    .slice(0, MAX_PROOFS);
}
