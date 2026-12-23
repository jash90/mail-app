import { eq, inArray, sql } from 'drizzle-orm';
import { db } from '../client';
import { labels, threadLabels } from '../schema';
import type { EmailLabel } from '@/src/shared/types';
import { indexThreads } from './search/indexing';

/** Saved labels whose name is about to change, including placeholder names. */
function findRenamedLabels(labelList: EmailLabel[]): string[] {
  const savedNames = new Map(
    db
      .select({ id: labels.id, name: labels.name })
      .from(labels)
      .all()
      .map((row) => [row.id, row.name]),
  );
  return labelList
    .filter(({ id, name }) => savedNames.has(id) && savedNames.get(id) !== name)
    .map(({ id }) => id);
}

/** Batch upsert labels. */
export function upsertLabels(labelList: EmailLabel[]): void {
  if (labelList.length === 0) return;

  const renamedIds = findRenamedLabels(labelList);

  db.transaction((tx) => {
    for (const l of labelList) {
      tx.insert(labels)
        .values({
          id: l.id,
          accountId: l.account_id,
          providerLabelId: l.provider_label_id,
          name: l.name,
          type: l.type,
          color: l.color ?? null,
          messageCount: l.message_count ?? null,
          unreadCount: l.unread_count ?? null,
        })
        .onConflictDoUpdate({
          target: labels.id,
          set: {
            name: sql`excluded.name`,
            type: sql`excluded.type`,
            color: sql`excluded.color`,
            messageCount: sql`excluded.message_count`,
            unreadCount: sql`excluded.unread_count`,
          },
        })
        .run();
    }
  });

  // Label names are part of the search index
  if (renamedIds.length > 0) {
    const rows = db
      .selectDistinct({ threadId: threadLabels.threadId })
      .from(threadLabels)
      .where(inArray(threadLabels.labelId, renamedIds))
      .all();
    indexThreads(rows.map((row) => row.threadId));
  }
}

/** Get all labels for an account. */
export function getLabels(accountId: string): EmailLabel[] {
  const rows = db
    .select()
    .from(labels)
    .where(eq(labels.accountId, accountId))
    .all();

  return rows.map((row) => ({
    id: row.id,
    account_id: row.accountId,
    provider_label_id: row.providerLabelId,
    name: row.name,
    type: row.type,
    color: row.color ?? undefined,
    message_count: row.messageCount ?? undefined,
    unread_count: row.unreadCount ?? undefined,
  }));
}
