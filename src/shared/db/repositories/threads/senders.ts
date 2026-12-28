import type { EmailThread } from '@/src/shared/types';
import { and, desc, eq, sql } from 'drizzle-orm';
import { db } from '../../client';
import { participants, threadParticipants, threads } from '../../schema';
import { inLabels } from './filters';
import { getThreadColumns, hydrateThreads, participantName } from './hydration';

export interface SenderGroup {
  /** Lower-case address, empty for mail without a sender. */
  email: string;
  /** Empty when mail from this address came under more than one name. */
  name: string | null;
  threadCount: number;
  unreadCount: number;
  lastMessageAt: string;
}

interface SenderOptions {
  labelIds: string[];
  /** A thread the user started belongs to the person who replied. */
  userEmail: string;
}

const senderEmail = sql<string>`coalesce(${participants.email}, '')`;

/** Match the one participant a thread is grouped under. */
const isSender = (userEmail: string) =>
  and(
    eq(threadParticipants.threadId, threads.id),
    eq(
      threadParticipants.participantId,
      sql`(
        select tp.participant_id
        from thread_participants tp
        join participants p on p.id = tp.participant_id
        where tp.thread_id = ${threads.id}
        order by p.email = ${userEmail.toLowerCase()}, tp.position
        limit 1
      )`,
    ),
  );

/** Every sender with mail under the labels, the most recent first. */
export function getSenderGroups(
  accountId: string,
  { labelIds, userEmail }: SenderOptions,
): SenderGroup[] {
  const lastMessageAt = sql<string>`max(${threads.lastMessageAt})`;

  return db
    .select({
      email: senderEmail,
      name: sql<
        string | null
      >`case when count(distinct ${participantName}) = 1 then max(${participantName}) end`,
      threadCount: sql<number>`count(*)`,
      unreadCount: sql<number>`sum(not ${threads.isRead})`,
      lastMessageAt,
    })
    .from(threads)
    .leftJoin(threadParticipants, isSender(userEmail))
    .leftJoin(
      participants,
      eq(participants.id, threadParticipants.participantId),
    )
    .where(inLabels(accountId, labelIds))
    .groupBy(senderEmail)
    .orderBy(desc(lastMessageAt))
    .all();
}

/** The most recent threads of one sender from getSenderGroups. */
export function getThreadsFromSender(
  accountId: string,
  email: string,
  { labelIds, userEmail, limit }: SenderOptions & { limit: number },
): EmailThread[] {
  const threadRows = db
    .select(getThreadColumns())
    .from(threads)
    .leftJoin(threadParticipants, isSender(userEmail))
    .leftJoin(
      participants,
      eq(participants.id, threadParticipants.participantId),
    )
    .where(and(inLabels(accountId, labelIds), eq(senderEmail, email)))
    .orderBy(desc(threads.lastMessageAt))
    .limit(limit)
    .all();

  return hydrateThreads(threadRows);
}
