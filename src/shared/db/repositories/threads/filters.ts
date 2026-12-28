import { and, eq, exists, inArray, sql } from 'drizzle-orm';
import { db } from '../../client';
import { threadLabels, threads } from '../../schema';

/** Match the threads shown under any of the labels. */
export function inLabels(accountId: string, labelIds?: string[]) {
  const conditions = [eq(threads.accountId, accountId)];

  // Trash and spam are the only views that show removed threads
  if (!labelIds?.includes('TRASH') && !labelIds?.includes('SPAM')) {
    conditions.push(eq(threads.isTrashed, false));
    conditions.push(eq(threads.isArchived, false));
  }

  if (labelIds?.length) {
    // EXISTS instead of a join keeps one row per thread, so the database can
    // walk the date index and stop after a single page.
    conditions.push(
      exists(
        db
          .select({ found: sql`1` })
          .from(threadLabels)
          .where(
            and(
              eq(threadLabels.threadId, threads.id),
              inArray(threadLabels.labelId, labelIds),
            ),
          ),
      ),
    );
  }

  return and(...conditions);
}
