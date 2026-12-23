import { and, eq, gt, ne, sql } from 'drizzle-orm';
import { db } from '../../client';
import {
  participants,
  threadParticipants,
  threads,
  userActions,
} from '../../schema';

/** Older mail says little about what matters to the user today. */
const RECENT_DAYS = 180;

export interface SenderReading {
  /** Threads read, in this app or anywhere else. */
  read: number;
  total: number;
  /** How many times their threads were opened in this app. */
  views: number;
}

/** How much of each sender's recent mail the user reads, except their own. */
export function getSenderReading(
  accountId: string,
  userEmail: string,
): Map<string, SenderReading> {
  const since = new Date(Date.now() - RECENT_DAYS * 86_400_000).toISOString();

  const threadRows = db
    .select({
      email: participants.email,
      read: sql<number>`SUM(${threads.isRead})`,
      total: sql<number>`COUNT(*)`,
    })
    .from(threads)
    .innerJoin(
      threadParticipants,
      and(
        eq(threadParticipants.threadId, threads.id),
        eq(threadParticipants.position, 0),
      ),
    )
    .innerJoin(
      participants,
      eq(participants.id, threadParticipants.participantId),
    )
    .where(
      and(
        eq(threads.accountId, accountId),
        gt(threads.lastMessageAt, since),
        ne(participants.email, userEmail.toLowerCase()),
      ),
    )
    .groupBy(participants.id)
    .all();

  const viewRows = db
    .select({
      email: userActions.contactEmail,
      views: sql<number>`COUNT(*)`,
    })
    .from(userActions)
    .where(
      and(
        eq(userActions.accountId, accountId),
        eq(userActions.actionType, 'view'),
        gt(userActions.createdAt, since),
      ),
    )
    .groupBy(userActions.contactEmail)
    .all();

  const views = new Map(viewRows.map((row) => [row.email, row.views]));
  return new Map(
    threadRows.map(({ email, read, total }) => [
      email,
      { read, total, views: views.get(email) ?? 0 },
    ]),
  );
}
