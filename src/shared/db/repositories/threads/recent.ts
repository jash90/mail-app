import type { EmailThread } from '@/src/shared/types';
import { and, desc, gte } from 'drizzle-orm';
import { db } from '../../client';
import { threads } from '../../schema';
import { inLabels } from './filters';
import { hydrateThreads } from './hydration';

/** The threads with a message since the given ISO date, newest first. */
export function getRecentThreads(
  accountId: string,
  options: { labelIds: string[]; since: string; limit: number },
): EmailThread[] {
  const threadRows = db
    .select()
    .from(threads)
    .where(
      and(
        inLabels(accountId, options.labelIds),
        gte(threads.lastMessageAt, options.since),
      ),
    )
    .orderBy(desc(threads.lastMessageAt))
    .limit(options.limit)
    .all();

  return hydrateThreads(threadRows);
}
