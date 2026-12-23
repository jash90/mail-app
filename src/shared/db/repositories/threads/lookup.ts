import { and, eq, inArray } from 'drizzle-orm';
import { chunk } from '@/src/shared/services/chunk';
import type { EmailThread } from '@/src/shared/types';
import { db } from '../../client';
import { threads } from '../../schema';
import { CHUNK_SIZE, hydrateThreads } from './hydration';

/** Get saved threads by their Gmail IDs. Threads not saved yet are left out. */
export function getThreadsByProviderIds(
  accountId: string,
  providerIds: string[],
): EmailThread[] {
  const rows = chunk(providerIds, CHUNK_SIZE).flatMap((ids) =>
    db
      .select()
      .from(threads)
      .where(
        and(
          eq(threads.accountId, accountId),
          inArray(threads.providerThreadId, ids),
        ),
      )
      .all(),
  );
  return hydrateThreads(rows);
}
